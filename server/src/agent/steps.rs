//! Turns what each AI tool prints into the same few steps for the chat.

use serde_json::Value;

#[derive(Debug, PartialEq)]
pub enum Step {
    /// The tool's own id for this chat, to go on with it later.
    Session(String),
    /// A few more letters of an answer.
    Typing(String),
    /// A whole part of an answer.
    Says(String),
    Uses { tool: String, label: Option<String> },
    Failed(String),
    Done,
}

/// What the person reads about one use of a tool.
pub fn label(tool: &str, input: &Value) -> Option<String> {
    match tool {
        "read_skill" => {
            let names = input["names"].as_array().into_iter().flatten().chain([&input["name"]]).filter_map(Value::as_str);
            let titles: Vec<&str> = names.filter_map(crate::skills::title).collect();
            (!titles.is_empty()).then(|| titles.join(", "))
        }
        _ => string(&input["label"]),
    }
}

fn string(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}

/// Claude Code's `stream-json` output.
pub fn claude(event: &Value) -> Vec<Step> {
    match event["type"].as_str().unwrap_or_default() {
        "system" if event["subtype"] == "init" => string(&event["session_id"]).map(Step::Session).into_iter().collect(),
        "stream_event" => string(&event["event"]["delta"]["text"]).map(Step::Typing).into_iter().collect(),
        "assistant" => event["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|part| match part["type"].as_str()? {
                "text" => string(&part["text"]).map(Step::Says),
                "tool_use" => {
                    let tool = part["name"].as_str()?.trim_start_matches("mcp__vframes__");
                    Some(Step::Uses { tool: tool.into(), label: label(tool, &part["input"]) })
                }
                _ => None,
            })
            .collect(),
        "result" if event["is_error"] == true => vec![Step::Failed(string(&event["result"]).unwrap_or_else(|| "Claude Code reported a problem".into()))],
        "result" => vec![Step::Done],
        _ => vec![],
    }
}

/// The output of `codex exec --json`.
pub fn codex(event: &Value) -> Vec<Step> {
    let item = &event["item"];
    match event["type"].as_str().unwrap_or_default() {
        "thread.started" => string(&event["thread_id"]).map(Step::Session).into_iter().collect(),
        "item.started" if item["type"] == "mcp_tool_call" => {
            let tool = string(&item["tool"]).unwrap_or_default();
            vec![Step::Uses { label: label(&tool, &item["arguments"]), tool }]
        }
        "item.completed" if item["type"] == "agent_message" => string(&item["text"]).map(Step::Says).into_iter().collect(),
        "turn.completed" => vec![Step::Done],
        "turn.failed" => vec![Step::Failed(string(&event["error"]["message"]).unwrap_or_else(|| "Codex reported a problem".into()))],
        _ => vec![],
    }
}

/// One `session/update` from an Agent Client Protocol tool such as Antigravity.
pub fn acp(update: &Value) -> Vec<Step> {
    match update["sessionUpdate"].as_str().unwrap_or_default() {
        "agent_message_chunk" => string(&update["content"]["text"]).map(Step::Typing).into_iter().collect(),
        "tool_call" => {
            let title = update["title"].as_str().unwrap_or_default();
            let tool = crate::mcp::TOOLS.iter().find(|t| names(title, t)).map_or(title, |t| *t);
            vec![Step::Uses { tool: tool.into(), label: string(&update["rawInput"]["label"]) }]
        }
        _ => vec![],
    }
}

/// Whether `text` has `word` as a whole name: `vframes/edit` names `edit`, `editor` doesn't.
pub fn names(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|part| part == word || part.ends_with(&format!("__{word}")) || part == format!("vframes_{word}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn claude_steps() {
        let used = claude(&json!({"type": "assistant", "message": {"content": [
            {"type": "text", "text": "Cutting"},
            {"type": "tool_use", "name": "mcp__vframes__edit", "input": {"label": "Trim the start"}},
        ]}}));
        assert_eq!(used, [Step::Says("Cutting".into()), Step::Uses { tool: "edit".into(), label: Some("Trim the start".into()) }]);
        assert_eq!(claude(&json!({"type": "result", "is_error": false})), [Step::Done]);
        assert_eq!(claude(&json!({"type": "result", "is_error": true, "result": "Not logged in"})), [Step::Failed("Not logged in".into())]);
    }

    #[test]
    fn codex_steps() {
        assert_eq!(codex(&json!({"type": "thread.started", "thread_id": "t1"})), [Step::Session("t1".into())]);
        assert_eq!(label("read_skill", &json!({"names": ["F36", "f43-safe-areas", "nothing"]})).as_deref(), Some("Captions and subtitles, Safe areas"));
        let call = json!({"type": "mcp_tool_call", "server": "vframes", "tool": "recipe", "arguments": {}, "status": "in_progress"});
        assert_eq!(codex(&json!({"type": "item.started", "item": call})), [Step::Uses { tool: "recipe".into(), label: None }]);
        assert_eq!(codex(&json!({"type": "item.completed", "item": {"type": "agent_message", "text": "Done"}})), [Step::Says("Done".into())]);
        assert_eq!(codex(&json!({"type": "turn.failed", "error": {"message": "limit"}})), [Step::Failed("limit".into())]);
    }

    #[test]
    fn antigravity_steps_name_our_tools() {
        let call = |title: &str| acp(&json!({"sessionUpdate": "tool_call", "title": title}));
        for title in ["vframes/get_project", "mcp__vframes__get_project", "vframes_get_project", "get_project (vframes MCP server)"] {
            assert_eq!(call(title), [Step::Uses { tool: "get_project".into(), label: None }], "{title}");
        }
        assert_eq!(call("Run editor"), [Step::Uses { tool: "Run editor".into(), label: None }]);
    }
}
