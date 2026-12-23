//! The chat: runs the official, unmodified Claude Code on this computer with only v-frames' own
//! tools. The person signs in to it themselves; v-frames never sees or stores a login.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::oneshot;

use crate::engine::{Engine, clean_name};
use crate::error::{AppError, Result};
use crate::{mcp, programs};

const MAX_TEXT: usize = 20_000;

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Saved {
    session: Option<String>,
    messages: Vec<Value>,
}

#[derive(Default)]
struct Chat {
    /// The project this chat belongs to.
    project: String,
    saved: Saved,
    stop: Option<oneshot::Sender<()>>,
}

pub struct Agent {
    engine: Arc<Engine>,
    port: u16,
    chat: Mutex<Chat>,
}

impl Agent {
    pub fn new(engine: Arc<Engine>, port: u16) -> Arc<Self> {
        Arc::new(Self { engine, port, chat: Mutex::default() })
    }

    fn chat(&self) -> MutexGuard<'_, Chat> {
        self.chat.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Which AI tools are on this computer, and whether Claude Code is signed in.
    pub async fn available(&self) -> Value {
        let claude = programs::find("claude");
        let signed_in = match &claude {
            Some(program) => signed_in(program).await,
            None => false,
        };
        let address = format!("http://127.0.0.1:{}/mcp", self.port);
        json!({
            "address": address,
            "tools": [
                {"id": "claude", "name": "Claude Code", "installed": claude.is_some(), "signedIn": signed_in, "chat": true},
                {"id": "codex", "name": "Codex", "installed": programs::find("codex").is_some(), "chat": false},
                {"id": "antigravity", "name": "Antigravity", "installed": programs::find("agy").is_some() || programs::find("antigravity").is_some(), "chat": false},
            ],
        })
    }

    fn file(&self, project: &str) -> Option<PathBuf> {
        Some(self.engine.folders.agent.join(format!("{}.json", clean_name(project)?)))
    }

    /// Switch to the open project's chat.
    async fn follow_project(&self) -> Result<String> {
        let path = self.engine.with(|s| Ok(s.path.clone())).await?.ok_or_else(|| AppError::bad("Open a project first"))?;
        let project = PathBuf::from(path).file_stem().unwrap_or_default().to_string_lossy().to_string();
        let mut chat = self.chat();
        if chat.project != project && chat.stop.is_none() {
            let saved = self.file(&project).and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            *chat = Chat { project: project.clone(), saved, stop: None };
        }
        Ok(project)
    }

    pub async fn history(&self) -> Result<Value> {
        self.follow_project().await?;
        let chat = self.chat();
        Ok(json!({"messages": chat.saved.messages, "working": chat.stop.is_some()}))
    }

    pub async fn start_again(&self) -> Result<Value> {
        let project = self.follow_project().await?;
        {
            let mut chat = self.chat();
            if chat.stop.is_some() {
                return Err(AppError::busy("Stop the current answer first"));
            }
            chat.saved = Saved::default();
        }
        self.save(&project);
        self.history().await
    }

    pub fn stop(&self) {
        if let Some(stop) = self.chat().stop.take() {
            let _ = stop.send(());
        }
    }

    pub async fn send(self: &Arc<Self>, text: String) -> Result<Value> {
        let text = text.trim().to_string();
        if text.is_empty() || text.chars().count() > MAX_TEXT {
            return Err(AppError::bad(format!("Write 1 to {MAX_TEXT} characters")));
        }
        let program = programs::find("claude").ok_or_else(|| AppError::bad("Claude Code isn't installed on this computer"))?;
        let project = self.follow_project().await?;
        let config = self.engine.folders.agent.join("tools.config");
        let address = format!("http://127.0.0.1:{}/mcp", self.port);
        std::fs::write(&config, json!({"mcpServers": {"vframes": {"type": "http", "url": address}}}).to_string())?;
        let (stop, stopped) = oneshot::channel();
        let session = {
            let mut chat = self.chat();
            if chat.stop.is_some() {
                return Err(AppError::busy("Claude is still working. Stop it, or wait for its answer."));
            }
            chat.stop = Some(stop);
            chat.saved.session.clone()
        };
        self.add(&project, json!({"from": "you", "text": text}));
        let agent = self.clone();
        tokio::spawn(async move {
            let ended = agent.run(&project, program, config, session, text, stopped).await;
            if let Err(e) = ended {
                agent.add(&project, json!({"from": "problem", "text": e.message}));
            }
            agent.chat().stop = None;
            agent.engine.announce(json!({"type": "chat", "working": false}));
        });
        Ok(json!({"working": true}))
    }

    async fn run(&self, project: &str, program: PathBuf, config: PathBuf, session: Option<String>, text: String, mut stopped: oneshot::Receiver<()>) -> Result<()> {
        let allowed = mcp::TOOLS.iter().map(|t| format!("mcp__vframes__{t}")).collect::<Vec<_>>().join(",");
        let mut command = Command::new(program);
        command
            .args(["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages", "--strict-mcp-config", "--mcp-config"])
            .arg(&config)
            // none of Claude Code's own tools: no files, no terminal, no web
            .args(["--tools", "", "--allowedTools", &allowed, "--permission-mode", "dontAsk", "--setting-sources", "", "--append-system-prompt", mcp::GUIDE])
            .current_dir(&self.engine.folders.agent)
            .env_remove("CLAUDECODE")
            .env_remove("CLAUDE_CODE_ENTRYPOINT")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        if let Some(session) = session {
            command.args(["--resume", &session]);
        }
        let mut child = command.spawn()?;
        if let Some(mut input) = child.stdin.take() {
            input.write_all(text.as_bytes()).await?;
        }
        let output = child.stdout.take().ok_or_else(|| AppError::internal("Claude Code gave no output"))?;
        let mut lines = BufReader::new(output).lines();
        let mut answered = false;
        loop {
            let line = tokio::select! {
                line = lines.next_line() => line?,
                _ = &mut stopped => {
                    let _ = child.kill().await;
                    self.add(project, json!({"from": "note", "text": "Stopped"}));
                    return Ok(());
                }
            };
            let Some(line) = line else { break };
            let Ok(event) = serde_json::from_str::<Value>(&line) else { continue };
            answered |= event["type"] == "result";
            self.on_event(project, &event)?;
        }
        child.wait().await?;
        if answered { Ok(()) } else { Err(AppError::internal("Claude Code stopped without an answer")) }
    }

    fn on_event(&self, project: &str, event: &Value) -> Result<()> {
        match event["type"].as_str().unwrap_or_default() {
            "system" if event["subtype"] == "init" => {
                self.chat().saved.session = event["session_id"].as_str().map(String::from);
                self.save(project);
            }
            "stream_event" => {
                if let Some(text) = event["event"]["delta"]["text"].as_str() {
                    self.engine.announce(json!({"type": "chat", "working": true, "typing": text}));
                }
            }
            "assistant" => {
                for part in event["message"]["content"].as_array().into_iter().flatten() {
                    match part["type"].as_str().unwrap_or_default() {
                        "text" => self.add(project, json!({"from": "claude", "text": part["text"]})),
                        "tool_use" => {
                            let name = part["name"].as_str().unwrap_or_default().trim_start_matches("mcp__vframes__");
                            self.add(project, json!({"from": "tool", "tool": name, "text": part["input"]["label"]}));
                        }
                        _ => {}
                    }
                }
            }
            "result" if event["is_error"] == true => {
                let why = event["result"].as_str().unwrap_or("Claude Code reported a problem");
                return Err(AppError::internal(explain(why)));
            }
            _ => {}
        }
        Ok(())
    }

    fn add(&self, project: &str, message: Value) {
        self.chat().saved.messages.push(message.clone());
        self.save(project);
        self.engine.announce(json!({"type": "chat", "working": self.chat().stop.is_some(), "message": message}));
    }

    fn save(&self, project: &str) {
        let saved = serde_json::to_vec(&self.chat().saved);
        if let (Some(file), Ok(bytes)) = (self.file(project), saved)
            && let Err(e) = std::fs::write(file, bytes)
        {
            eprintln!("The chat could not be saved: {e}");
        }
    }
}

async fn signed_in(program: &PathBuf) -> bool {
    let asked = Command::new(program)
        .args(["auth", "status"])
        .env_remove("CLAUDECODE")
        .env_remove("CLAUDE_CODE_ENTRYPOINT")
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let Ok(Ok(answer)) = tokio::time::timeout(std::time::Duration::from_secs(15), asked).await else { return false };
    serde_json::from_slice::<Value>(&answer.stdout).is_ok_and(|v| v["loggedIn"] == true)
}

fn explain(why: &str) -> String {
    let lower = why.to_lowercase();
    if lower.contains("authenticat") || lower.contains("log in") || lower.contains("/login") || lower.contains("oauth") {
        return "Claude Code is signed out. Open a terminal, run `claude auth login`, then send your message again.".into();
    }
    why.to_string()
}
