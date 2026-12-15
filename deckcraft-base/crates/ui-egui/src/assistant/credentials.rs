//! Credentials never enter UiState, chat messages, provider settings or document packages.
use deckcraft_engine::cmd::assistant::Config;

pub(super) fn identity(config: &Config) -> String {
    serde_json::json!([config.provider, config.endpoint, config.model, config.key_env]).to_string()
}

pub(super) fn save(config: &Config, key: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > 8192 || key.contains(['\r', '\n']) {
        return Err("Invalid API key".into());
    }
    store(config, Some(key)).map(|_| ())
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn load(config: &Config) -> Result<Option<String>, String> {
    // Ollama needs no key; a command-line agent signs in with its own account.
    if config.provider == "ollama" || config.provider.ends_with("-cli") {
        return Ok(None);
    }
    store(config, None)
}

#[cfg(all(not(test), any(target_os = "windows", target_os = "macos")))]
fn store(config: &Config, key: Option<&str>) -> Result<Option<String>, String> {
    let entry = keyring::Entry::new("VietSlide.AI", &identity(config)).map_err(|_| "Could not access the operating system credential store")?;
    if let Some(key) = key {
        entry.set_password(key).map_err(|_| "Could not save API key in the operating system credential store")?;
        return Ok(None);
    }
    match entry.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("Could not read API key from the operating system credential store".into()),
    }
}

#[cfg(all(not(test), not(any(target_os = "windows", target_os = "macos"))))]
fn store(_: &Config, key: Option<&str>) -> Result<Option<String>, String> {
    if key.is_some() { Err("Secure key storage is unavailable on this platform; use an environment variable".into()) } else { Ok(None) }
}

#[cfg(test)]
thread_local! { static KEYS: std::cell::RefCell<std::collections::HashMap<String,String>> = std::cell::RefCell::default(); }
#[cfg(test)]
fn store(config: &Config, key: Option<&str>) -> Result<Option<String>, String> {
    Ok(KEYS.with(|keys| {
        let mut keys = keys.borrow_mut();
        if let Some(key) = key {
            keys.insert(identity(config), key.to_owned());
        }
        keys.get(&identity(config)).cloned()
    }))
}
