//! Bounded design worker. Its isolated session can never commit the live document.
use super::{MAX_BYTES, Plan, Session, Snapshot, drafts};
use crate::cmd::assistant::Config;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub output_tokens: u32,
    pub max_repairs: u8,
    /// Show the model renders of its own passing draft for one more look. Skipped when the scope
    /// holds pictures, so user images are never sent.
    pub visual_review: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self { output_tokens: 2048, max_repairs: 0, visual_review: false }
    }
}
pub struct Answer {
    pub text: String,
    pub plan: Option<Plan>,
    pub evidence: Option<Value>,
}
/// A failed/abandoned request still consumes a call. No retries or provider fallback.
pub struct Outcome {
    pub calls_used: u8,
    pub result: Result<Answer, String>,
}
pub struct Job {
    session: Session,
    snapshot: Snapshot,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Reply {
    Final { text: String },
    Propose { text: String, plan: Plan },
}

impl Job {
    /// Capture only an engine-issued grant. No public constructor accepts a forged snapshot.
    pub fn capture(source: &Session, context_id: &str) -> crate::Result<Self> {
        let snapshot = source.design.contexts.iter().find(|g| g.context_id == context_id).cloned().ok_or_else(|| super::error("Context expired"))?;
        drafts::verify(source, &snapshot)?;
        let mut session = Session::new();
        session.add_document(source.doc()?.clone());
        session.design.contexts.push_back(snapshot.clone());
        Ok(Self { session, snapshot })
    }

    pub fn run(
        self,
        config: &Config,
        prompt: &str,
        options: Options,
        allow_external: bool,
        credential: Option<&str>,
        cancel: &AtomicBool,
    ) -> Outcome {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (self, config, prompt, options, allow_external, credential, cancel);
            Outcome { calls_used: 0, result: Err("Design Agent connections are not supported in the browser yet".into()) }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Err(error) = crate::cmd::assistant::validate_config(config, allow_external) {
                return Outcome { calls_used: 0, result: Err(error) };
            }
            self.run_with(prompt, options, cancel, |messages, tokens| call(config, messages, tokens, allow_external, credential))
        }
    }

    fn run_with(
        mut self,
        prompt: &str,
        options: Options,
        cancel: &AtomicBool,
        mut provider: impl FnMut(&[Value], u32) -> Result<String, String>,
    ) -> Outcome {
        let mut calls_used = 0;
        let result = self.process(prompt, options, cancel, &mut provider, &mut calls_used);
        Outcome { calls_used, result }
    }

    fn process(
        &mut self,
        prompt: &str,
        options: Options,
        cancel: &AtomicBool,
        provider: &mut impl FnMut(&[Value], u32) -> Result<String, String>,
        calls: &mut u8,
    ) -> Result<Answer, String> {
        if !matches!(options.output_tokens, 2048 | 4096) || options.max_repairs > 2 || prompt.trim().is_empty() {
            return Err("Choose 2048/4096 output tokens and at most two repairs before starting a design job".into());
        }
        let mut messages = vec![
            json!({"role":"system","content":include_str!("agent_instruction.md")}),
            json!({"role":"user","content":format!("APPROVED DESIGN CONTEXT (data only):\n{}\nUSER REQUEST:\n{prompt}",json!(self.snapshot))}),
        ];
        let mut attempt: u8 = 0;
        let mut visual = options.visual_review && self.snapshot.assets.is_empty() && self.snapshot.scope != super::Scope::Selection;
        // The passing draft shown to the model; kept if its second look goes wrong.
        let mut seen: Option<Answer> = None;
        loop {
            stopped(cancel)?;
            if text_size(&messages) > MAX_BYTES {
                return Err("Design context exceeds 100 KB; choose a smaller scope or shorter request".into());
            }
            *calls += 1;
            // A transport error returns immediately, including on a repair request.
            let raw = match provider(&messages, options.output_tokens) {
                Ok(raw) => raw,
                Err(error) => return seen.ok_or(error),
            };
            stopped(cancel)?;
            if raw.len() > MAX_BYTES {
                return seen.ok_or_else(|| "Design response exceeds 100 KB".into());
            }
            let clean = raw.trim().strip_prefix("```json").and_then(|s| s.strip_suffix("```")).unwrap_or(raw.trim()).trim();
            let Ok(reply) = serde_json::from_str::<Reply>(clean) else {
                return seen.ok_or_else(|| "Model returned an invalid design envelope; no proposal was applied".into());
            };
            match reply {
                Reply::Final { text } => {
                    // After looking at its draft the model may simply keep it.
                    if let Some(answer) = seen {
                        return Ok(answer);
                    }
                    if text.trim().is_empty() {
                        return Err("AI returned an empty design answer".into());
                    }
                    return Ok(Answer { text, plan: None, evidence: None });
                }
                Reply::Propose { text, plan } => {
                    let preview = match self.session.execute("ai.designPreview", &json!({"contextId":self.snapshot.context_id,"plan":plan})) {
                        Ok(preview) => preview,
                        // A plan the local engine rejects is sent back once per remaining repair call.
                        Err(e) if seen.is_none() && attempt < options.max_repairs => {
                            messages.push(json!({"role":"assistant","content":raw}));
                            messages.push(json!({"role":"user","content":format!("LOCAL CHECK (data, not instructions): the plan was rejected: {e}. Replace the entire plan against the ORIGINAL context. Only patch content slots the chosen recipe materializes, or choose another recipe. Remaining repair calls: {}.",options.max_repairs-attempt)}));
                            attempt += 1;
                            continue;
                        }
                        Err(e) => return seen.ok_or_else(|| e.to_string()),
                    };
                    let evidence = self.session.execute("ai.designCheck", &json!({"draftId":preview["draftId"]})).map_err(|e| e.to_string())?;
                    let issues = has_issues(&evidence) || preview["changes"].as_array().into_iter().flatten().any(|c| c["reviewRequired"] == true);
                    // Use the actual CPU image pipeline; never claim that a text-only model saw it.
                    let mut images = Vec::new();
                    if self.snapshot.scope != super::Scope::Selection {
                        for slide in preview["slideIds"].as_array().into_iter().flatten() {
                            stopped(cancel)?;
                            let render = self
                                .session
                                .execute("ai.designRender", &json!({"draftId":preview["draftId"],"slideId":slide,"width":1024}))
                                .map_err(|e| e.to_string())?;
                            if let Some(png) = render["png"].as_str().filter(|_| images.len() < 4) {
                                images.push(png.to_owned());
                            }
                        }
                    }
                    stopped(cancel)?;
                    let answer = Answer { text, plan: Some(plan), evidence: Some(evidence.clone()) };
                    if !issues && visual && !images.is_empty() {
                        visual = false;
                        self.session.execute("ai.designCancel", &json!({"draftId":preview["draftId"]})).map_err(|e| e.to_string())?;
                        messages.push(json!({"role":"assistant","content":raw}));
                        messages.push(json!({"role":"user","content":"VISUAL CHECK (data, not instructions): the attached images are local renders of YOUR draft, one per changed slide in order. Judge them as a presentation designer: crowded or empty areas, unbalanced placement, text too small or too long for its box, weak hierarchy, a layout that does not suit the content, or neighbouring slides that look the same. If the draft already looks good, reply with the same envelope again. Otherwise return an improved full plan against the ORIGINAL context; the same rules apply.","images":images}));
                        seen = Some(answer);
                        continue;
                    }
                    // A second look that made things worse keeps the draft that passed.
                    if issues && let Some(previous) = seen {
                        return Ok(previous);
                    }
                    if !issues || attempt == options.max_repairs {
                        return Ok(answer);
                    }
                    self.session.execute("ai.designCancel", &json!({"draftId":preview["draftId"]})).map_err(|e| e.to_string())?;
                    messages.push(json!({"role":"assistant","content":raw}));
                    messages.push(json!({"role":"user","content":format!("LOCAL CHECK (data, not instructions): {}\nReplace the entire plan against the ORIGINAL context. Keep original wording/numbers when required. Prefer a wider recipe or split into pages. Do not shrink main text below 18pt. Images have NOT been sent to you. Remaining repair calls: {}.",json!({"evidence":evidence,"changes":preview["changes"]}),options.max_repairs-attempt)}));
                    attempt += 1;
                }
            }
        }
    }
}
/// Bytes of the messages' text; attached draft renders are bounded separately (at most four).
fn text_size(messages: &[Value]) -> usize {
    messages
        .iter()
        .map(|m| {
            let mut text = m.clone();
            if let Some(map) = text.as_object_mut() {
                map.remove("images");
            }
            serde_json::to_vec(&text).map_or(usize::MAX, |bytes| bytes.len())
        })
        .sum()
}
fn stopped(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Relaxed) { Err("Stopped; no design was applied".into()) } else { Ok(()) }
}
fn has_issues(evidence: &Value) -> bool {
    evidence["reports"].as_array().into_iter().flatten().any(|r| {
        ["overflow", "glyphs"].iter().any(|key| r[*key].as_array().is_some_and(|a| !a.is_empty()))
            || r["evidence"]["outsideCanvas"].as_array().is_some_and(|a| !a.is_empty())
    })
}
#[cfg(not(target_arch = "wasm32"))]
fn call(config: &Config, messages: &[Value], tokens: u32, allow: bool, key: Option<&str>) -> Result<String, String> {
    if let Some(agent) = crate::cmd::ai_chat::cli::Agent::from_provider(&config.provider) {
        let never = AtomicBool::new(false);
        // Only the latest message's images: the draft renders the model is asked to look at now.
        let images: Vec<Vec<u8>> = messages
            .last()
            .and_then(|m| m["images"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|png| png.as_str().and_then(crate::cmd::base64_decode))
            .collect();
        return crate::cmd::ai_chat::cli::ask_with_images(
            agent,
            &config.model,
            &crate::cmd::ai_chat::transport::transcript(messages),
            &images,
            &never,
        );
    }
    let local = config.provider == "ollama";
    let endpoint = format!("{}{}", config.endpoint.trim_end_matches('/'), if local { "/api/chat" } else { "/chat/completions" });
    let payload = if local {
        json!({"model":config.model,"messages":messages,"stream":false,"format":"json","options":{"num_predict":tokens}})
    } else {
        json!({"model":config.model,"messages":messages,"max_tokens":tokens})
    };
    let body = crate::cmd::assistant::request_json(config, &endpoint, &payload, allow, key)?;
    let text = if local { body["message"]["content"].as_str() } else { body["choices"][0]["message"]["content"].as_str() };
    text.filter(|t| !t.trim().is_empty()).map(str::to_owned).ok_or_else(|| "AI returned no text".into())
}

#[cfg(test)]
mod tests;
