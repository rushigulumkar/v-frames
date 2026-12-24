//! The Agent Client Protocol (version 1), which Antigravity speaks with `agy acp`.
//! v-frames is the client: it offers no files and no terminal, only its own editing tools.

use std::path::Path;

use serde_json::{Value, json};

use super::Turn;
use super::process::{Program, Running};
use super::steps::{self, Step, names};
use crate::error::{AppError, Result};
use crate::mcp;

/// What a tool answers when nobody is signed in.
const SIGNED_OUT: i64 = -32000;

pub async fn talk(turn: &mut Turn<'_>, program: &Path, tools: &str, folder: &Path) -> Result<()> {
    let mut program = Program::new(program, folder);
    program.args(["acp"]);
    let mut talk = Talk { running: program.start()?, last: 0, answer: String::new() };
    let hello = talk
        .ask(turn, "initialize", json!({
            "protocolVersion": 1,
            "clientCapabilities": {"fs": {"readTextFile": false, "writeTextFile": false}, "terminal": false},
            "clientInfo": {"name": "v-frames", "title": "v-frames", "version": env!("CARGO_PKG_VERSION")},
        }), false)
        .await?;
    let place = json!({"cwd": folder, "mcpServers": [{"type": "http", "name": "vframes", "url": tools, "headers": []}]});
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
                    for step in steps::acp(&message["params"]["update"]) {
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

fn is_ours(call: &Value) -> bool {
    let title = call["title"].as_str().unwrap_or_default();
    let changes_the_computer = ["execute", "edit", "delete", "move", "read", "fetch", "search"].iter().any(|kind| call["kind"] == *kind);
    !changes_the_computer && title.contains("vframes") && mcp::TOOLS.iter().any(|tool| names(title, tool))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(title: &str, kind: &str) -> Value {
        decide(&json!({"toolCall": {"title": title, "kind": kind}, "options": [
            {"optionId": "always", "kind": "allow_always"}, {"optionId": "yes", "kind": "allow_once"}, {"optionId": "no", "kind": "reject_once"},
        ]}))
    }

    #[test]
    fn only_our_own_tools_are_allowed() {
        assert_eq!(asked("vframes/edit", "other")["optionId"], "yes");
        for (title, kind) in [("rm -rf vframes/edit", "execute"), ("Write vframes.txt", "edit"), ("other/edit", "other"), ("vframes/export", "other")] {
            assert_eq!(asked(title, kind)["optionId"], "no", "{title}");
        }
    }

    #[test]
    fn without_a_way_to_say_no_the_request_is_cancelled() {
        assert_eq!(decide(&json!({"toolCall": {"title": "Run a command"}, "options": []})), json!({"outcome": "cancelled"}));
    }
}
