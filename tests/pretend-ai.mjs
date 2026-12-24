#!/usr/bin/env node
// Stands in for Claude Code, Codex and Antigravity in tests/chat.mjs. It speaks each tool's real
// protocol and calls the real editing tools, but it doesn't think: the message says what to call,
// as `CALL [{"tool": "...", "args": {...}}]`.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { createInterface } from "node:readline";

const me = basename(process.argv[1]);
const args = process.argv.slice(2);
const print = (event) => process.stdout.write(`${JSON.stringify(event)}\n`);

let id = 0;
async function ask(address, method, params) {
  const response = await fetch(address, {
    method: "POST",
    headers: { "content-type": "application/json", accept: "application/json, text/event-stream" },
    body: JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params }),
  });
  const { result, error } = await response.json();
  if (error) throw new Error(error.message);
  return result;
}

/** Do every call in the message, tell `show` about each, and answer with all results as JSON. */
async function work(address, message, show) {
  await ask(address, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: me, version: "0" } });
  const calls = JSON.parse(message.slice(message.lastIndexOf("CALL ") + 5));
  const results = [];
  for (const { tool, args: input = {} } of calls) {
    if (input.version === "now") {
      const project = await ask(address, "tools/call", { name: "get_project", arguments: {} });
      input.version = JSON.parse(project.content[0].text).version;
    }
    if ((await show(tool, input)) === false) {
      results.push({ tool, refused: true });
      continue;
    }
    const { content, isError } = await ask(address, "tools/call", { name: tool, arguments: input });
    const text = content.filter((c) => c.type === "text").map((c) => c.text);
    results.push({ tool, isError, text, pictures: content.filter((c) => c.type === "image").length });
  }
  return JSON.stringify(results);
}

const input = async () => {
  let text = "";
  for await (const part of process.stdin) text += part;
  return text;
};

if (me === "claude") {
  if (args[0] === "auth") print({ loggedIn: true });
  else if (args.includes("--input-format")) {
    // what is left on the plan; it must be asked without a message to the AI
    createInterface({ input: process.stdin }).on("line", (line) => {
      const { type, request_id, request } = JSON.parse(line);
      if (type !== "control_request") throw new Error(`a message was sent: ${line}`);
      const limits = [{ kind: "session", group: "session", percent: 12, resets_at: "2030-01-01T10:20:00+00:00", scope: null }];
      print({ type: "control_response", response: { subtype: "success", request_id, response: request.subtype === "get_usage" ? { rate_limits: { limits } } : {} } });
    });
  } else {
    const { mcpServers } = JSON.parse(readFileSync(args[args.indexOf("--mcp-config") + 1], "utf8"));
    print({ type: "system", subtype: "init", session_id: "claude-1" });
    const usage = { input_tokens: 10, cache_creation_input_tokens: 30, cache_read_input_tokens: 200, output_tokens: 1 };
    print({ type: "stream_event", event: { type: "message_start", message: { usage } } });
    print({ type: "stream_event", event: { type: "message_delta", usage: { output_tokens: 7 } } });
    const said = await work(mcpServers.vframes.url, await input(), (tool, input) =>
      print({ type: "assistant", message: { content: [{ type: "tool_use", name: `mcp__vframes__${tool}`, input }] } }),
    );
    print({ type: "assistant", message: { content: [{ type: "text", text: said }] } });
    print({ type: "result", is_error: false, result: said, usage: { ...usage, output_tokens: 57 } });
  }
} else if (me === "codex") {
  if (args[0] === "exec") {
    const address = args.find((a) => a.startsWith("mcp_servers.vframes.url=")).split("=")[1];
    print({ type: "thread.started", thread_id: "codex-1" });
    const said = await work(address, await input(), (tool, input) =>
      print({ type: "item.started", item: { type: "mcp_tool_call", server: "vframes", tool, arguments: input, status: "in_progress" } }),
    );
    print({ type: "item.completed", item: { type: "agent_message", text: said } });
    // like the real one, it counts from the start of its chat
    const file = join(dirname(process.argv[1]), "codex-messages");
    const count = 1 + (args.includes("resume") && existsSync(file) ? Number(readFileSync(file, "utf8")) : 0);
    writeFileSync(file, String(count));
    print({ type: "turn.completed", usage: { input_tokens: 1000 * count, cached_input_tokens: 800 * count, output_tokens: 50 * count } });
  }
} else if (args[0] === "login") {
  process.exit(args[1] === "--status" ? 0 : 1);
} else if (args[0] === "usage") {
  const buckets = [
    { id: "gemini-weekly", window: "weekly", remaining_fraction: 0.75, reset_time: "2030-01-05T10:20:00Z" },
    { id: "gemini-5h", window: "5h", remaining_fraction: 0.5, reset_time: "2030-01-01T10:20:00Z" },
  ];
  print({ status: "SUCCESS", command: { name: "usage", data: { groups: [{ name: "Gemini Models", buckets }] } } });
} else {
  // like the real one, it runs with all of its own tools when it can't find the agent
  const agent = join(process.cwd(), ".agents", "agents", `${args[args.indexOf("--agent") + 1]}.md`);
  const limited = existsSync(agent) && readFileSync(agent, "utf8").includes("\ntools: []\n");
  let address;
  const waiting = new Map();
  const send = (message) => print({ jsonrpc: "2.0", ...message });
  const update = (update) => send({ method: "session/update", params: { sessionId: "agy-1", update } });
  createInterface({ input: process.stdin }).on("line", async (line) => {
    const { id, method, params, result } = JSON.parse(line);
    if (!method) return waiting.get(id)?.(result);
    if (method === "initialize") send({ id, result: { protocolVersion: 1, agentCapabilities: { mcpCapabilities: { http: true } } } });
    if (method === "session/new") {
      address = params.mcpServers[0].url;
      send({ id, result: { sessionId: "agy-1" } });
    }
    if (method === "session/prompt") {
      let asked = 0;
      const said = await work(address, params.prompt[0].text, async (tool, input) => {
        const own = tool === "run_command" || !limited;
        const [name, rawInput] = own
          ? ["run_command", { CommandLine: "date" }]
          : asked % 2 // it uses both ways
            ? [`mcp_vframes_${tool}`, input]
            : ["call_mcp_tool", { ServerName: "vframes", ToolName: tool, Arguments: input }];
        const toolCall = { toolCallId: `${asked}`, name, title: own ? "date" : `MCP Tool ${tool}`, kind: "execute", rawInput };
        update({ sessionUpdate: "tool_call", ...toolCall });
        const turnUsage = { inputTokens: 100, outputTokens: 20, cachedReadTokens: 0, cachedWriteTokens: 0, thoughtTokens: 5, totalTokens: 120 };
        update({ sessionUpdate: "usage_update", used: 120, size: 1048576, _meta: { antigravity: { turnUsage } } });
        const question = `ask-${++asked}`;
        const answer = new Promise((done) => waiting.set(question, done));
        const options = [{ optionId: "yes", name: "Allow", kind: "allow_once" }, { optionId: "no", name: "Reject", kind: "reject_once" }];
        send({ id: question, method: "session/request_permission", params: { sessionId: "agy-1", toolCall, options } });
        return (await answer).outcome.optionId === "yes";
      });
      for (let i = 0; i < said.length; i += 500) update({ sessionUpdate: "agent_message_chunk", content: { type: "text", text: said.slice(i, i + 500) } });
      const turnUsage = { inputTokens: 300, outputTokens: 60, cachedReadTokens: 700, cachedWriteTokens: 0, thoughtTokens: 5, totalTokens: 1060 };
      update({ sessionUpdate: "usage_update", used: 1060, size: 1048576, _meta: { antigravity: { turnUsage } } });
      send({ id, result: { stopReason: "end_turn", usage: turnUsage } });
    }
  });
}
