"use client";

import { useLayoutEffect, useRef, useState } from "react";

const SIZES = "v-frames.size.";
const SMALLEST = { width: 180, height: 140 };

/**
 * The edge between two sections. Drag it to change the size of the section it sits in; double-click
 * for the normal size. `rest` is the section that gives or takes the room and never gets smaller
 * than `keep`. The size becomes the CSS variable `--name` of the grid, and is remembered.
 */
export function Divider({ name, label, edge, rest, normal, keep = 260 }: { name: string; label: string; edge: "left" | "right" | "top"; rest: string; normal: number; keep?: number }) {
  const line = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<number | null>(() => (typeof window === "undefined" ? null : Number(localStorage.getItem(SIZES + name)) || null));
  const side = edge === "top" ? "height" : "width";

  useLayoutEffect(() => {
    const grid = line.current?.parentElement?.parentElement;
    if (size === null) {
      grid?.style.removeProperty(`--${name}`);
      localStorage.removeItem(SIZES + name);
    } else {
      grid?.style.setProperty(`--${name}`, `${size}px`);
      localStorage.setItem(SIZES + name, String(size));
    }
  }, [name, size]);

  /** The size now, and a way to change it that leaves enough room for the rest. */
  const measure = (at: HTMLElement) => {
    const section = at.parentElement;
    const now = section?.getBoundingClientRect()[side] ?? normal;
    const room = section?.parentElement?.querySelector(rest)?.getBoundingClientRect()[side] ?? keep;
    const most = now + Math.max(0, room - keep);
    return (by: number) => setSize(Math.round(Math.min(most, Math.max(Math.min(SMALLEST[side], now), now + by))));
  };

  return (
    <div
      ref={line}
      className="divider"
      data-edge={edge}
      role="separator"
      tabIndex={0}
      aria-label={label}
      aria-orientation={edge === "top" ? "horizontal" : "vertical"}
      aria-valuenow={size ?? normal}
      title="Drag to change the size. Double-click for the normal size."
      onPointerDown={(e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        const at = e.currentTarget;
        const start = edge === "top" ? e.clientY : e.clientX;
        const resize = measure(at);
        const move = (m: PointerEvent) => {
          const by = (edge === "top" ? m.clientY : m.clientX) - start;
          if (by) resize(edge === "right" ? by : -by);
        };
        const end = () => {
          at.removeEventListener("pointermove", move);
          at.removeEventListener("lostpointercapture", end);
          delete at.dataset.dragging;
        };
        at.setPointerCapture(e.pointerId);
        at.dataset.dragging = "true";
        at.addEventListener("pointermove", move);
        at.addEventListener("lostpointercapture", end);
      }}
      onDoubleClick={() => setSize(null)}
      onKeyDown={(e) => {
        const [less, more] = { right: ["ArrowLeft", "ArrowRight"], left: ["ArrowRight", "ArrowLeft"], top: ["ArrowDown", "ArrowUp"] }[edge];
        if (e.key === less || e.key === more) measure(e.currentTarget)(e.key === more ? 20 : -20);
        else if (e.key === "Enter") setSize(null);
        else return;
        e.preventDefault();
        e.stopPropagation();
      }}
    />
  );
}
