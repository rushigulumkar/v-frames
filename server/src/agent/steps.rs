//! Turns what each AI tool prints into the same few steps for the chat.

use std::ops::{Add, AddAssign};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many tokens an AI read and wrote. `cached` is the part of `input` it had read before,
/// which most services charge much less for.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct Used {
    pub input: u64,
    pub cached: u64,
    pub output: u64,
}

impl Add for Used {
    type Output = Self;
    fn add(self, more: Self) -> Self {
        Self { input: self.input + more.input, cached: self.cached + more.cached, output: self.output + more.output }
    }
}

impl AddAssign for Used {
    fn add_assign(&mut self, more: Self) {
        *self = *self + more;
    }
}

impl Used {
    /// What is left after `part` was counted already.
    pub fn without(self, part: Self) -> Self {
        Self { input: self.input.saturating_sub(part.input), cached: self.cached.saturating_sub(part.cached), output: self.output.saturating_sub(part.output) }
    }

    fn from_claude(usage: &Value) -> Self {
        let [new, stored, cached, output] = ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens"].map(|k| usage[k].as_u64().unwrap_or_default());
        Self { input: new + stored + cached, cached, output }
    }

    /// One answer of Claude's API. Shortening a long chat and a declined attempt are parts of
    /// their own, which the total leaves out.
    pub fn from_claude_api(usage: &Value) -> Self {
        match usage["iterations"].as_array().filter(|parts| !parts.is_empty()) {
            Some(parts) => parts.iter().map(Self::from_claude).fold(Self::default(), Add::add),
            None => Self::from_claude(usage),
        }
    }

    /// Codex, and both of OpenAI's formats.
    pub fn from_openai(usage: &Value) -> Self {
        let first = |paths: &[&str]| paths.iter().find_map(|p| usage.pointer(p)?.as_u64()).unwrap_or_default();
        Self {
            input: first(&["/input_tokens", "/prompt_tokens"]),
            cached: first(&["/cached_input_tokens", "/input_tokens_details/cached_tokens", "/prompt_tokens_details/cached_tokens"]),
            output: first(&["/output_tokens", "/completion_tokens"]),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Step {
    /// The tool's own id for this chat, to go on with it later.
    Session(String),
    /// A few more letters of an answer.
    Typing(String),
    /// A whole part of an answer.
    Says(String),
    Uses { tool: String, label: Option<String> },
    /// Tokens on top of what this message used so far.
    Used(Used),
    /// How much of the part it is writing now has been written.
    Wrote(u64),
    /// Everything this message used. It replaces what was counted along the way.
    UsedInAll(Used),
    /// Everything the tool's whole chat used, also before this message.
    UsedSinceStart(Used),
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
        "stream_event" => {
            let event = &event["event"];
            match event["type"].as_str().unwrap_or_default() {
                "message_start" => vec![Step::Used(Used { output: 0, ..Used::from_claude(&event["message"]["usage"]) })],
                "message_delta" => event["usage"]["output_tokens"].as_u64().map(Step::Wrote).into_iter().collect(),
                _ => string(&event["delta"]["text"]).map(Step::Typing).into_iter().collect(),
            }
        }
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
        "result" => {
            let used = Used::from_claude(&event["usage"]);
            let end = if event["is_error"] == true { Step::Failed(string(&event["result"]).unwrap_or_else(|| "Claude Code reported a problem".into())) } else { Step::Done };
            (used != Used::default()).then_some(Step::UsedInAll(used)).into_iter().chain([end]).collect()
        }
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
        "turn.completed" => vec![Step::UsedSinceStart(Used::from_openai(&event["usage"])), Step::Done],
        "turn.failed" => vec![Step::Failed(string(&event["error"]["message"]).unwrap_or_else(|| "Codex reported a problem".into()))],
        _ => vec![],
    }
}

/// One `session/update` from Antigravity.
pub fn acp(update: &Value) -> Vec<Step> {
    match update["sessionUpdate"].as_str().unwrap_or_default() {
        "agent_message_chunk" => string(&update["content"]["text"]).map(Step::Typing).into_iter().collect(),
        "tool_call" => acp_tool(update).map(|(tool, input)| Step::Uses { tool: tool.into(), label: label(tool, input) }).into_iter().collect(),
        // it counts from the start of this message
        "usage_update" => {
            let usage = &update["_meta"]["antigravity"]["turnUsage"];
            let [new, stored, cached, output] = ["inputTokens", "cachedWriteTokens", "cachedReadTokens", "outputTokens"].map(|k| usage[k].as_u64().unwrap_or_default());
            usage.is_object().then_some(Step::UsedInAll(Used { input: new + stored + cached, cached, output })).into_iter().collect()
        }
        _ => vec![],
    }
}

/// Which of v-frames' tools a `tool_call` uses, and with what. Antigravity calls them through
/// one tool for every server, or directly.
pub fn acp_tool(call: &Value) -> Option<(&str, &Value)> {
    let input = &call["rawInput"];
    let (tool, input) = match call["name"].as_str()? {
        "call_mcp_tool" if input["ServerName"] == "vframes" => (input["ToolName"].as_str()?, &input["Arguments"]),
        name => (name.strip_prefix("mcp_vframes_")?, input),
    };
    crate::mcp::TOOLS.contains(&tool).then_some((tool, input))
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
    fn tokens_are_counted_the_same_way_for_every_ai() {
        let used = |input, cached, output| Used { input, cached, output };
        let usage = json!({"input_tokens": 10, "cache_creation_input_tokens": 30, "cache_read_input_tokens": 200, "output_tokens": 7});
        let start = json!({"type": "stream_event", "event": {"type": "message_start", "message": {"usage": usage}}});
        assert_eq!(claude(&start), [Step::Used(used(240, 200, 0))]);
        assert_eq!(claude(&json!({"type": "stream_event", "event": {"type": "message_delta", "usage": {"output_tokens": 7}}})), [Step::Wrote(7)]);
        assert_eq!(claude(&json!({"type": "result", "usage": usage})), [Step::UsedInAll(used(240, 200, 7)), Step::Done]);
        // Claude's API: shortening the chat is billed too, but it isn't in the total
        let mut parts = usage.clone();
        parts["iterations"] = json!([{"type": "compaction", "input_tokens": 1000, "output_tokens": 50}, usage]);
        assert_eq!(Used::from_claude_api(&parts), used(1240, 200, 57));
        assert_eq!(Used::from_claude_api(&usage), used(240, 200, 7));
        for usage in [
            json!({"input_tokens": 240, "cached_input_tokens": 200, "output_tokens": 7}),
            json!({"input_tokens": 240, "input_tokens_details": {"cached_tokens": 200}, "output_tokens": 7}),
            json!({"prompt_tokens": 240, "prompt_tokens_details": {"cached_tokens": 200}, "completion_tokens": 7}),
        ] {
            assert_eq!(Used::from_openai(&usage), used(240, 200, 7));
        }
        assert_eq!(Used::from_openai(&Value::Null), Used::default());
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
        let call = |name: &str, input: Value| acp(&json!({"sessionUpdate": "tool_call", "name": name, "title": "MCP Tool edit", "kind": "execute", "rawInput": input}));
        let edit = || [Step::Uses { tool: "edit".into(), label: Some("Trim".into()) }];
        assert_eq!(call("call_mcp_tool", json!({"ServerName": "vframes", "ToolName": "edit", "Arguments": {"label": "Trim"}})), edit());
        assert_eq!(call("mcp_vframes_edit", json!({"label": "Trim", "toolSummary": "Trim it"})), edit());
        assert_eq!(call("manage_task", json!({"Action": "list"})), []);
        assert_eq!(acp(&json!({"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": "Hi"}})), [Step::Typing("Hi".into())]);
    }

    #[test]
    fn antigravity_counts_reused_tokens_apart() {
        let usage = json!({"inputTokens": 2280, "outputTokens": 20, "cachedReadTokens": 9268, "cachedWriteTokens": 0, "thoughtTokens": 18, "totalTokens": 11568});
        let update = json!({"sessionUpdate": "usage_update", "used": 11568, "size": 1048576, "_meta": {"antigravity": {"turnUsage": usage}}});
        assert_eq!(acp(&update), [Step::UsedInAll(Used { input: 11548, cached: 9268, output: 20 })]);
        assert_eq!(acp(&json!({"sessionUpdate": "usage_update", "used": 0, "size": 1048576})), []);
    }
}
