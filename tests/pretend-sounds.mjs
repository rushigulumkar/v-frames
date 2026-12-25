#!/usr/bin/env node
// Stands in for audio.cpp's server, which makes sounds from words: a tone with silence around it.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";

const RATE = 48_000;

/** A 16-bit WAV with one channel for sounds and two for music, as the real models make them. */
function wav(seconds, channels) {
  const frames = seconds * RATE;
  const data = Buffer.alloc(frames * channels * 2);
  for (let i = frames / 4; i < (frames * 3) / 4; i++) for (let c = 0; c < channels; c++) data.writeInt16LE(Math.sin(i / 20) * 9000, (i * channels + c) * 2);
  const head = Buffer.alloc(44);
  head.write("RIFF");
  head.writeUInt32LE(36 + data.length, 4);
  head.write("WAVEfmt ", 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(channels, 22);
  head.writeUInt32LE(RATE, 24);
  head.writeUInt32LE(RATE * channels * 2, 28);
  head.writeUInt16LE(channels * 2, 32);
  head.writeUInt16LE(16, 34);
  head.write("data", 36);
  head.writeUInt32LE(data.length, 40);
  return Buffer.concat([head, data]);
}

if (process.argv.includes("--list-devices")) {
  console.log('available_devices=2\nCUDA:0 "Pretend card" [GPU]\nCPU:0 "Pretend processor" [CPU]');
  process.exit();
}
const settings = JSON.parse(readFileSync(process.argv[process.argv.indexOf("--config") + 1], "utf8"));
assert.equal(settings.host, "127.0.0.1");
assert.equal(settings.backend, "cuda");

createServer(async (request, response) => {
  const answer = (status, body) => response.writeHead(status, { "content-type": "application/json" }).end(JSON.stringify(body));
  if (request.url === "/health") return answer(200, { status: "ok" });
  const { model, request: wanted } = JSON.parse(Buffer.concat(await request.toArray()).toString());
  const music = model === "ace_step";
  if (!settings.models.some((m) => m.id === model)) return answer(404, { error: { message: `no model ${model}` } });
  if (music && wanted.lyrics !== "[Instrumental]") return answer(400, { error: { message: "somebody would sing" } });
  const wait = wanted.text.includes("slow") ? 2500 : 100;
  setTimeout(() => answer(200, { audio: wav(wanted.options.duration_sec, music ? 2 : 1).toString("base64"), sample_rate: RATE, channels: music ? 2 : 1 }), wait);
}).listen(settings.port, settings.host);
