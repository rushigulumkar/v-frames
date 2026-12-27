//! The chat. It gives an AI v-frames' own editing tools and skills, in one of two ways: it runs the
//! official, unmodified Claude Code, Codex or Antigravity on this computer, where the person signs
//! in themselves; or it talks to an AI service such as the Claude API with the person's own key.

mod acp;
mod claude_api;
mod limit;
mod open_api;
mod process;
mod services;
mod steps;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use anthropic::types::beta::messages::BetaMessageParam;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::engine::{Engine, clean_name};
use crate::error::{AppError, Result};
use crate::mcp::{self, Line, Tools};
use crate::{programs, skills};
use process::{Program, asks};
pub use services::Change;
use services::{Service, Services};
use steps::{Step, Used};

/// The message with the text files in it. `web/lib/values.ts` has the same number.
const MAX_TEXT: usize = 100_000;
/// One request may use this many tools and this much time. Then it stops and asks the person.
const MAX_TOOLS: usize = 150;
const MAX_TIME: Duration = Duration::from_secs(45 * 60);
/// The longest one tool may take: cutting someone out or measuring depth looks at every frame.
const TOOL_SECONDS: u32 = 900;
/// How much of the chat a tool that joins later gets to read.
const MAX_EARLIER: usize = 12;
/// How long what is left on the plan stays true while nobody chats here.
const LIMIT_AGE: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    #[default]
    Claude,
    Codex,
    Antigravity,
    ClaudeApi,
    Openai,
    Gemini,
    Openrouter,
    Ollama,
    /// Any other service that speaks OpenAI's Chat Completions.
    Custom,
}

impl Tool {
    /// The programs on this computer.
    const APPS: [Self; 3] = [Self::Claude, Self::Codex, Self::Antigravity];
    /// The services v-frames talks to itself.
    const SERVICES: [Self; 6] = [Self::ClaudeApi, Self::Openai, Self::Gemini, Self::Openrouter, Self::Ollama, Self::Custom];

    fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
            Self::ClaudeApi => "Claude",
            Self::Openai => "OpenAI",
            Self::Gemini => "Gemini",
            Self::Openrouter => "OpenRouter",
            Self::Ollama => "Ollama",
            Self::Custom => "Your own service",
        }
    }

    /// Where a known service answers.
    fn address(self) -> Option<&'static str> {
        match self {
            Self::Openai => Some("https://api.openai.com/v1"),
            Self::Gemini => Some("https://generativelanguage.googleapis.com/v1beta/openai"),
            Self::Openrouter => Some("https://openrouter.ai/api/v1"),
            Self::Ollama => Some("http://localhost:11434/v1"),
            _ => None,
        }
    }

    /// Where the person gets a key.
    fn key_page(self) -> Option<&'static str> {
        match self {
            Self::ClaudeApi => Some("https://platform.claude.com/settings/keys"),
            Self::Openai => Some("https://platform.openai.com/api-keys"),
            Self::Gemini => Some("https://aistudio.google.com/apikey"),
            Self::Openrouter => Some("https://openrouter.ai/settings/keys"),
            _ => None,
        }
    }

    fn is_service(self) -> bool {
        Self::SERVICES.contains(&self)
    }

    /// What is still missing before this service can answer.
    fn missing(self, service: &Service) -> Option<&'static str> {
        if self == Self::Custom && service.address.is_empty() {
            return Some("address");
        }
        let connected = !service.key.is_empty() || matches!(self, Self::Ollama | Self::Custom) || (self == Self::ClaudeApi && claude_api::found_here());
        if !connected {
            return Some("key");
        }
        service.model.is_empty().then_some("model")
    }

    fn program(self) -> Option<PathBuf> {
        programs::find(match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Antigravity => "agy",
            _ => return None,
        })
    }

    /// What the person runs in a terminal to sign in.
    fn sign_in(self) -> &'static str {
        match self {
            Self::Claude => "claude auth login",
            Self::Codex => "codex login",
            Self::Antigravity => "agy login --no-browser",
            _ => "",
        }
    }

    /// Whether the person is signed in.
    async fn signed_in(self, program: &PathBuf) -> Option<bool> {
        match self {
            Self::Claude => {
                let answer = asks(program, &["auth", "status"]).await;
                Some(answer.and_then(|a| serde_json::from_slice::<Value>(&a.stdout).ok()).is_some_and(|v| v["loggedIn"] == true))
            }
            Self::Codex => Some(asks(program, &["login", "status"]).await.is_some_and(|a| a.status.success())),
            Self::Antigravity => Some(asks(program, &["login", "--status"]).await.is_some_and(|a| a.status.success())),
            _ => None,
        }
    }

    /// Say what to do when the tool's problem is that nobody is signed in.
    fn explain(self, why: &str) -> String {
        if self.is_service() {
            return why.to_string();
        }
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
    /// What v-frames could do when that memory began. A program keeps the tools and rules it was first
    /// given, so after an update it would go on with the old ones.
    knew: BTreeMap<Tool, String>,
    tool: Tool,
    messages: Vec<Value>,
    /// An answer is being written. Still true when v-frames starts again: it was cut off.
    working: bool,
    /// The tokens of the whole project, also from chats that were deleted, and of the last message.
    used: Used,
    last: Used,
    /// The last total Codex gave, and the chat of its own that it belongs to.
    codex_total: (String, Used),
}

impl Saved {
    fn used(&self) -> Value {
        json!({"project": self.used, "last": self.last})
    }
}

#[derive(Default)]
struct Chat {
    /// The project this chat belongs to.
    project: String,
    saved: Saved,
    /// Set while an answer is being written, and used to stop it.
    stop: Option<Arc<Notify>>,
}

/// What a service has read and answered so far. It only grows, and only by whole rounds, so it
/// can go on after a stop. It isn't saved: after a restart the AI reads the last messages again.
#[derive(Default)]
struct Memory {
    /// The project, the service and, where it matters, the model it belongs to.
    of: Option<(String, Tool, String)>,
    claude: Vec<BetaMessageParam>,
    other: Vec<Value>,
}

pub struct Agent {
    engine: Arc<Engine>,
    port: u16,
    chat: Mutex<Chat>,
    tools: Arc<Tools>,
    services: Services,
    memory: tokio::sync::Mutex<Memory>,
    /// How many messages were answered, so that what is left is asked again after each one.
    answered: AtomicU64,
    /// What was left on the plans of Claude Code and Antigravity when v-frames last asked.
    limits: [tokio::sync::Mutex<Option<(u64, Instant, Value)>>; 2],
}

/// What answers one message.
enum With {
    Program(PathBuf),
    Service(Service),
}

/// One message on its way to one tool.
#[derive(Clone)]
struct Job {
    project: String,
    tool: Tool,
    session: Option<String>,
    text: String,
}

impl Agent {
    pub fn new(engine: Arc<Engine>, tools: Arc<Tools>, lines: UnboundedReceiver<Line>, port: u16) -> Arc<Self> {
        let services = Services::open(&engine.folders.data);
        let agent = Arc::new(Self { engine, port, chat: Mutex::default(), tools, services, memory: tokio::sync::Mutex::default(), answered: AtomicU64::default(), limits: Default::default() });
        tokio::spawn(keep_lines(lines, Arc::downgrade(&agent)));
        agent
    }

    fn chat(&self) -> MutexGuard<'_, Chat> {
        self.chat.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn address(&self) -> String {
        format!("http://127.0.0.1:{}/mcp", self.port)
    }

    /// Which AI tools are on this computer, which services are connected, and what is missing.
    /// It says whether a key is saved, never the key.
    pub async fn available(&self) -> Value {
        let look = |tool: Tool| async move {
            let program = tool.program();
            let signed_in = match &program {
                Some(program) => tool.signed_in(program).await,
                None => Some(false),
            };
            json!({"id": tool, "name": tool.name(), "installed": program.is_some(), "signedIn": signed_in, "signIn": tool.sign_in()})
        };
        let [claude, codex, antigravity] = Tool::APPS;
        let tools = tokio::join!(look(claude), look(codex), look(antigravity));
        let services: Vec<Value> = Tool::SERVICES
            .into_iter()
            .map(|tool| {
                let service = self.services.get(tool);
                json!({
                    "id": tool, "name": tool.name(), "model": service.model, "missing": tool.missing(&service), "keySaved": !service.key.is_empty(),
                    "address": if tool == Tool::Custom { Some(service.address) } else { None }, "keyPage": tool.key_page(), "limit": service.limit,
                })
            })
            .collect();
        json!({"address": self.address(), "tools": [tools.0, tools.1, tools.2], "services": services})
    }

    /// What is left on the person's plan. Claude Code and Antigravity tell, and it is about their
    /// whole account, not about one project.
    pub async fn limit(&self, tool: Tool) -> Value {
        let known = match tool {
            Tool::Claude => &self.limits[0],
            Tool::Antigravity => &self.limits[1],
            _ => return json!({"limits": null}),
        };
        let Some(program) = tool.program() else { return json!({"limits": null}) };
        let mut known = known.lock().await;
        let answered = self.answered.load(Ordering::Relaxed);
        if let Some((after, at, limit)) = &*known
            && *after == answered
            && at.elapsed() < LIMIT_AGE
        {
            return limit.clone();
        }
        let limits = match tool {
            Tool::Claude => limit::claude(&program, &self.engine.folders.agent).await,
            _ => limit::antigravity(&program).await,
        };
        let limit = json!({"limits": limits});
        *known = Some((answered, Instant::now(), limit.clone()));
        limit
    }

    pub async fn change_service(&self, tool: Tool, change: Change) -> Result<Value> {
        service_only(tool)?;
        self.services.change(tool, change)?;
        Ok(self.available().await)
    }

    pub async fn models(&self, tool: Tool) -> Result<Value> {
        service_only(tool)?;
        let service = self.services.get(tool);
        let models = match tool.missing(&service) {
            Some(what @ ("key" | "address")) => return Err(AppError::bad(format!("Add the {what} for {} first", tool.name()))),
            _ if tool == Tool::ClaudeApi => claude_api::models(&service).await?,
            _ => open_api::models(tool, &service).await?,
        };
        Ok(json!({"models": models}))
    }

    fn file(&self, project: &str) -> Option<PathBuf> {
        Some(self.engine.folders.agent.join(format!("{}.json", clean_name(project)?)))
    }

    /// Switch to the open project's chat.
    async fn follow_project(&self) -> Result<String> {
        let project = self.engine.project_name().await?;
        let mut chat = self.chat();
        if chat.project != project && chat.stop.is_none() {
            let saved = self.file(&project).and_then(|f| crate::files::read(&f)).unwrap_or_default();
            *chat = Chat { project: project.clone(), saved: cut_off(saved), stop: None };
        }
        Ok(project)
    }

    pub async fn history(&self) -> Result<Value> {
        self.follow_project().await?;
        let chat = self.chat();
        // nobody has chosen an AI for an empty chat yet, so the app keeps the person's last one
        let tool = (!chat.saved.messages.is_empty()).then_some(chat.saved.tool);
        Ok(json!({"messages": chat.saved.messages, "tool": tool, "working": chat.stop.is_some(), "used": chat.saved.used()}))
    }

    pub async fn start_again(&self) -> Result<Value> {
        let project = self.follow_project().await?;
        {
            let mut chat = self.chat();
            if chat.stop.is_some() {
                return Err(AppError::busy("Stop the current answer first"));
            }
            chat.saved = Saved { tool: chat.saved.tool, used: chat.saved.used, ..Saved::default() };
        }
        *self.memory.lock().await = Memory::default();
        self.save(&project);
        self.history().await
    }

    /// Whether an AI made the edit with this label in the open project.
    pub fn made(&self, label: &str) -> bool {
        self.chat().saved.messages.iter().any(|m| m["from"] == "edit" && m["edit"]["label"] == label)
    }

    /// A project gets another name or goes away: not while its AI is at work.
    pub fn free(&self, project: &str) -> Result<()> {
        let chat = self.chat();
        if chat.stop.is_some() && chat.project == project { Err(AppError::busy("The assistant is still working on this project. Stop it, or wait for its answer.")) } else { Ok(()) }
    }

    /// Another project can only be opened once the AI is done: it works on the open one.
    pub fn idle(&self) -> Result<()> {
        if self.chat().stop.is_some() { Err(AppError::busy("The assistant is still working. Stop it, or wait for its answer.")) } else { Ok(()) }
    }

    /// Read the chat again from its file, which has moved.
    pub async fn moved(&self, project: &str) {
        {
            let mut chat = self.chat();
            if chat.project == project {
                *chat = Chat::default();
            }
        }
        *self.memory.lock().await = Memory::default();
    }

    /// Say in the chat what the person did outside of it.
    pub async fn note(&self, text: &str) {
        if let Ok(project) = self.follow_project().await {
            self.add(&project, json!({"from": "note", "text": text}));
        }
    }

    pub fn stop(&self) {
        // it stays set until the answer has really ended, so a new message can't cross the old one
        if let Some(stop) = &self.chat().stop {
            stop.notify_one();
        }
    }

    pub async fn send(self: &Arc<Self>, tool: Option<Tool>, text: String) -> Result<Value> {
        let text = text.trim().to_string();
        if text.is_empty() {
            return Err(AppError::bad("Write a message first"));
        }
        let long = text.chars().count();
        if long > MAX_TEXT {
            return Err(AppError::bad(format!("This message is too long: it has {long} characters, and the most is {MAX_TEXT}. Send it in parts.")));
        }
        let project = self.follow_project().await?;
        let tool = tool.unwrap_or_else(|| self.chat().saved.tool);
        let with = if tool.is_service() {
            let service = self.services.get(tool);
            if let Some(what) = tool.missing(&service) {
                return Err(AppError::bad(format!("Open AI settings and add the {what} for {} first", tool.name())));
            }
            With::Service(service)
        } else {
            With::Program(tool.program().ok_or_else(|| AppError::bad(format!("{} isn't installed on this computer", tool.name())))?)
        };
        let stop = Arc::new(Notify::new());
        let (session, earlier) = {
            let mut chat = self.chat();
            if chat.stop.is_some() {
                return Err(AppError::busy("The assistant is still working. Stop it, or wait for its answer."));
            }
            chat.stop = Some(stop.clone());
            chat.saved.tool = tool;
            chat.saved.working = true;
            chat.saved.last = Used::default();
            let current = chat.saved.knew.get(&tool).is_some_and(|k| k == abilities());
            let session = chat.saved.sessions.get(&tool).filter(|_| current || tool.is_service()).cloned();
            let updated = session.is_none() && chat.saved.sessions.contains_key(&tool);
            let mut earlier = earlier(&chat.saved.messages);
            if updated {
                earlier.push_str(UPDATED);
            }
            (session, earlier)
        };
        if let Err(e) = self.engine.keep_open_version(text.clone()).await {
            eprintln!("An earlier version could not be kept: {}", e.message);
        }
        self.engine.taste.person_said(&project, &text);
        self.add(&project, json!({"from": "you", "text": text}));
        self.show_used();
        let text = match (&with, &session) {
            // a service gets the rules with every request, and the rest once its memory is looked at
            (With::Service(_), _) | (_, Some(_)) => text,
            _ => first_message(tool, &earlier, &text),
        };
        let agent = self.clone();
        tokio::spawn(async move {
            let job = Job { project: project.clone(), tool, session, text };
            let ended = tokio::select! {
                ended = agent.run(job.clone(), &with, &earlier) => ended.err().map(|e| json!({"from": "problem", "text": tool.explain(&e.message)})),
                () = tokio::time::sleep(MAX_TIME) => Some(json!({"from": "problem", "text": "This took too long, so it was stopped. Look at what is done so far, then tell the assistant how to go on."})),
                () = stop.notified() => Some(json!({"from": "note", "text": "Stopped"})),
            };
            // an AI that was cut off didn't wait for the line of its last edit
            agent.tools.write(None).await;
            if let Some(line) = ended {
                agent.add(&job.project, line);
            }
            let _ = agent.engine.measure_video().await;
            {
                let mut chat = agent.chat();
                chat.stop = None;
                chat.saved.working = false;
            }
            agent.save(&project);
            agent.answered.fetch_add(1, Ordering::Relaxed);
            agent.engine.announce(json!({"type": "chat", "working": false}));
        });
        Ok(json!({"working": true}))
    }

    async fn run(&self, mut job: Job, with: &With, earlier: &str) -> Result<()> {
        let program = match with {
            With::Service(service) => {
                let mut memory = self.memory.lock().await;
                // Claude's API passes over what another model thought; the others may refuse it
                let model = if job.tool == Tool::ClaudeApi { String::new() } else { service.model.clone() };
                let of = Some((job.project.clone(), job.tool, model));
                if memory.of != of {
                    *memory = Memory { of, ..Memory::default() };
                }
                if memory.claude.is_empty() && memory.other.is_empty() {
                    job.text = joining(earlier, &job.text);
                }
                let mut turn = Turn::new(self, &job);
                let ended = match job.tool {
                    Tool::ClaudeApi => claude_api::talk(&mut turn, service, &mut memory.claude).await,
                    _ => open_api::talk(&mut turn, service, &mut memory.other).await,
                };
                // a refused chat would be refused again, so the next message starts a fresh one
                if ended.as_ref().is_err_and(|e| e.code == "bad_request") {
                    *memory = Memory::default();
                }
                return ended;
            }
            With::Program(program) => program,
        };
        let mut turn = Turn::new(self, &job);
        match job.tool {
            Tool::Claude => self.read_lines(&mut turn, self.claude(&job, program)?, steps::claude).await,
            Tool::Codex => self.read_lines(&mut turn, self.codex(&job, program), steps::codex).await,
            _ => acp::talk(&mut turn, program, &self.address(), &self.engine.folders.agent).await,
        }
    }

    fn claude(&self, job: &Job, program: &Path) -> Result<Program> {
        let config = self.engine.folders.agent.join("tools.config");
        std::fs::write(&config, json!({"mcpServers": {"vframes": {"type": "http", "url": self.address(), "timeout": TOOL_SECONDS * 1000}}}).to_string())?;
        let allowed = mcp::TOOLS.iter().map(|t| format!("mcp__vframes__{t}")).collect::<Vec<_>>().join(",");
        let mut program = Program::new(program, &self.engine.folders.agent);
        // without this a tool that says nothing for a while is given up
        program.env("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT", (TOOL_SECONDS * 1000).to_string());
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

    fn codex(&self, job: &Job, program: &Path) -> Program {
        let mut program = Program::new(program, &self.engine.folders.agent);
        program.args(["exec", "--json", "--skip-git-repo-check", "--ignore-user-config", "--ignore-rules", "--sandbox", "read-only"]);
        let address = format!("mcp_servers.vframes.url={}", self.address());
        let patience = format!("mcp_servers.vframes.tool_timeout_sec={TOOL_SECONDS}");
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
            &patience,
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

    fn show_used(&self) {
        let (used, working) = {
            let chat = self.chat();
            (chat.saved.used(), chat.stop.is_some())
        };
        self.engine.announce(json!({"type": "chat", "working": working, "used": used}));
    }

    fn save(&self, project: &str) {
        let Some(file) = self.file(project) else { return };
        // the chat stays locked, so two of these can't write the same file at once
        let chat = self.chat();
        if let Err(e) = crate::files::save(&file, &chat.saved) {
            eprintln!("The chat could not be saved: {}", e.message);
        }
    }
}

/// Every edit an AI makes, and every lesson it learned about the person, becomes a line in the chat, also when the AI is connected from outside.
async fn keep_lines(mut lines: UnboundedReceiver<Line>, agent: Weak<Agent>) {
    while let Some((line, kept)) = lines.recv().await {
        let Some(agent) = agent.upgrade() else { return };
        if let Some(line) = line
            && let Ok(project) = agent.follow_project().await
        {
            agent.add(&project, line);
        }
        let _ = kept.send(());
    }
}

/// The answer to one message, shown as it arrives.
struct Turn<'a> {
    agent: &'a Agent,
    job: &'a Job,
    tools: usize,
    used: Used,
    /// How much of the part it is writing now is in `used` already.
    wrote: u64,
    /// The person's own limit for one message, for a service that costs money.
    limit: u64,
}

impl<'a> Turn<'a> {
    fn new(agent: &'a Agent, job: &'a Job) -> Self {
        let limit = if job.tool.is_service() { agent.services.get(job.tool).limit } else { 0 };
        Self { agent, job, tools: 0, used: Used::default(), wrote: 0, limit }
    }

    /// From now on this message used so much.
    fn count(&mut self, now: Used) {
        {
            let saved = &mut self.agent.chat().saved;
            saved.used = saved.used.without(self.used) + now;
            saved.last = now;
        }
        self.used = now;
        self.agent.save(&self.job.project);
        self.agent.show_used();
    }

    /// Codex counts from the start of its chat, so what it said last time comes off.
    fn count_codex(&mut self, total: Used) {
        let now = {
            let saved = &mut self.agent.chat().saved;
            let session = saved.sessions.get(&self.job.tool).cloned().unwrap_or_default();
            let (of, before) = std::mem::replace(&mut saved.codex_total, (session.clone(), total));
            if of == session && total.input >= before.input && total.output >= before.output { total.without(before) } else { total }
        };
        self.count(now);
    }

    /// Show one step. `true` means the tool has finished its answer.
    fn take(&mut self, step: Step) -> Result<bool> {
        let (agent, project) = (self.agent, self.job.project.as_str());
        match step {
            Step::Session(id) => {
                {
                    let saved = &mut agent.chat().saved;
                    // an answer that goes on in an old memory says its id again
                    if saved.sessions.insert(self.job.tool, id.clone()).as_ref() != Some(&id) {
                        saved.knew.insert(self.job.tool, abilities().into());
                    }
                }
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
            Step::Used(more) => {
                self.wrote = 0;
                self.count(self.used + more);
                let used = self.used.input + self.used.output;
                if self.limit > 0 && used >= self.limit {
                    return Err(AppError::internal(format!("It used {used} tokens for one message. Your limit is {}, so it was stopped. What is done so far stays. Send another message to go on, or change the limit in AI settings.", self.limit)));
                }
            }
            Step::Wrote(all) => {
                let more = all.saturating_sub(self.wrote);
                self.wrote = all;
                self.count(self.used + Used { output: more, ..Used::default() });
            }
            Step::UsedInAll(now) => self.count(now),
            Step::UsedSinceStart(total) => self.count_codex(total),
            Step::Failed(why) => return Err(AppError::internal(why)),
            Step::Done => return Ok(true),
        }
        Ok(false)
    }
}

/// When v-frames stopped in the middle of an answer, the chat says so instead of looking finished.
fn cut_off(mut saved: Saved) -> Saved {
    if std::mem::take(&mut saved.working) {
        saved.messages.push(json!({"from": "note", "text": "v-frames stopped before this answer was finished. Look at what is done so far, then send a message to go on."}));
    }
    saved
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

fn service_only(tool: Tool) -> Result<()> {
    if tool.is_service() { Ok(()) } else { Err(AppError::bad(format!("{} has no settings here: sign in to it in a terminal", tool.name()))) }
}

/// Told to an AI that starts again after an update.
const UPDATED: &str = "\n\nv-frames was updated since then. Your tools, voices and skills may do more now than was said above, also where it says that something isn't possible: look at your tools before you say so again.";

/// A fingerprint of the rules and tools an AI gets.
fn abilities() -> &'static str {
    static NOW: LazyLock<String> = LazyLock::new(|| {
        use sha2::{Digest, Sha256};
        let all = format!("{}{}", rules(), json!(mcp::list()));
        Sha256::digest(all.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect()
    });
    &NOW
}

/// The working rules with the skills `god` and `basics`. The same text for every message.
fn rules() -> &'static str {
    static RULES: LazyLock<String> = LazyLock::new(|| format!("{}\n\n{}", mcp::GUIDE, skills::operator()));
    &RULES
}

/// What was said before, then the message.
fn joining(earlier: &str, text: &str) -> String {
    if earlier.is_empty() { text.into() } else { format!("Earlier in this chat:\n{earlier}\n\nThe person says:\n{text}") }
}

/// The working rules, then what was said before, then the message.
fn first_message(tool: Tool, earlier: &str, text: &str) -> String {
    let own_tools = if tool == Tool::Antigravity { " Your tools are the ones of the `vframes` server." } else { "" };
    let before = if earlier.is_empty() { String::new() } else { format!("\n\nEarlier in this chat:\n{earlier}") };
    format!("{}{own_tools}{before}\n\nThe person says:\n{text}", rules())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::NewProject;

    #[test]
    fn a_tool_that_joins_later_reads_what_was_said() {
        let messages = [json!({"from": "you", "text": "Make it shorter"}), json!({"from": "tool", "tool": "edit"}), json!({"from": "assistant", "by": "claude", "text": "Done"})];
        let text = first_message(Tool::Codex, &earlier(&messages), "Add music");
        assert!(text.starts_with(mcp::GUIDE));
        assert!(text.contains("Person: Make it shorter\nAssistant: Done"));
        assert!(text.ends_with("The person says:\nAdd music"));
    }

    #[tokio::test]
    async fn what_an_ai_did_is_in_the_chat_before_it_says_more() {
        let data = std::env::temp_dir().join(format!("vframes-lines-{}", std::process::id()));
        let engine = Engine::open(&data).unwrap();
        engine.new_project(NewProject { name: "Reel".into(), width: 1080, height: 1920, fps: 30.0 }).await.unwrap();
        let (tools, lines) = Tools::new(engine.clone());
        let agent = Agent::new(engine.clone(), tools.clone(), lines, 0);
        let chat = || agent.chat().saved.messages.iter().map(|m| m["from"].as_str().unwrap().to_string()).collect::<Vec<_>>();

        // from outside, without a message in the chat: the line is there when the tool answers
        let version = engine.with(|s| Ok(crate::engine::version(s))).await.unwrap();
        let title = json!({"id": "graphics.newText", "params": {"text": "Hello", "seconds": 2, "newClip": true}});
        tools.call("edit", json!({"version": version, "label": "Add a title", "edits": [title]})).await.unwrap();
        assert_eq!(chat(), ["edit"]);

        // an AI that answers at once
        let job = Job { project: "Reel".into(), tool: Tool::Codex, session: None, text: String::new() };
        let lesson = json!({"kind": "like", "topic": "motion", "text": "Slow zooms", "said": []});
        tools.call("learn_taste", json!({"lessons": [lesson]})).await.unwrap();
        Turn::new(&agent, &job).take(Step::Says("Done".into())).unwrap();
        assert_eq!(chat(), ["edit", "learned", "assistant"]);

        // an AI that is stopped before its tool answers
        tokio::select! {
            biased;
            () = tools.write(Some(json!({"from": "edit"}))) => panic!("it didn't wait"),
            () = std::future::ready(()) => {}
        }
        assert_eq!(chat().len(), 3);
        tools.write(None).await;
        assert_eq!(chat()[3..], ["edit"]);
        engine.close();
        std::fs::remove_dir_all(&data).unwrap();
    }

    #[test]
    fn a_cut_off_answer_is_named() {
        let stopped = cut_off(Saved { working: true, ..Saved::default() });
        assert!(!stopped.working && stopped.messages[0]["from"] == "note");
        assert!(cut_off(Saved::default()).messages.is_empty());
    }

    #[test]
    fn a_signed_out_tool_says_how_to_sign_in() {
        assert!(Tool::Codex.explain("401 Unauthorized").contains("codex login"));
        assert!(Tool::Claude.explain("Not logged in · Please run /login").contains("claude auth login"));
        assert_eq!(Tool::Claude.explain("Usage limit reached"), "Usage limit reached");
    }
}
