"use client";

import { THEME } from "@/lib/values";

/** Changes between light and dark, and remembers it. Until then the computer's setting counts. */
export function ThemeSwitch() {
  const change = () => {
    const page = document.documentElement;
    const dark = page.dataset.theme ? page.dataset.theme === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
    page.dataset.theme = dark ? "light" : "dark";
    localStorage.setItem(THEME, page.dataset.theme);
  };
  return (
    <button type="button" className="quiet theme-switch" aria-label="Change between light and dark" title="Light or dark" onClick={change}>
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <circle cx="8" cy="8" r="6" />
        <path d="M8 2a6 6 0 0 1 0 12z" />
      </svg>
    </button>
  );
}
