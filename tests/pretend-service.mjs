// Stands in for the AI services in tests/chat.mjs: Claude's own format, and the one most other
// services share. It checks what v-frames sends, but it doesn't think: the message says what to
// call, as `CALL [{"tool": "...", "args": {...}}]`.
import assert from "node:assert/strict";
import { createServer } from "node:http";

/** What the last thing the person said asks for, and what has already been answered since then. */
function plan(messages, isPerson, results) {
  const from = messages.findLastIndex(isPerson);
  const words = JSON.stringify(messages[from].content);
  const said = typeof messages[from].content === "string" ? messages[from].content : messages[from].content.map((c) => c.text ?? "").join("");
  assert.ok(said.includes("CALL "), words.slice(0, 300));
  return { calls: JSON.parse(said.slice(said.lastIndexOf("CALL ") + 5).split("\n")[0]), done: messages.slice(from + 1).flatMap(results) };
}

const versionIn = (texts) => texts.map((t) => { try { return JSON.parse(t).version; } catch { return undefined; } }).findLast(Boolean);

/** The next round: read the version if an edit needs it, then all calls in one go, then the answer. */
function next({ calls, done }) {
  const needs = calls.some((c) => c.args?.version === "now");
  if (needs && !done.length) return { use: [{ tool: "get_project", args: {} }] };
  const skip = needs ? 1 : 0;
  if (done.length === skip) {
    const version = versionIn(done.map((d) => d.text));
    return { use: calls.map(({ tool, args = {} }) => ({ tool, args: args.version === "now" ? { ...args, version } : args })) };
  }
  return { say: JSON.stringify(done.slice(skip).map((d, i) => ({ tool: calls[i].tool, isError: d.isError, text: [d.text], pictures: d.pictures }))) };
}

function checkSetup(system, tools) {
  assert.ok(system.includes("# God, the operator") && system.includes("# Working basics"), "the AI did not get the operator");
  for (const name of ["edit", "recipe", "read_skill", "save_brief", "speech_to_text", "make_voiceover", "make_sound"]) assert.ok(tools.includes(name), `${name} was not offered`);
}

/** A chat may only grow: what was sent once has to come back unchanged. */
const sent = new Map();
function onlyGrows(kind, messages) {
  const plain = messages.map((m) => JSON.stringify(m, (key, value) => (key === "cache_control" ? undefined : value)));
  const before = sent.get(kind) ?? [];
  before.forEach((m, i) => assert.equal(plain[i], m, `${kind}: message ${i} changed`));
  sent.set(kind, plain);
}

function common(body, send) {
  checkSetup(body.messages[0].content, body.tools.map((t) => t.function.name));
  onlyGrows("common", body.messages);
  const step = next(plan(body.messages, (m) => m.role === "user" && typeof m.content === "string", (m) => (m.role === "tool" ? [{ text: m.content, isError: m.content.startsWith("This failed: "), pictures: 0 }] : [])));
  const event = (delta, finish_reason = null) => send(null, { choices: [{ index: 0, delta, finish_reason }] });
  if (step.use) {
    step.use.forEach(({ tool, args }, index) => {
      const text = JSON.stringify(args);
      event({ tool_calls: [{ index, id: `call-${body.messages.length}-${index}`, type: "function", function: { name: tool, arguments: text.slice(0, 5) } }] });
      event({ tool_calls: [{ index, function: { arguments: text.slice(5) } }] });
    });
    event({}, "tool_calls");
  } else {
    for (let i = 0; i < step.say.length; i += 400) event({ content: step.say.slice(i, i + 400) });
    event({}, "stop");
  }
  assert.equal(body.stream_options?.include_usage, true, "the tokens were not asked for");
  send(null, { choices: [], usage: { prompt_tokens: 1240, prompt_tokens_details: { cached_tokens: 200 }, completion_tokens: 57 } });
}

function claude(body, send) {
  checkSetup(typeof body.system === "string" ? body.system : body.system.map((s) => s.text).join(""), body.tools.map((t) => t.name));
  onlyGrows("claude", body.messages);
  const parts = (m) => (typeof m.content === "string" ? [] : m.content);
  const step = next(
    plan(body.messages, (m) => m.role === "user" && !parts(m).some((c) => c.type === "tool_result"), (m) =>
      parts(m).filter((c) => c.type === "tool_result").map((c) => ({
        text: typeof c.content === "string" ? c.content : c.content.filter((p) => p.type === "text").map((p) => p.text).join("\n"),
        isError: c.is_error === true,
        pictures: typeof c.content === "string" ? 0 : c.content.filter((p) => p.type === "image").length,
      })),
    ),
  );
  send("message_start", { type: "message_start", message: { id: "msg_test", type: "message", role: "assistant", model: body.model, content: [], stop_reason: null, stop_sequence: null, usage: { input_tokens: 1, output_tokens: 1 } } });
  let index = 0;
  const block = (start, ...deltas) => {
    send("content_block_start", { type: "content_block_start", index, content_block: start });
    for (const delta of deltas) send("content_block_delta", { type: "content_block_delta", index, delta });
    send("content_block_stop", { type: "content_block_stop", index });
    index++;
  };
  block({ type: "thinking", thinking: "", signature: "" }, { type: "signature_delta", signature: `sealed-${body.messages.length}` });
  if (step.use)
    step.use.forEach(({ tool, args }, i) => {
      const text = JSON.stringify(args);
      block({ type: "tool_use", id: `toolu_${body.messages.length}_${i}`, name: tool, input: {} }, { type: "input_json_delta", partial_json: text.slice(0, 5) }, { type: "input_json_delta", partial_json: text.slice(5) });
    });
  else block({ type: "text", text: "" }, ...(step.say.match(/[\s\S]{1,400}/g) ?? []).map((text) => ({ type: "text_delta", text })));
  const part = { input_tokens: 10, cache_creation_input_tokens: 30, cache_read_input_tokens: 200, output_tokens: 7 };
  send("message_delta", { type: "message_delta", delta: { stop_reason: step.use ? "tool_use" : "end_turn", stop_sequence: null }, usage: { ...part, iterations: [{ type: "compaction", input_tokens: 1000, output_tokens: 50 }, { type: "message", ...part }] } });
  send("message_stop", { type: "message_stop" });
}

/** Starts it on a free port of this computer. */
export async function pretendService() {
  const problems = [];
  const server = createServer(async (request, response) => {
    try {
      let text = "";
      for await (const part of request) text += part;
      if (request.url.endsWith("/models")) return response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify({ data: [{ id: "pretend-1" }] }));
      const answer = request.url.startsWith("/v1/messages") ? claude : common;
      const events = [];
      answer(JSON.parse(text), (name, data) => events.push(`${name ? `event: ${name}\n` : ""}data: ${JSON.stringify(data)}\n\n`));
      response.writeHead(200, { "content-type": "text/event-stream" }).end(events.join(""));
    } catch (e) {
      problems.push(e);
      response.writeHead(400, { "content-type": "application/json" }).end(JSON.stringify({ type: "error", error: { type: "invalid_request_error", message: e.message } }));
    }
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return { newChat: () => sent.clear(), address: `http://127.0.0.1:${server.address().port}`, problems, close: () => server.close() };
}
