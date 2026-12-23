"use client";

import { useEffect, useState } from "react";
import { get } from "@/lib/api";

interface Level {
  min: number;
  max: number;
  mean: number;
}
interface Reading {
  stats: { y: Level; r: Level; g: Level; b: Level; saturation: number } | null;
  parade: { traces: Record<string, (Level | null)[]> };
  histogram: { y: number[] };
}

const COLOURS = ["#ff8d80", "#7ed49a", "#86a9ff"];

/** Graphs of the colours at the playhead. They show what tired eyes and a badly set screen hide. */
export function Scopes({ time, version }: { time: number; version: string }) {
  const [reading, setReading] = useState<Reading | null>(null);
  const [problem, setProblem] = useState("");
  useEffect(() => {
    let old = false;
    // wait until the playhead rests
    const timer = setTimeout(() => {
      get<Reading>(`/api/scopes?t=${time}`).then(
        (r) => {
          if (old) return;
          setReading(r);
          setProblem("");
        },
        (e: unknown) => !old && setProblem(e instanceof Error ? e.message : String(e)),
      );
    }, 250);
    return () => {
      old = true;
      clearTimeout(timer);
    };
  }, [time, version]);

  if (problem) return <p className="scopes problem">{problem}</p>;
  if (!reading?.stats) return <p className="scopes hint">Measuring the colours…</p>;
  const { stats, parade, histogram } = reading;
  const channels = Object.values(parade.traces).slice(0, 3);
  const most = Math.max(1, ...histogram.y);
  const cast = Math.max(stats.r.mean, stats.g.mean, stats.b.mean) - Math.min(stats.r.mean, stats.g.mean, stats.b.mean);
  return (
    <section className="scopes" aria-label="Colour graphs">
      <figure>
        <svg viewBox="0 0 300 100" preserveAspectRatio="none" role="img" aria-label="Red, green and blue from left to right">
          {[0, 50, 100].map((y) => (
            <line key={y} x1="0" x2="300" y1={y} y2={y} />
          ))}
          {channels.map((columns, c) =>
            columns.map((level, i) => {
              if (!level) return null;
              const x = c * 100 + (i / columns.length) * 98;
              return <rect key={`${c} ${i}`} x={x} width={98 / columns.length} y={100 - Math.min(100, level.max)} height={Math.max(1, Math.min(100, level.max) - Math.max(0, level.min))} fill={COLOURS[c]} />;
            }),
          )}
        </svg>
        <figcaption>Red, green, blue</figcaption>
      </figure>
      <figure>
        <svg viewBox={`0 0 ${histogram.y.length} 100`} preserveAspectRatio="none" role="img" aria-label="How many dark and bright points there are">
          <polygon points={`0,100 ${histogram.y.map((n, i) => `${i},${100 - Math.sqrt(n / most) * 100}`).join(" ")} ${histogram.y.length - 1},100`} fill="#d8d8d8" />
        </svg>
        <figcaption>Dark to bright</figcaption>
      </figure>
      <ul>
        <li>Brightness {Math.round(stats.y.mean)}%</li>
        <li>Darkest {Math.round(stats.y.min)}%, brightest {Math.round(stats.y.max)}%</li>
        <li>Colour strength {Math.round(stats.saturation)}%</li>
        <li>{cast < 4 ? "No strong colour tint" : `Red, green and blue differ by ${Math.round(cast)}%`}</li>
      </ul>
    </section>
  );
}
