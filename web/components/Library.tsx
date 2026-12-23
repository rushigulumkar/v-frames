"use client";

import { useState } from "react";
import { Captions } from "./Captions";
import { Materials } from "./Materials";
import { Techniques } from "./Techniques";
import { Tabs } from "./ui";
import { Voice } from "./Voice";

export function Library() {
  const [tab, setTab] = useState<"materials" | "voice" | "captions" | "techniques">("materials");
  return (
    <>
      <Tabs
        label="Library"
        value={tab}
        onChange={setTab}
        tabs={[
          ["materials", "Materials"],
          ["voice", "Voice"],
          ["captions", "Captions"],
          ["techniques", "Effects"],
        ]}
      />
      <div className="panel">
        {tab === "materials" && <Materials />}
        {tab === "voice" && <Voice />}
        {tab === "captions" && <Captions />}
        {tab === "techniques" && <Techniques />}
      </div>
    </>
  );
}
