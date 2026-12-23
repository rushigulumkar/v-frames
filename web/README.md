# v-frames web app

The editor, in Next.js and TypeScript. It runs on <http://localhost:3012> and needs the Rust server from `../server` on port 3013.

```
npm install
npm run build
npm run start
```

- `npm run dev` runs it while you change the code.
- `npm run lint` and `npx tsc --noEmit` check the code.
- `next.config.ts` passes `/api` calls to the server. Uploads go straight to port 3013, because Next.js cuts large ones off.
- `lib/editor.tsx` holds the open project and every action. `components/` holds the screens.
