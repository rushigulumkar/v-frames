const STEPS = [
  { text: "Install Rust, once.", code: "winget install --id Rustlang.Rustup --exact" },
  {
    text: "Install Microsoft's C++ build tools, once. They take several GB.",
    code: 'winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"',
  },
  { text: "In the v-frames folder, stop the app with Ctrl+C and start it again. The first start builds the server, which takes a while.", code: "npm run dev" },
];

export function Offline() {
  return (
    <main className="offline">
      <h1>The editing server isn’t running</h1>
      <p>v-frames needs its Rust server on this computer. If it is still being built, just wait: this page opens the editor by itself as soon as the server starts.</p>
      <ol>
        {STEPS.map((s) => (
          <li key={s.code}>
            {s.text}
            <code>{s.code}</code>
          </li>
        ))}
      </ol>
    </main>
  );
}
