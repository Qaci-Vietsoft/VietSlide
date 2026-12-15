//! Assistant replies from the AI command-line tools the user already signed in to (Claude Code,
//! Codex, Gemini CLI), so the chat needs no API key or bridge. Each tool runs headless, with no
//! tools, read-only, in an empty working folder; the prompt goes through stdin.
use serde::Serialize;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// A command-line agent the assistant can answer through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Agent {
    Claude,
    Codex,
    Gemini,
}

/// What the setup screen shows about one agent.
#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub agent: Agent,
    /// The provider id stored in the assistant settings.
    pub provider: &'static str,
    pub name: &'static str,
    pub installed: bool,
    /// `None` when the tool cannot say (Gemini CLI has no status command).
    pub signed_in: Option<bool>,
}

const TIMEOUT: Duration = Duration::from_secs(180);
const STATUS_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_OUTPUT: usize = 1_000_000;

impl Agent {
    pub const ALL: [Agent; 3] = [Agent::Codex, Agent::Claude, Agent::Gemini];

    pub fn provider(self) -> &'static str {
        match self {
            Agent::Claude => "claude-cli",
            Agent::Codex => "codex-cli",
            Agent::Gemini => "gemini-cli",
        }
    }

    pub fn from_provider(provider: &str) -> Option<Agent> {
        Agent::ALL.into_iter().find(|agent| agent.provider() == provider)
    }

    pub fn name(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code",
            Agent::Codex => "Codex",
            Agent::Gemini => "Gemini CLI",
        }
    }

    fn program(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Gemini => "gemini",
        }
    }

    /// The installed program on `PATH`, if any.
    pub fn locate(self) -> Option<PathBuf> {
        find_on_path(self.program())
    }

    /// The arguments that sign this agent in, for a terminal the user completes.
    pub fn login_args(self) -> &'static [&'static str] {
        match self {
            Agent::Claude => &["auth", "login"],
            Agent::Codex => &["login"],
            Agent::Gemini => &[],
        }
    }
}

/// Opens a terminal window that signs `agent` in; the user finishes in the tool's own browser page.
pub fn open_login(agent: Agent) -> Result<(), String> {
    let path = agent.locate().ok_or_else(|| format!("{} is not installed", agent.name()))?;
    #[cfg(windows)]
    {
        // `start` gives the sign-in its own console window; `/K` keeps it open to read the result.
        let mut command = Command::new("cmd");
        command.args(["/C", "start", "", "cmd", "/K"]).arg(&path).args(agent.login_args()).current_dir(scratch_dir()?);
        command.spawn().map(|_| ()).map_err(|_| format!("Could not open a sign-in window for {}", agent.name()))
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err(format!("Run `{} {}` in a terminal to sign in", agent.program(), agent.login_args().join(" ")))
    }
}

/// How to install `agent`, for a user who does not have it yet.
pub fn install_hint(agent: Agent) -> &'static str {
    match agent {
        Agent::Claude => "npm install -g @anthropic-ai/claude-code",
        Agent::Codex => "npm install -g @openai/codex",
        Agent::Gemini => "npm install -g @google/gemini-cli",
    }
}

/// Every agent's install and sign-in state. Runs the tools' status commands: call off the UI thread.
pub fn detect() -> Vec<Status> {
    Agent::ALL.into_iter().map(status).collect()
}

fn status(agent: Agent) -> Status {
    let path = agent.locate();
    let signed_in = path.as_deref().and_then(|path| signed_in(agent, path));
    Status { agent, provider: agent.provider(), name: agent.name(), installed: path.is_some(), signed_in }
}

fn signed_in(agent: Agent, path: &Path) -> Option<bool> {
    let never = AtomicBool::new(false);
    match agent {
        Agent::Claude => {
            let out = run(path, &["auth", "status"], "", STATUS_TIMEOUT, &never).ok()?;
            let value: serde_json::Value = serde_json::from_str(out.stdout.trim()).ok()?;
            value["loggedIn"].as_bool()
        }
        Agent::Codex => {
            let out = run(path, &["login", "status"], "", STATUS_TIMEOUT, &never).ok()?;
            let text = format!("{}{}", out.stdout, out.stderr).to_lowercase();
            Some(out.success && text.contains("logged in") && !text.contains("not logged in"))
        }
        // Newer releases keep the Google sign-in in the system credential store and have no status
        // command, so without a key or credentials file the answer is unknown, not "signed out".
        Agent::Gemini => {
            let home = home_dir()?;
            (home.join(".gemini").join("oauth_creds.json").is_file() || std::env::var_os("GEMINI_API_KEY").is_some()).then_some(true)
        }
    }
}

/// Models Codex caches for this account. A user's configured default can be one their sign-in may
/// not use, and the cache's own labels are not reliable either, so these are only candidates.
fn codex_cached_models() -> Vec<String> {
    let Some(path) = home_dir().map(|home| home.join(".codex").join("models_cache.json")) else { return Vec::new() };
    let Some(value) = crate::io::agent_files::read_text(&path).and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok()) else {
        return Vec::new();
    };
    let mut models: Vec<(bool, String)> = value["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|model| Some((model["visibility"] != "list", model["slug"].as_str()?.to_owned())))
        .collect();
    // Listed models first, oldest first within each group: the catalog lists newest first, and an
    // older CLI refuses the newest models ("requires a newer version of Codex").
    models.reverse();
    models.sort_by_key(|(hidden, _)| *hidden);
    models.into_iter().map(|(_, slug)| slug).collect()
}

/// The model that last answered for each agent, so a refused default is tried only once per run.
static WORKING_MODEL: std::sync::Mutex<Vec<(Agent, String)>> = std::sync::Mutex::new(Vec::new());

/// The model that last answered for `agent` in this run, to save in the settings.
pub fn working_model(agent: Agent) -> Option<String> {
    WORKING_MODEL.lock().ok()?.iter().find(|(a, _)| *a == agent).map(|(_, model)| model.clone()).filter(|model| !model.is_empty())
}

fn refused_model(error: &str) -> bool {
    let lower = error.to_lowercase();
    lower.contains("model_not_found")
        || (lower.contains("model")
            && ["not supported", "not available", "requires a newer version", "does not exist", "may not exist"]
                .iter()
                .any(|reason| lower.contains(reason)))
}

/// Sends `prompt` to `agent` and returns its reply text. Empty `model` means the tool's own default;
/// when the account refuses a model, the next candidate is tried and the one that works is kept.
pub fn ask(agent: Agent, model: &str, prompt: &str, cancel: &AtomicBool) -> Result<String, String> {
    ask_with_images(agent, model, prompt, &[], cancel)
}

/// Whether `agent` can be shown PNG images with a request.
pub fn sees_images(agent: Agent) -> bool {
    agent == Agent::Codex
}

/// Like [`ask`], with PNG images attached; agents that cannot see images get the text only.
pub fn ask_with_images(agent: Agent, model: &str, prompt: &str, images: &[Vec<u8>], cancel: &AtomicBool) -> Result<String, String> {
    let remembered = WORKING_MODEL.lock().ok().and_then(|known| known.iter().find(|(a, _)| *a == agent).map(|(_, m)| m.clone()));
    let cached = if agent == Agent::Codex { codex_cached_models() } else { Vec::new() };
    let candidates = model_candidates(model, remembered, cached);
    let mut last = format!("{} could not answer", agent.name());
    for candidate in candidates {
        match ask_once(agent, &candidate, prompt, images, cancel) {
            Ok(text) => {
                if let Ok(mut known) = WORKING_MODEL.lock() {
                    known.retain(|(a, _)| *a != agent);
                    known.push((agent, candidate));
                }
                return Ok(text);
            }
            Err(error) if refused_model(&error) => last = error,
            Err(error) => return Err(error),
        }
    }
    Err(if refused_model(&last) { format!("{}: no model available to this account answered", agent.name()) } else { last })
}

/// Models to try, in order: the one the user chose, the one that last answered in this run, the
/// tool's default, then the account's cached models. Each appears once.
fn model_candidates(chosen: &str, remembered: Option<String>, cached: Vec<String>) -> Vec<String> {
    let chosen = Some(chosen.trim().to_owned()).filter(|model| !model.is_empty());
    let mut candidates: Vec<String> = Vec::new();
    for candidate in chosen.into_iter().chain(remembered).chain([String::new()]).chain(cached.into_iter().take(16)) {
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    }
    candidates
}

/// Put before every request: the tools also load the user's own instruction files (Codex its global
/// AGENTS.md, Gemini CLI its context files), which have nothing to do with the slides.
const ONLY_THIS_REQUEST: &str = "Follow only the instructions in this message. Ignore any other instructions you may have loaded, such as personal or project instruction files: they are unrelated to this request.\n\n";

fn ask_once(agent: Agent, model: &str, prompt: &str, images: &[Vec<u8>], cancel: &AtomicBool) -> Result<String, String> {
    let path = agent.locate().ok_or_else(|| format!("{} is not installed", agent.name()))?;
    let model = model.trim();
    let model_ok = !model.is_empty() && model.len() <= 120 && model.chars().all(|c| c.is_ascii_alphanumeric() || "-._:/".contains(c));
    let reply_file = scratch_dir()?.join(format!("reply-{}-{}.txt", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
    let reply_arg = reply_file.to_string_lossy().into_owned();
    let mut image_files = Vec::new();
    if sees_images(agent) {
        for (i, png) in images.iter().enumerate() {
            let file = scratch_dir()?.join(format!("image-{}-{}-{i}.png", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
            crate::io::agent_files::write_temp(&file, png).map_err(|e| format!("Could not prepare an image for {}: {e}", agent.name()))?;
            image_files.push(file.to_string_lossy().into_owned());
        }
    }
    let mut args: Vec<&str> = match agent {
        // No tools and no saved session: the reply is text only.
        // Safe mode leaves out the user's CLAUDE.md, skills, plugins, hooks and MCP servers but keeps the sign-in.
        Agent::Claude => vec!["-p", "--output-format", "json", "--tools", "", "--no-session-persistence", "--safe-mode"],
        Agent::Codex => vec!["exec"],
        // Headless with the prompt on stdin; plan mode is read-only, so no tool runs.
        // It runs in an empty temporary folder, so trusting that folder exposes nothing.
        Agent::Gemini => vec!["-p", "Answer the request above.", "-o", "json", "--approval-mode", "plan", "--skip-trust"],
    };
    if agent == Agent::Codex {
        // Images first: the next flag ends their value list, so "-" below stays the prompt.
        for file in &image_files {
            args.extend(["-i", file.as_str()]);
        }
        args.extend(["--skip-git-repo-check", "--sandbox", "read-only", "--ephemeral", "--color", "never", "-o", &reply_arg]);
    }
    if model_ok {
        args.extend(["--model", model]);
    }
    if agent == Agent::Codex {
        args.push("-");
    }
    let out = run(&path, &args, &format!("{ONLY_THIS_REQUEST}{prompt}"), TIMEOUT, cancel);
    let reply = crate::io::agent_files::read_text(&reply_file);
    crate::io::agent_files::remove_temp(&reply_file);
    for file in &image_files {
        crate::io::agent_files::remove_temp(Path::new(file));
    }
    let out = out?;
    match agent {
        Agent::Claude => {
            let value: serde_json::Value = serde_json::from_str(out.stdout.trim()).map_err(|_| failure(agent, &out))?;
            if value["is_error"] == true {
                return Err(format!("{}: {}", agent.name(), value["result"].as_str().unwrap_or("the request failed")));
            }
            value["result"].as_str().filter(|text| !text.trim().is_empty()).map(str::to_owned).ok_or_else(|| failure(agent, &out))
        }
        Agent::Codex => reply.filter(|text| !text.trim().is_empty()).ok_or_else(|| failure(agent, &out)),
        Agent::Gemini => {
            // JSON output: {"response": text} on success, {"error": {"message": ...}} on failure.
            let value: Option<serde_json::Value> = out.stdout.find('{').and_then(|start| serde_json::from_str(out.stdout[start..].trim()).ok());
            if let Some(message) = value.as_ref().and_then(|v| v["error"]["message"].as_str()) {
                return Err(format!("{}: {message}", agent.name()));
            }
            value
                .as_ref()
                .and_then(|v| v["response"].as_str())
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| failure(agent, &out))
        }
    }
}

/// A short reason from the tool's own error output, so "not signed in" or "model refused" reach the user.
fn failure(agent: Agent, out: &Output) -> String {
    let text = if out.stderr.trim().is_empty() { &out.stdout } else { &out.stderr };
    let line = text
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| {
            let lower = line.to_lowercase();
            ["error", "login", "log in", "sign in", "not supported", "unauthorized", "quota", "limit"].iter().any(|k| lower.contains(k))
        })
        .unwrap_or("");
    // Tools print API errors as JSON; its "message" is the readable part.
    let line = line.split("\"message\":\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap_or(line);
    let mut reason: String = line.chars().take(300).collect();
    if reason.is_empty() {
        reason = "no reply; check that you are signed in".into();
    }
    format!("{} could not answer: {reason}", agent.name())
}

static SERIAL: AtomicU64 = AtomicU64::new(0);

struct Output {
    success: bool,
    stdout: String,
    stderr: String,
}

/// Runs `program` with `stdin` as input in the empty scratch folder, bounded by `timeout` and `cancel`.
fn run(program: &Path, args: &[&str], stdin: &str, timeout: Duration, cancel: &AtomicBool) -> Result<Output, String> {
    let mut command = Command::new(program);
    command.args(args).current_dir(scratch_dir()?).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    hide_window(&mut command);
    let mut child = command.spawn().map_err(|_| format!("Could not start {}", program.display()))?;
    let input = stdin.to_owned();
    let mut pipe_in = child.stdin.take();
    let writer = std::thread::spawn(move || {
        if let Some(pipe) = pipe_in.as_mut() {
            let _ = pipe.write_all(input.as_bytes());
        }
    });
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(pipe) = pipe {
                let _ = pipe.take(MAX_OUTPUT as u64).read_to_end(&mut bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let stdout = read(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let stderr = read(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|_| "The AI tool stopped unexpectedly")? {
            break status;
        }
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Stopped".into());
        }
        if started.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err("The AI tool took too long to answer".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let _ = writer.join();
    Ok(Output { success: status.success(), stdout: stdout.join().unwrap_or_default(), stderr: stderr.join().unwrap_or_default() })
}

/// An empty folder for the tools to run in, so they see no project files.
fn scratch_dir() -> Result<PathBuf, String> {
    crate::io::agent_files::work_dir()
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
}

fn find_on_path(program: &str) -> Option<PathBuf> {
    let extensions: &[&str] = if cfg!(windows) { &["exe", "cmd", "bat"] } else { &[""] };
    let path = std::env::var_os("PATH")?;
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    // A desktop launch may not inherit the shell's PATH; npm's global folder is where both CLIs install.
    if let Some(appdata) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("npm"));
    }
    if let Some(home) = home_dir() {
        dirs.push(home.join(".local").join("bin"));
    }
    dirs.iter()
        .flat_map(|dir| extensions.iter().map(move |ext| if ext.is_empty() { dir.join(program) } else { dir.join(format!("{program}.{ext}")) }))
        .find(|candidate| candidate.is_file())
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_window(_: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn providers_round_trip_and_stay_distinct_from_http_providers() {
        for agent in Agent::ALL {
            assert_eq!(Agent::from_provider(agent.provider()), Some(agent));
            assert!(!matches!(agent.provider(), "ollama" | "openai" | "gemini"));
        }
        assert_eq!(Agent::from_provider("ollama"), None);
    }

    #[test]
    fn the_users_chosen_model_is_tried_before_the_remembered_one() {
        let order = model_candidates("chosen", Some("remembered".into()), vec!["cached".into(), "chosen".into()]);
        assert_eq!(order, ["chosen", "remembered", "", "cached"]);
        // No choice: the remembered model, then the tool's default.
        assert_eq!(model_candidates(" ", Some("remembered".into()), Vec::new()), ["remembered", ""]);
    }

    #[test]
    fn failure_surfaces_the_tools_own_reason() {
        let out = Output {
            success: false,
            stdout: String::new(),
            stderr: "starting\nERROR: {\"error\":{\"message\":\"The model is not supported\"}}\n".into(),
        };
        let reason = failure(Agent::Codex, &out);
        assert!(reason.contains("The model is not supported") && !reason.contains('{'), "{reason}");
        assert!(refused_model(&reason));
        let silent = Output { success: false, stdout: String::new(), stderr: String::new() };
        assert!(failure(Agent::Claude, &silent).contains("signed in"));
    }
}
