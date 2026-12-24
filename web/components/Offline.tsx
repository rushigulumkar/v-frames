export function Offline() {
  return (
    <main className="offline">
      <h1>The editing server isn’t ready yet</h1>
      <p>The first start builds the server, which can take 10 to 30 minutes. Just wait: this page opens the editor by itself as soon as it is ready.</p>
      <p>To see how far it is, look at the terminal where you started v-frames. If it stopped, the terminal says what is missing. Install that, then start again:</p>
      <code>npm run dev</code>
    </main>
  );
}
