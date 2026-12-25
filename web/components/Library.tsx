"use client";

import { useState } from "react";
import { Captions } from "./Captions";
import { Graphics } from "./Graphics";
import { Materials } from "./Materials";
import { Sounds } from "./Sounds";
import { Techniques } from "./Techniques";
import { Tabs } from "./ui";
import { Voice } from "./Voice";

export function Library() {
  const [tab, setTab] = useState<"materials" | "voice" | "sounds" | "captions" | "graphics" | "techniques">("materials");
  return (
    <>
      <Tabs
        label="Library"
        value={tab}
        onChange={setTab}
        tabs={[
          ["materials", "Materials"],
          ["voice", "Voice"],
          ["sounds", "Sounds"],
          ["captions", "Captions"],
          ["graphics", "Graphics"],
          ["techniques", "Effects"],
        ]}
      />
      <div className="panel">
        {tab === "materials" && <Materials />}
        {tab === "voice" && <Voice />}
        {tab === "sounds" && <Sounds />}
        {tab === "captions" && <Captions />}
        {tab === "graphics" && <Graphics />}
        {tab === "techniques" && <Techniques />}
      </div>
    </>
  );
}
