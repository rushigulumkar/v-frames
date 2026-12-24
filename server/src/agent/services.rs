//! The AI services v-frames can talk to directly, and the keys, models and addresses the person
//! saved for them. Keys stay in one file on this computer. They are never sent to the browser.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Tool;
use crate::error::{AppError, Result};

/// What the person saved for one service. No `Debug`, so a key can't end up in a log.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Service {
    pub key: String,
    pub model: String,
    /// Only for a service the person adds themselves.
    pub address: String,
    /// One message may use this many tokens, or as many as it needs if this is 0.
    pub limit: u64,
}

/// A change from the settings. What is left out stays as it is.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Change {
    key: Option<String>,
    model: Option<String>,
    address: Option<String>,
    limit: Option<u64>,
}

pub struct Services {
    file: PathBuf,
    saved: Mutex<BTreeMap<Tool, Service>>,
}

impl Services {
    pub fn open(data: &Path) -> Self {
        let file = data.join("ai-services.json");
        let saved = crate::files::read(&file).unwrap_or_default();
        Self { file, saved: Mutex::new(saved) }
    }

    pub fn get(&self, tool: Tool) -> Service {
        let mut service = self.saved.lock().unwrap_or_else(PoisonError::into_inner).get(&tool).cloned().unwrap_or_default();
        if service.model.is_empty() && tool == Tool::ClaudeApi {
            service.model = "claude-opus-5-6".into();
        }
        if let Some(address) = tool.address() {
            service.address = address.into();
        }
        service
    }

    pub fn change(&self, tool: Tool, change: Change) -> Result<()> {
        let mut saved = self.saved.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = saved.clone();
        let service = next.entry(tool).or_default();
        if let Some(address) = change.address.filter(|_| tool == Tool::Custom) {
            let address = check_address(&address)?;
            if address != service.address {
                // a key belongs to the address it was entered for
                *service = Service { address, ..Service::default() };
            }
        }
        if let Some(key) = change.key {
            let key = key.trim();
            if key.len() > 1000 || key.chars().any(|c| c.is_whitespace() || c.is_control() || !c.is_ascii()) {
                return Err(AppError::bad("That doesn't look like a key. Copy it again, without spaces."));
            }
            service.key = key.into();
        }
        if let Some(model) = change.model {
            service.model = model.trim().chars().take(200).collect();
        }
        if let Some(limit) = change.limit {
            service.limit = limit;
        }
        self.write(&next)?;
        *saved = next;
        Ok(())
    }

    /// Written beside the old file first, so a crash can't leave half a file. Only this user may read it.
    fn write(&self, all: &BTreeMap<Tool, Service>) -> Result<()> {
        let draft = self.file.with_extension("new");
        let _ = std::fs::remove_file(&draft);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&draft)?.write_all(&serde_json::to_vec_pretty(all).map_err(AppError::internal)?)?;
        Ok(std::fs::rename(&draft, &self.file)?)
    }
}

/// A key may only travel encrypted, unless the service runs on this computer.
fn check_address(address: &str) -> Result<String> {
    let address = address.trim().trim_end_matches('/').trim_end_matches("/chat/completions");
    let url = reqwest::Url::parse(address).map_err(|_| AppError::bad("Write the whole address, such as https://api.example.com/v1"))?;
    let here = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if url.host_str().is_none() || !(url.scheme() == "https" || (url.scheme() == "http" && here)) {
        return Err(AppError::bad("The address must start with https://, unless the service runs on this computer"));
    }
    if !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() {
        return Err(AppError::bad("Write only the address, and put the key in its own box"));
    }
    Ok(address.into())
}

/// A picture or a text from one of v-frames' tools.
pub enum Part {
    Text(String),
    Picture { kind: String, data: String },
}

pub fn parts(content: Vec<Value>) -> Vec<Part> {
    content
        .into_iter()
        .filter_map(|part| {
            let string = |name: &str| part[name].as_str().map(String::from);
            match part["type"].as_str()? {
                "text" => string("text").filter(|t| !t.is_empty()).map(Part::Text),
                "image" => Some(Part::Picture { kind: string("mimeType")?, data: string("data")? }),
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_only_travel_encrypted() {
        assert_eq!(check_address("https://api.example.com/v1/").unwrap(), "https://api.example.com/v1");
        assert_eq!(check_address("http://localhost:1234/v1/chat/completions").unwrap(), "http://localhost:1234/v1");
        for bad in ["http://api.example.com/v1", "http://localhost.example.com/v1", "https://me:secret@example.com", "https://example.com/v1?key=1", "file:///etc", "example"] {
            assert!(check_address(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_key_is_kept_and_dropped_with_its_address() {
        let folder = std::env::temp_dir().join(format!("vframes-services-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let services = Services::open(&folder);
        let change = |key: Option<&str>, address: &str| Change { key: key.map(String::from), model: None, address: Some(address.into()), limit: None };
        services.change(Tool::Custom, change(Some("abc"), "https://one.example/v1")).unwrap();
        assert_eq!(Services::open(&folder).get(Tool::Custom).key, "abc");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(folder.join("ai-services.json")).unwrap().permissions().mode() & 0o777, 0o600);
        }
        services.change(Tool::Custom, change(None, "https://two.example/v1")).unwrap();
        assert_eq!(services.get(Tool::Custom).key, "");
        // a known service always keeps its own address
        services.change(Tool::Openai, change(Some("abc"), "https://two.example/v1")).unwrap();
        assert_eq!(services.get(Tool::Openai).address, "https://api.openai.com/v1");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
