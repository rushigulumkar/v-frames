//! The Agent Client Protocol (version 1), which Antigravity speaks with `agy acp`.
//! v-frames is the client: it offers no files and no terminal, only its own editing tools.
//!
//! Refusing Antigravity's own tools is not enough, because it reads and writes files in its folder
//! without asking. So it runs as an agent that has no tools of its own. If it can't find that agent
//! it quietly runs with all of them, so every use of a tool is checked as well.

use std::path::Path;

use serde_json::{Value, json};

use super::Turn;
use super::process::{Program, Running};
use super::steps::{self, Step};
use crate::error::{AppError, Result};
use crate::mcp;

/// The name of the agent and of the server with v-frames' tools.
const OURS: &str = "vframes";

/// What a tool answers when nobody is signed in.
const SIGNED_OUT: i64 = -32000;

pub async fn talk(turn: &mut Turn<'_>, program: &Path, tools: &str, folder: &Path) -> Result<()> {
    write_agent(folder)?;
    let mut program = Program::new(program, folder);
    program.args(["acp", "--agent", OURS]);
    let mut talk = Talk { running: program.start()?, last: 0, answer: String::new() };
    let hello = talk
        .ask(turn, "initialize", json!({
            "protocolVersion": 1,
            "clientCapabilities": {"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false},
            "clientInfo": {"name": "v-frames", "title": "v-frames", "version": env!("CARGO_PKG_VERSION")},
        }), false)
        .await?;
    let place = json!({"cwd": folder, "mcpServers": [{"type": "http", "name": OURS, "url": tools, "headers": []}]});
    let session = talk.session(turn, &hello["agentCapabilities"], place).await?;
    let message = json!({"sessionId": session, "prompt": [{"type": "text", "text": turn.job.text}]});
    let ended = talk.ask(turn, "session/prompt", message, true).await?;
    talk.say(turn)?;
    match ended["stopReason"].as_str().unwrap_or_default() {
        "refusal" => Err(AppError::internal("Antigravity refused this request")),
        "max_tokens" | "max_turn_requests" => Err(AppError::internal("Antigravity reached its limit before it finished. Tell it to go on.")),
        _ => Ok(()),
    }
}

struct Talk {
    running: Running,
    last: u64,
    /// The answer so far. It arrives a few letters at a time.
    answer: String,
}

impl Talk {
    /// Go on with the earlier chat if the tool still has it, or start a new one.
    async fn session(&mut self, turn: &mut Turn<'_>, can: &Value, place: Value) -> Result<String> {
        if let Some(id) = turn.job.session.clone() {
            let how = if can["sessionCapabilities"]["resume"].is_object() {
                Some("session/resume")
            } else if can["loadSession"] == true {
                Some("session/load")
            } else {
                None
            };
            if let Some(how) = how {
                let mut wanted = place.clone();
                wanted["sessionId"] = json!(id);
                // loading plays the old chat again, which is on the screen already
                if self.ask(turn, how, wanted, false).await.is_ok() {
                    return Ok(id);
                }
            }
        }
        let made = self.ask(turn, "session/new", place, false).await?;
        let id = made["sessionId"].as_str().ok_or_else(|| AppError::internal("Antigravity didn't start a chat"))?.to_string();
        turn.take(Step::Session(id.clone()))?;
        Ok(id)
    }

    /// Send a request and handle everything that arrives before its answer.
    async fn ask(&mut self, turn: &mut Turn<'_>, method: &str, params: Value, show: bool) -> Result<Value> {
        self.last += 1;
        let id = self.last;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})).await?;
        loop {
            let Some(message) = self.running.next().await? else {
                return Err(AppError::internal(self.running.why_it_ended("Antigravity").await));
            };
            match message["method"].as_str() {
                Some("session/update") if show => {
                    let update = &message["params"]["update"];
                    if update["sessionUpdate"] == "tool_call" && !is_ours(update) {
                        // leaving here ends the program
                        let what = update["name"].as_str().or(update["title"].as_str()).unwrap_or("unknown");
                        return Err(AppError::internal(format!("Antigravity started to use a tool that isn't one of v-frames' own ({what}), so v-frames stopped it")));
                    }
                    for step in steps::acp(update) {
                        match step {
                            Step::Typing(text) => {
                                self.answer.push_str(&text);
                                turn.take(Step::Typing(text))?;
                            }
                            step => {
                                self.say(turn)?;
                                turn.take(step)?;
                            }
                        }
                    }
                }
                Some(method) if !message["id"].is_null() => {
                    let answer = if method == "session/request_permission" {
                        json!({"jsonrpc": "2.0", "id": message["id"], "result": {"outcome": decide(&message["params"])}})
                    } else {
                        json!({"jsonrpc": "2.0", "id": message["id"], "error": {"code": -32601, "message": "v-frames doesn't offer this"}})
                    };
                    self.send(answer).await?;
                }
                Some(_) => {}
                None if message["id"] == id => {
                    if let Some(why) = message["error"]["message"].as_str() {
                        let signed_out = message["error"]["code"] == SIGNED_OUT;
                        return Err(AppError::internal(if signed_out { "Authentication required" } else { why }));
                    }
                    return Ok(message["result"].clone());
                }
                None => {}
            }
        }
    }

    fn say(&mut self, turn: &mut Turn<'_>) -> Result<()> {
        turn.take(Step::Says(std::mem::take(&mut self.answer))).map(drop)
    }

    async fn send(&mut self, message: Value) -> Result<()> {
        self.running.write(&format!("{message}\n")).await
    }
}

/// The agent Antigravity runs as: no tools of its own, only the server's. It can't open the file
/// where Antigravity keeps what each tool takes, so that is written here.
fn write_agent(folder: &Path) -> Result<()> {
    let tools: String = mcp::list().iter().map(|t| format!("\n## {}\n\n{}\n\nTakes: {}\n", t["name"].as_str().unwrap_or_default(), t["description"].as_str().unwrap_or_default(), t["inputSchema"])).collect();
    let folder = folder.join(".agents").join("agents");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(
        folder.join(format!("{OURS}.md")),
        format!("---\nname: {OURS}\ndescription: Edits the video that is open in v-frames.\ntools: []\nexcludeDefaultComponents: true\nmainAgent: true\nsubagent: false\n---\n\nYou edit the video that is open in v-frames. These are your tools, on the server `{OURS}`.\n{tools}"),
    )?;
    Ok(())
}

/// Antigravity asks before it uses a tool. v-frames says yes to its own tools and no to every
/// other one, such as running commands or changing files.
fn decide(request: &Value) -> Value {
    let option = |kinds: [&str; 2]| {
        let options = request["options"].as_array()?;
        kinds.iter().find_map(|kind| options.iter().find(|o| o["kind"] == *kind)).map(|o| o["optionId"].clone())
    };
    let wanted = if is_ours(&request["toolCall"]) { option(["allow_once", "allow_always"]) } else { option(["reject_once", "reject_always"]) };
    wanted.map_or_else(|| json!({"outcome": "cancelled"}), |id| json!({"outcome": "selected", "optionId": id}))
}

/// Whether a use of a tool stays inside v-frames. The server itself has only the editing tools.
fn is_ours(call: &Value) -> bool {
    match call["name"].as_str().unwrap_or_default() {
        "call_mcp_tool" | "read_resource" => call["rawInput"]["ServerName"] == OURS,
        // what every agent has: a list of what servers offer, and of its own waiting calls
        "list_resources" | "manage_task" => true,
        _ => steps::acp_tool(call).is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(name: &str, input: Value) -> Value {
        decide(&json!({"toolCall": {"name": name, "title": "MCP Tool edit", "kind": "execute", "rawInput": input}, "options": [
            {"optionId": "always", "kind": "allow_always"}, {"optionId": "yes", "kind": "allow_once"}, {"optionId": "no", "kind": "reject_once"},
        ]}))
    }

    #[test]
    fn only_our_own_tools_are_allowed() {
        assert_eq!(asked("call_mcp_tool", json!({"ServerName": "vframes", "ToolName": "edit", "Arguments": {}}))["optionId"], "yes");
        assert_eq!(asked("mcp_vframes_edit", json!({}))["optionId"], "yes");
        let other = json!({"ServerName": "other", "ToolName": "edit", "Arguments": {}});
        for (name, input) in [("call_mcp_tool", other.clone()), ("read_resource", other), ("mcp_other_edit", json!({})), ("mcp_vframes_export", json!({})), ("run_command", json!({"CommandLine": "vframes edit"})), ("read_file", json!({})), ("", json!({}))] {
            assert_eq!(asked(name, input)["optionId"], "no", "{name}");
        }
    }

    #[test]
    fn without_a_way_to_say_no_the_request_is_cancelled() {
        assert_eq!(decide(&json!({"toolCall": {"name": "run_command"}, "options": []})), json!({"outcome": "cancelled"}));
    }

    #[test]
    fn the_agent_has_no_tools_of_its_own() {
        let folder = std::env::temp_dir().join(format!("vframes-agent-{}", std::process::id()));
        write_agent(&folder).unwrap();
        let text = std::fs::read_to_string(folder.join(".agents/agents/vframes.md")).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(text.starts_with("---\nname: vframes\n"));
        assert!(text.contains("\ntools: []\nexcludeDefaultComponents: true\n"));
        for tool in mcp::TOOLS {
            assert!(text.contains(&format!("\n## {tool}\n")), "{tool}");
        }
    }
}
