"use client";

import { useEditor } from "@/lib/editor";
import type { Limit, Used } from "@/lib/types";

const short = new Intl.NumberFormat("en", { notation: "compact", maximumSignificantDigits: 3 });
const exact = new Intl.NumberFormat("en");

const spell = (what: string, { input, cached, output }: Used) => `${what}: ${exact.format(input)} input, of which ${exact.format(cached)} reused, and ${exact.format(output)} output.`;

/** "3:50 PM", or with the day when it isn't today. */
function when(iso: string) {
  const date = new Date(iso);
  const time = date.toLocaleTimeString("en", { hour: "numeric", minute: "2-digit" });
  if (date.toDateString() === new Date().toDateString()) return time;
  return `${date.toLocaleDateString("en", { day: "numeric", month: "short" })}, ${time}`;
}

function Left({ limit: { kind, group, only, left, resets } }: { limit: Limit }) {
  const name = kind === "session" ? "5-hour limit" : `${group === "weekly" ? "Weekly" : group} limit${only ? ` for ${only}` : ""}`;
  return (
    <span className={left <= 10 ? "low" : undefined}>
      {name}: <b>{Math.floor(left)}%</b> left{resets && `, resets ${when(resets)}`}
    </span>
  );
}

/** Below the message box: the tokens this project used, and what is left on the person's plan. */
export function Tokens() {
  const { tokens, limits, tool, ready } = useEditor();
  if (!tokens) return null;
  const { project, last } = tokens;
  const name = ready.find((r) => r.id === tool)?.name;
  const known = limits?.tool === tool ? limits : null;
  return (
    <div className="tokens">
      {project.input + project.output > 0 ? (
        <p title={`${spell("This project", project)}${last.input + last.output > 0 ? `\n${spell("Last message", last)}` : ""}\nReused means the AI had read it before. That usually costs much less.`}>
          <span>
            Tokens in this project: <b>{short.format(project.input)}</b> input{project.cached > 0 && <span className="extra"> ({short.format(project.cached)} reused)</span>}, <b>{short.format(project.output)}</b> output
          </span>
          {last.input + last.output > 0 && (
            <span>
              Last message: {short.format(last.input)} input, {short.format(last.output)} output
            </span>
          )}
        </p>
      ) : (
        <p>{tool === "antigravity" ? "Antigravity doesn’t say how many tokens it uses" : "Tokens in this project: none counted yet"}</p>
      )}
      {!known && tool === "claude" && <p>Your whole Claude plan: looking…</p>}
      {known?.limits && (
        <p className="whats-left" title="Every project shares this, and so does Claude everywhere else you use it. Claude gives it in percent, not in tokens.">
          <span className="extra">Your whole Claude plan</span>
          {known.limits.map((limit) => (
            <Left key={limit.kind + limit.only} limit={limit} />
          ))}
        </p>
      )}
      {known && !known.limits && tool !== "ollama" && <p>v-frames can’t see how much you have left on {name}</p>}
    </div>
  );
}
