//! Services that speak one of OpenAI's two formats. OpenAI's own models only take tools through
//! Responses; Gemini, OpenRouter, Ollama and most others offer Chat Completions.

use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::services::{Part, Service, parts};
use super::steps::{Step, Used, label};
use super::{Tool, Turn, rules};
use crate::error::{AppError, Result};
use crate::mcp;

/// How often a busy service is asked again.
const TRIES: u32 = 3;

static WEB: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        // a redirect could carry the key to another place
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(300))
        .build()
        .expect("the web client starts with these settings")
});

struct Line<'a> {
    tool: Tool,
    service: &'a Service,
}

impl Line<'_> {
    async fn send(&self, path: &str, body: Option<&Value>) -> Result<reqwest::Response> {
        let (name, address) = (self.tool.name(), format!("{}/{path}", self.service.address));
        let mut tries = 0;
        loop {
            tries += 1;
            let mut request = match body {
                Some(body) => WEB.post(&address).header("content-type", "application/json").body(body.to_string()),
                None => WEB.get(&address).timeout(Duration::from_secs(30)),
            };
            if !self.service.key.is_empty() {
                request = request.bearer_auth(&self.service.key);
            }
            let answer = match request.send().await {
                Ok(answer) => answer,
                Err(_) if tries < TRIES && self.tool != Tool::Ollama => {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    continue;
                }
                Err(_) if self.tool == Tool::Ollama => return Err(AppError::internal("Ollama isn't running on this computer. Start it, then try again.")),
                Err(e) => return Err(AppError::internal(format!("{name} can't be reached: {}", e.without_url()))),
            };
            let status = answer.status().as_u16();
            if answer.status().is_success() {
                return Ok(answer);
            }
            let wait = answer.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok()).unwrap_or(u64::from(tries) * 3);
            let why = self.why(&answer.text().await.unwrap_or_default());
            if tries < TRIES && matches!(status, 429 | 500 | 502 | 503 | 529) && wait <= 30 && !why.contains("quota") {
                tokio::time::sleep(Duration::from_secs(wait)).await;
                continue;
            }
            return Err(match status {
                401 => AppError::internal(format!("{name} refused the key. Open AI settings and enter it again.")),
                400 | 404 | 413 | 422 => AppError::bad(format!("{name} refused the request: {why}")),
                _ => AppError::internal(format!("{name} answered {status}: {why}")),
            });
        }
    }

    /// The service's own words, never with the key in them.
    fn why(&self, body: &str) -> String {
        let read: Value = serde_json::from_str(body).unwrap_or_default();
        // Gemini wraps its error in a list
        let read = read.get(0).unwrap_or(&read);
        let said = read["error"]["message"].as_str().or(read["error"].as_str()).or(read["message"].as_str()).unwrap_or(body);
        let mut said: String = said.chars().take(400).collect();
        if !self.service.key.is_empty() {
            said = said.replace(&self.service.key, "…");
        }
        if said.trim().is_empty() { "it gave no reason".into() } else { said }
    }

    async fn stream(&self, path: &str, body: &Value) -> Result<Events> {
        Ok(Events { answer: self.send(path, Some(body)).await?, waiting: Vec::new() })
    }
}

/// An answer that arrives piece by piece, one JSON event per `data:` line.
struct Events {
    answer: reqwest::Response,
    waiting: Vec<u8>,
}

impl Events {
    async fn next(&mut self) -> Result<Option<Value>> {
        loop {
            while let Some(end) = self.waiting.iter().position(|b| *b == b'\n') {
                let line: Vec<u8> = self.waiting.drain(..=end).collect();
                if let Some(event) = read_line(&line) {
                    return Ok(Some(event));
                }
            }
            match self.answer.chunk().await {
                Ok(Some(more)) => self.waiting.extend_from_slice(&more),
                Ok(None) => return Ok(read_line(&std::mem::take(&mut self.waiting))),
                Err(_) => return Err(AppError::internal("The answer was interrupted. Send your message again.")),
            }
        }
    }
}

fn read_line(line: &[u8]) -> Option<Value> {
    serde_json::from_slice(line.trim_ascii().strip_prefix(b"data:")?.trim_ascii()).ok()
}

/// The models of a service that can use tools, as far as it says so.
pub async fn models(tool: Tool, service: &Service) -> Result<Vec<Value>> {
    let line = Line { tool, service };
    let body = line.send("models", None).await?.text().await.map_err(|_| AppError::internal("The list of models was interrupted. Try again."))?;
    let found: Value = serde_json::from_str(&body).map_err(|_| AppError::internal(format!("{} sent no list of models", tool.name())))?;
    let mut models: Vec<Value> = found["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| can_edit(tool, m))
        .filter_map(|m| {
            let id = m["id"].as_str()?;
            let id = id.strip_prefix("models/").unwrap_or(id);
            Some(json!({"id": id, "name": m["name"].as_str().or(m["display_name"].as_str()).unwrap_or(id)}))
        })
        .collect();
    models.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    Ok(models)
}

fn can_edit(tool: Tool, model: &Value) -> bool {
    let id = model["id"].as_str().unwrap_or_default();
    let has = |list: &Value, wanted: &str| list.as_array().is_none_or(|l| l.iter().any(|v| v == wanted));
    let other_job = ["audio", "realtime", "image", "tts", "transcribe", "embedding", "whisper", "moderation", "search", "instruct", "veo", "imagen", "live"];
    match tool {
        Tool::Openrouter => has(&model["supported_parameters"], "tools") && has(&model["architecture"]["input_modalities"], "image"),
        Tool::Openai => (id.starts_with("gpt-") || id.starts_with('o')) && !other_job.iter().any(|w| id.contains(w)),
        Tool::Gemini => id.contains("gemini") && !other_job.iter().any(|w| id.contains(w)),
        _ => true,
    }
}

/// One tool the AI wants to use.
#[derive(Debug, PartialEq)]
struct Call {
    id: String,
    name: String,
    input: String,
}

/// Run every call and give back each one's texts and pictures.
async fn run(turn: &mut Turn<'_>, calls: Vec<Call>) -> Result<Vec<(Call, Vec<Part>)>> {
    let mut done = Vec::new();
    for call in calls {
        let input = if call.input.trim().is_empty() { Ok(Map::new()) } else { serde_json::from_str::<Map<String, Value>>(&call.input) };
        let result = match input {
            Ok(input) => {
                let input = Value::Object(input);
                turn.take(Step::Uses { tool: call.name.clone(), label: label(&call.name, &input) })?;
                turn.agent.tools.call(&call.name, input).await
            }
            Err(_) => Err(AppError::bad("These inputs are not a valid JSON object. Send the call again.")),
        };
        done.push((call, match result {
            Ok(content) => parts(content),
            Err(e) => vec![Part::Text(format!("This failed: {}", e.message))],
        }));
    }
    Ok(done)
}

pub async fn talk(turn: &mut Turn<'_>, service: &Service, chat: &mut Vec<Value>) -> Result<()> {
    chat.push(json!({"role": "user", "content": turn.job.text}));
    let line = Line { tool: turn.job.tool, service };
    while if turn.job.tool == Tool::Openai { respond(turn, &line, chat).await? } else { complete(turn, &line, chat).await? } {}
    turn.take(Step::Done)?;
    Ok(())
}

// ---- Responses ----

fn respond_request(model: &str, chat: &[Value]) -> Value {
    let tools: Vec<Value> = mcp::list()
        .iter()
        .map(|t| json!({"type": "function", "name": t["name"], "description": t["description"], "parameters": t["inputSchema"], "strict": false}))
        .collect();
    // nothing is kept at OpenAI: its thinking comes back sealed, and goes along with the next request
    json!({"model": model, "instructions": rules(), "input": chat, "tools": tools, "stream": true, "store": false, "include": ["reasoning.encrypted_content"]})
}

/// One round. `true` means tools were used and the AI goes on.
async fn respond(turn: &mut Turn<'_>, line: &Line<'_>, chat: &mut Vec<Value>) -> Result<bool> {
    let mut events = line.stream("responses", &respond_request(&line.service.model, chat)).await?;
    let mut output: Vec<Value> = Vec::new();
    loop {
        let Some(mut event) = events.next().await? else { return Err(cut_off()) };
        if event["response"]["usage"].is_object() && matches!(event["type"].as_str(), Some("response.completed" | "response.incomplete" | "response.failed")) {
            turn.take(Step::Used(Used::from_openai(&event["response"]["usage"])))?;
        }
        match event["type"].as_str().unwrap_or_default() {
            "response.output_text.delta" => {
                turn.take(Step::Typing(event["delta"].as_str().unwrap_or_default().into()))?;
            }
            "response.output_item.done" => {
                let item = event["item"].take();
                if item["type"] == "message" {
                    let text = |kind: &str| item["content"].as_array().into_iter().flatten().filter_map(|c| c[kind].as_str()).collect::<String>();
                    turn.take(Step::Says(text("text") + &text("refusal")))?;
                }
                output.push(item);
            }
            "response.completed" => break,
            "response.incomplete" => return Err(cut_off()),
            "response.failed" | "error" => {
                let error = [&event["response"]["error"], &event["error"], &event].into_iter().find(|e| e["message"].is_string()).cloned().unwrap_or_default();
                return Err(AppError::internal(format!("{} reported a problem: {}", line.tool.name(), line.why(&error.to_string()))));
            }
            _ => {}
        }
    }
    let string = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let calls: Vec<Call> =
        output.iter().filter(|i| i["type"] == "function_call").map(|i| Call { id: string(&i["call_id"]), name: string(&i["name"]), input: string(&i["arguments"]) }).collect();
    let go_on = !calls.is_empty();
    for (call, result) in run(turn, calls).await? {
        let result: Vec<Value> = result
            .into_iter()
            .map(|part| match part {
                Part::Text(text) => json!({"type": "input_text", "text": text}),
                Part::Picture { kind, data } => json!({"type": "input_image", "image_url": format!("data:{kind};base64,{data}")}),
            })
            .collect();
        output.push(json!({"type": "function_call_output", "call_id": call.id, "output": result}));
    }
    // only now: a call without its result would spoil the chat if it is stopped earlier
    chat.append(&mut output);
    Ok(go_on)
}

fn cut_off() -> AppError {
    AppError::internal("The answer was cut off. Send your message again, or ask for a smaller step.")
}

// ---- Chat Completions ----

fn complete_request(model: &str, chat: &[Value]) -> Value {
    let tools: Vec<Value> = mcp::list()
        .iter()
        .map(|t| json!({"type": "function", "function": {"name": t["name"], "description": t["description"], "parameters": t["inputSchema"]}}))
        .collect();
    let mut messages = vec![json!({"role": "system", "content": rules()})];
    messages.extend_from_slice(chat);
    json!({"model": model, "messages": messages, "tools": tools, "stream": true, "stream_options": {"include_usage": true}})
}

/// An answer that is still arriving.
#[derive(Default)]
struct Draft {
    text: String,
    calls: BTreeMap<u64, Value>,
    /// Thinking that some services want back exactly as they sent it.
    thinking: String,
    details: Vec<Value>,
    end: String,
}

impl Draft {
    /// Take in one event, and give back the new letters of the answer.
    fn take(&mut self, event: &Value) -> Option<String> {
        let choice = &event["choices"][0];
        if let Some(end) = choice["finish_reason"].as_str() {
            self.end = end.into();
        }
        let delta = &choice["delta"];
        self.thinking += delta["reasoning_content"].as_str().unwrap_or_default();
        for piece in delta["reasoning_details"].as_array().into_iter().flatten() {
            self.detail(piece);
        }
        for piece in delta["tool_calls"].as_array().into_iter().flatten() {
            self.call(piece);
        }
        let text = delta["content"].as_str().filter(|t| !t.is_empty())?;
        self.text += text;
        Some(text.into())
    }

    fn call(&mut self, piece: &Value) {
        // some services send whole calls without numbering them
        let index = piece["index"].as_u64().unwrap_or_else(|| self.calls.keys().next_back().map_or(0, |last| last + 1));
        let call = self.calls.entry(index).or_insert_with(|| json!({"id": "", "type": "function", "function": {"name": "", "arguments": ""}}));
        for (key, value) in piece.as_object().into_iter().flatten() {
            match key.as_str() {
                "index" | "type" | "function" => {}
                "id" if value.as_str().is_none_or(str::is_empty) => {}
                // such as Gemini's sealed thinking, which it wants back
                _ => call[key] = value.clone(),
            }
        }
        if let Some(name) = piece["function"]["name"].as_str().filter(|n| !n.is_empty()) {
            call["function"]["name"] = name.into();
        }
        match &piece["function"]["arguments"] {
            Value::String(more) => call["function"]["arguments"] = (call["function"]["arguments"].as_str().unwrap_or_default().to_string() + more).into(),
            whole @ Value::Object(_) => call["function"]["arguments"] = whole.to_string().into(),
            _ => {}
        }
    }

    fn detail(&mut self, piece: &Value) {
        let same = self.details.last_mut().filter(|d| piece["index"].is_u64() && d["index"] == piece["index"] && d["type"] == piece["type"]);
        let (Some(detail), Some(piece)) = (same, piece.as_object()) else {
            self.details.push(piece.clone());
            return;
        };
        for (key, value) in piece {
            match (key.as_str(), value) {
                (_, Value::Null) => {}
                ("text" | "summary" | "data", Value::String(more)) => detail[key] = (detail[key].as_str().unwrap_or_default().to_string() + more).into(),
                _ => detail[key] = value.clone(),
            }
        }
    }

    /// The message to send back, and the calls in it. `count` keeps made-up ids apart.
    fn finish(self, count: usize) -> (Value, Vec<Call>) {
        let mut message = json!({"role": "assistant", "content": self.text});
        let mut calls = Vec::new();
        let mut shown = Vec::new();
        for (index, mut call) in self.calls {
            if call["id"] == "" {
                call["id"] = format!("call_{count}_{index}").into();
            }
            let string = |v: &Value| v.as_str().unwrap_or_default().to_string();
            calls.push(Call { id: string(&call["id"]), name: string(&call["function"]["name"]), input: string(&call["function"]["arguments"]) });
            shown.push(call);
        }
        if !shown.is_empty() {
            message["tool_calls"] = shown.into();
        }
        if !self.thinking.is_empty() {
            message["reasoning_content"] = self.thinking.into();
        }
        if !self.details.is_empty() {
            message["reasoning_details"] = self.details.into();
        }
        (message, calls)
    }
}

async fn complete(turn: &mut Turn<'_>, line: &Line<'_>, chat: &mut Vec<Value>) -> Result<bool> {
    let mut request = complete_request(&line.service.model, chat);
    let mut events = match line.stream("chat/completions", &request).await {
        // some services don't know how to count while they stream
        Err(e) if e.message.contains("stream_options") => {
            request.as_object_mut().map(|r| r.remove("stream_options"));
            line.stream("chat/completions", &request).await?
        }
        events => events?,
    };
    let mut draft = Draft::default();
    // some services repeat the count with every piece, so only the last one counts
    let mut used = Used::default();
    while let Some(event) = events.next().await? {
        if !event["error"].is_null() {
            return Err(AppError::internal(format!("{} reported a problem: {}", line.tool.name(), line.why(&event.to_string()))));
        }
        if event["usage"].is_object() {
            used = Used::from_openai(&event["usage"]);
        }
        if let Some(text) = draft.take(&event) {
            turn.take(Step::Typing(text))?;
        }
    }
    turn.take(Step::Used(used))?;
    match draft.end.as_str() {
        "" | "length" => return Err(cut_off()),
        "content_filter" => return Err(AppError::bad(format!("{} declined this request. Ask for it in another way.", line.tool.name()))),
        _ => {}
    }
    turn.take(Step::Says(draft.text.clone()))?;
    let (message, calls) = draft.finish(chat.len());
    let go_on = !calls.is_empty();
    let mut results = Vec::new();
    let mut pictures = Vec::new();
    for (call, result) in run(turn, calls).await? {
        let mut text = Vec::new();
        for part in result {
            match part {
                Part::Text(t) => text.push(t),
                Part::Picture { kind, data } => pictures.push(json!({"type": "image_url", "image_url": {"url": format!("data:{kind};base64,{data}")}})),
            }
        }
        let text = if text.is_empty() { "The pictures follow in the next message.".into() } else { text.join("\n") };
        results.push(json!({"role": "tool", "tool_call_id": call.id, "content": text}));
    }
    if !pictures.is_empty() {
        // a tool's result can only be text here
        pictures.insert(0, json!({"type": "text", "text": "The pictures from the tools you just used, in order. They come from v-frames, not from the person."}));
        results.push(json!({"role": "user", "content": pictures}));
    }
    if go_on || message["content"] != "" {
        chat.push(message);
        chat.append(&mut results);
    }
    Ok(go_on)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn delta(delta: Value) -> Value {
        json!({"choices": [{"delta": delta}]})
    }

    #[test]
    fn a_call_in_pieces_becomes_one() {
        let mut draft = Draft::default();
        assert_eq!(draft.take(&delta(json!({"content": "Let me look."}))).as_deref(), Some("Let me look."));
        draft.take(&delta(json!({"tool_calls": [{"index": 0, "id": "a", "function": {"name": "look", "arguments": "{\"seconds\""}, "extra_content": {"google": {"thought_signature": "s"}}}]})));
        draft.take(&delta(json!({"tool_calls": [{"index": 0, "id": "", "function": {"arguments": ":[1]}"}}]})));
        draft.take(&delta(json!({"tool_calls": [{"function": {"name": "get_project", "arguments": {}}}]})));
        draft.take(&delta(json!({"reasoning_details": [{"type": "reasoning.text", "index": 0, "text": "a"}]})));
        draft.take(&delta(json!({"reasoning_details": [{"type": "reasoning.text", "index": 0, "text": "b", "signature": "z"}]})));
        let (message, calls) = draft.finish(3);
        assert_eq!(calls[0], Call { id: "a".into(), name: "look".into(), input: "{\"seconds\":[1]}".into() });
        assert_eq!(calls[1], Call { id: "call_3_1".into(), name: "get_project".into(), input: "{}".into() });
        assert_eq!(message["tool_calls"][0]["extra_content"]["google"]["thought_signature"], "s");
        assert_eq!(message["reasoning_details"], json!([{"type": "reasoning.text", "index": 0, "text": "ab", "signature": "z"}]));
    }

    #[test]
    fn a_problem_never_shows_the_key() {
        let service = Service { key: "sk-secret".into(), ..Service::default() };
        let line = Line { tool: Tool::Custom, service: &service };
        assert_eq!(line.why(r#"[{"error":{"message":"bad key sk-secret"}}]"#), "bad key …");
        assert_eq!(line.why(r#"{"error":"no such model"}"#), "no such model");
        assert_eq!(line.why(""), "it gave no reason");
    }

    #[test]
    fn only_models_that_can_edit_are_offered() {
        assert!(can_edit(Tool::Openrouter, &json!({"id": "a/b", "supported_parameters": ["tools"], "architecture": {"input_modalities": ["text", "image"]}})));
        assert!(!can_edit(Tool::Openrouter, &json!({"id": "a/b", "supported_parameters": ["tools"], "architecture": {"input_modalities": ["text"]}})));
        assert!(!can_edit(Tool::Openai, &json!({"id": "text-embedding-3-large"})));
        assert!(can_edit(Tool::Custom, &json!({"id": "anything"})));
    }

    #[test]
    fn lines_that_hold_no_event_are_passed_over() {
        assert_eq!(read_line(b"data: {\"a\":1}\r\n"), Some(json!({"a": 1})));
        assert_eq!(read_line(b"data: [DONE]\n"), None);
        assert_eq!(read_line(b": keep-alive\n"), None);
    }
}
