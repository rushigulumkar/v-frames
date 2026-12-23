//! The chat: runs the official, unmodified Claude Code, Codex or Antigravity on this computer and
//! gives it v-frames' own editing tools. The person signs in to each tool themselves; v-frames
//! never sees or stores a login.

mod acp;
mod process;
mod steps;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::engine::{Engine, clean_name};
use crate::error::{AppError, Result};
use crate::{mcp, programs};
use process::{Program, asks};
use steps::Step;

const MAX_TEXT: usize = 20_000;
/// One request may use this many tools and this much time. Then it stops and asks the person.
const MAX_TOOLS: usize = 150;
const MAX_TIME: Duration = Duration::from_secs(45 * 60);
/// How much of the chat a tool that joins later gets to read.
const MAX_EARLIER: usize = 12;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    #[default]
    Claude,
    Codex,
    Antigravity,
}

impl Tool {
    const ALL: [Self; 3] = [Self::Claude, Self::Codex, Self::Antigravity];

    fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
        }
    }

    fn program(self) -> Option<PathBuf> {
        programs::find(match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Antigravity => "agy",
        })
    }

    /// What the person runs in a terminal to sign in.
    fn sign_in(self) -> &'static str {
        match self {
            Self::Claude => "claude auth login",
            Self::Codex => "codex login",
            Self::Antigravity => "agy",
        }
    }

    /// Whether the person is signed in. Antigravity has no way to ask, so it answers nothing.
    async fn signed_in(self, program: &PathBuf) -> Option<bool> {
        match self {
            Self::Claude => {
                let answer = asks(program, &["auth", "status"]).await;
                Some(answer.and_then(|a| serde_json::from_slice::<Value>(&a.stdout).ok()).is_some_and(|v| v["loggedIn"] == true))
            }
            Self::Codex => Some(asks(program, &["login", "status"]).await.is_some_and(|a| a.status.success())),
            Self::Antigravity => None,
        }
    }

    /// Say what to do when the tool's problem is that nobody is signed in.
    fn explain(self, why: &str) -> String {
        let lower = why.to_lowercase();
        let signed_out = ["authenticat", "log in", "logged in", "login", "oauth", "401", "sign in"].iter().any(|w| lower.contains(w));
        if signed_out {
            return format!("{} is signed out. Open a terminal, run `{}`, then send your message again.", self.name(), self.sign_in());
        }
        why.to_string()
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Saved {
    /// Each tool keeps its own memory of the chat, found again by this id.
    sessions: BTreeMap<Tool, String>,
    tool: Tool,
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

/// One message on its way to one tool.
struct Job {
    project: String,
    tool: Tool,
    program: PathBuf,
    session: Option<String>,
    text: String,
}

impl Agent {
    pub fn new(engine: Arc<Engine>, port: u16) -> Arc<Self> {
        Arc::new(Self { engine, port, chat: Mutex::default() })
    }

    fn chat(&self) -> MutexGuard<'_, Chat> {
        self.chat.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn address(&self) -> String {
        format!("http://127.0.0.1:{}/mcp", self.port)
    }

    /// Which AI tools are on this computer, and whether the person is signed in to them.
    pub async fn available(&self) -> Value {
        let look = |tool: Tool| async move {
            let program = tool.program();
            let signed_in = match &program {
                Some(program) => tool.signed_in(program).await,
                None => Some(false),
            };
            json!({"id": tool, "name": tool.name(), "installed": program.is_some(), "signedIn": signed_in, "signIn": tool.sign_in()})
        };
        let [claude, codex, antigravity] = Tool::ALL;
        let tools = tokio::join!(look(claude), look(codex), look(antigravity));
        json!({"address": self.address(), "tools": [tools.0, tools.1, tools.2]})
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
        Ok(json!({"messages": chat.saved.messages, "tool": chat.saved.tool, "working": chat.stop.is_some()}))
    }

    pub async fn start_again(&self) -> Result<Value> {
        let project = self.follow_project().await?;
        {
            let mut chat = self.chat();
            if chat.stop.is_some() {
                return Err(AppError::busy("Stop the current answer first"));
            }
            chat.saved = Saved { tool: chat.saved.tool, ..Saved::default() };
        }
        self.save(&project);
        self.history().await
    }

    pub fn stop(&self) {
        if let Some(stop) = self.chat().stop.take() {
            let _ = stop.send(());
        }
    }

    pub async fn send(self: &Arc<Self>, tool: Option<Tool>, text: String) -> Result<Value> {
        let text = text.trim().to_string();
        if text.is_empty() || text.chars().count() > MAX_TEXT {
            return Err(AppError::bad(format!("Write 1 to {MAX_TEXT} characters")));
        }
        let project = self.follow_project().await?;
        let tool = tool.unwrap_or_else(|| self.chat().saved.tool);
        let program = tool.program().ok_or_else(|| AppError::bad(format!("{} isn't installed on this computer", tool.name())))?;
        let (stop, stopped) = oneshot::channel();
        let (session, earlier) = {
            let mut chat = self.chat();
            if chat.stop.is_some() {
                return Err(AppError::busy("The assistant is still working. Stop it, or wait for its answer."));
            }
            chat.stop = Some(stop);
            chat.saved.tool = tool;
            (chat.saved.sessions.get(&tool).cloned(), earlier(&chat.saved.messages))
        };
        self.add(&project, json!({"from": "you", "text": text}));
        let text = match session {
            Some(_) => text,
            None => first_message(tool, &earlier, &text),
        };
        let agent = self.clone();
        tokio::spawn(async move {
            let job = Job { project, tool, program, session, text };
            let ended = tokio::select! {
                ended = agent.run(&job) => ended,
                () = tokio::time::sleep(MAX_TIME) => Err(AppError::internal("This took too long, so it was stopped. Look at what is done so far, then tell the assistant how to go on.")),
                _ = stopped => {
                    agent.add(&job.project, json!({"from": "note", "text": "Stopped"}));
                    Ok(())
                }
            };
            if let Err(e) = ended {
                agent.add(&job.project, json!({"from": "problem", "text": tool.explain(&e.message)}));
            }
            agent.chat().stop = None;
            agent.engine.announce(json!({"type": "chat", "working": false}));
        });
        Ok(json!({"working": true}))
    }

    async fn run(&self, job: &Job) -> Result<()> {
        let mut turn = Turn { agent: self, job, tools: 0 };
        match job.tool {
            Tool::Antigravity => acp::talk(&mut turn, &self.address(), &self.engine.folders.agent).await,
            Tool::Claude => self.read_lines(&mut turn, self.claude(job)?, steps::claude).await,
            Tool::Codex => self.read_lines(&mut turn, self.codex(job), steps::codex).await,
        }
    }

    fn claude(&self, job: &Job) -> Result<Program> {
        let config = self.engine.folders.agent.join("tools.config");
        std::fs::write(&config, json!({"mcpServers": {"vframes": {"type": "http", "url": self.address()}}}).to_string())?;
        let allowed = mcp::TOOLS.iter().map(|t| format!("mcp__vframes__{t}")).collect::<Vec<_>>().join(",");
        let mut program = Program::new(&job.program, &self.engine.folders.agent);
        program
            .args(["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages", "--strict-mcp-config", "--mcp-config"])
            .arg(config)
            // none of Claude Code's own tools: no files, no terminal, no web
            .args(["--tools", "", "--allowedTools", &allowed, "--permission-mode", "dontAsk", "--setting-sources", ""]);
        if let Some(session) = &job.session {
            program.args(["--resume", session]);
        }
        Ok(program)
    }

    fn codex(&self, job: &Job) -> Program {
        let mut program = Program::new(&job.program, &self.engine.folders.agent);
        program.args(["exec", "--json", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules", "--sandbox", "read-only"]);
        let address = format!("mcp_servers.vframes.url={}", self.address());
        for setting in [
            // none of Codex's own tools
            "features.shell_tool=false",
            "features.view_image=false",
            "features.apps=false",
            "features.multi_agent=false",
            "features.hooks=false",
            "web_search=disabled",
            "project_doc_max_bytes=0",
            "approval_policy=never",
            &address,
            "mcp_servers.vframes.required=true",
            "mcp_servers.vframes.default_tools_approval_mode=approve",
            "mcp_servers.vframes.tool_timeout_sec=900",
        ] {
            program.args(["-c", setting]);
        }
        if let Some(session) = &job.session {
            program.args(["resume", session]);
        }
        program.args(["-"]);
        program
    }

    /// Claude Code and Codex: the message goes in, and one JSON event per line comes out.
    async fn read_lines(&self, turn: &mut Turn<'_>, program: Program, read: fn(&Value) -> Vec<Step>) -> Result<()> {
        let mut running = program.start()?;
        running.write(&turn.job.text).await?;
        running.finish_writing();
        while let Some(event) = running.next().await? {
            for step in read(&event) {
                if turn.take(step)? {
                    running.wait().await;
                    return Ok(());
                }
            }
        }
        Err(AppError::internal(running.why_it_ended(turn.job.tool.name()).await))
    }

    fn add(&self, project: &str, message: Value) {
        self.chat().saved.messages.push(message.clone());
        self.save(project);
        let working = self.chat().stop.is_some();
        self.engine.announce(json!({"type": "chat", "working": working, "message": message}));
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

/// The answer to one message, shown as it arrives.
struct Turn<'a> {
    agent: &'a Agent,
    job: &'a Job,
    tools: usize,
}

impl Turn<'_> {
    /// Show one step. `true` means the tool has finished its answer.
    fn take(&mut self, step: Step) -> Result<bool> {
        let (agent, project) = (self.agent, self.job.project.as_str());
        match step {
            Step::Session(id) => {
                agent.chat().saved.sessions.insert(self.job.tool, id);
                agent.save(project);
            }
            Step::Typing(text) => agent.engine.announce(json!({"type": "chat", "working": true, "typing": text})),
            Step::Says(text) => {
                if !text.trim().is_empty() {
                    agent.add(project, json!({"from": "assistant", "by": self.job.tool, "text": text.trim()}));
                }
            }
            Step::Uses { tool, label } => {
                self.tools += 1;
                agent.add(project, json!({"from": "tool", "tool": tool, "text": label}));
                if self.tools > MAX_TOOLS {
                    return Err(AppError::internal(format!("It used its tools {MAX_TOOLS} times for one request, so it was stopped. Look at what is done so far, then tell the assistant how to go on.")));
                }
            }
            Step::Failed(why) => return Err(AppError::internal(why)),
            Step::Done => return Ok(true),
        }
        Ok(false)
    }
}

/// The last things that were said, for a tool that joins a chat already under way.
fn earlier(messages: &[Value]) -> String {
    let said: Vec<String> = messages
        .iter()
        .filter_map(|m| {
            let who = match m["from"].as_str()? {
                "you" => "Person",
                "assistant" => "Assistant",
                _ => return None,
            };
            Some(format!("{who}: {}", m["text"].as_str()?.chars().take(600).collect::<String>()))
        })
        .collect();
    said[said.len().saturating_sub(MAX_EARLIER)..].join("\n")
}

/// The working rules, then what was said before, then the message.
fn first_message(tool: Tool, earlier: &str, text: &str) -> String {
    let own_tools = if tool == Tool::Antigravity { " Use only the tools of the `vframes` server. Every other tool is refused." } else { "" };
    let before = if earlier.is_empty() { String::new() } else { format!("\n\nEarlier in this chat:\n{earlier}") };
    format!("{}{own_tools}{before}\n\nThe person says:\n{text}", mcp::GUIDE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_that_joins_later_reads_what_was_said() {
        let messages = [json!({"from": "you", "text": "Make it shorter"}), json!({"from": "tool", "tool": "edit"}), json!({"from": "assistant", "by": "claude", "text": "Done"})];
        let text = first_message(Tool::Codex, &earlier(&messages), "Add music");
        assert!(text.starts_with(mcp::GUIDE));
        assert!(text.contains("Person: Make it shorter\nAssistant: Done"));
        assert!(text.ends_with("The person says:\nAdd music"));
    }

    #[test]
    fn a_signed_out_tool_says_how_to_sign_in() {
        assert!(Tool::Codex.explain("401 Unauthorized").contains("codex login"));
        assert!(Tool::Claude.explain("Not logged in · Please run /login").contains("claude auth login"));
        assert_eq!(Tool::Claude.explain("Usage limit reached"), "Usage limit reached");
    }
}
