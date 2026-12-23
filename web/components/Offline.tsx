const STEPS = [
  { text: "Install Rust, once.", code: "winget install --id Rustlang.Rustup --exact" },
  {
    text: "Install Microsoft's C++ build tools, once. They take several GB.",
    code: 'winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"',
  },
  { text: "In the v-frames/server folder, start the server. The first start builds it, which takes a while.", code: "cargo run --release" },
];

export function Offline() {
  return (
    <main className="offline">
      <h1>The editing server isn’t running</h1>
      <p>v-frames needs its Rust server on this computer. This page opens the editor by itself as soon as the server starts.</p>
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
