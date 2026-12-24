/** Files go straight to the Rust server: Next.js cuts what it passes on at 10 MB. */
const SERVER = "http://127.0.0.1:3013";

export class ApiError extends Error {
  constructor(
    message: string,
    readonly code: string,
  ) {
    super(message);
  }
}

/** The server isn't running, or the web app can't reach it. */
export const isOffline = (e: unknown) => e instanceof ApiError && e.code === "offline";

async function answer<T>(response: Response): Promise<T> {
  const text = await response.text();
  let body: unknown;
  try {
    body = JSON.parse(text);
  } catch {
    // Next.js answers in plain text or HTML when it can't reach the Rust server
    if (response.status >= 500) throw new ApiError("The v-frames server isn't running", "offline");
    throw new ApiError(text.slice(0, 300) || `The server answered ${response.status}`, "bad_request");
  }
  if (!response.ok) {
    const { error, code } = body as { error?: string; code?: string };
    throw new ApiError(error ?? `The server answered ${response.status}`, code ?? "internal");
  }
  return body as T;
}

async function call<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(path, { cache: "no-store", ...init });
  } catch {
    throw new ApiError("The v-frames server isn't running", "offline");
  }
  return answer<T>(response);
}

export const get = <T>(path: string) => call<T>(path);

export const post = <T>(path: string, body: unknown = {}) =>
  call<T>(path, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });

/** A small file, passed on by the web app. */
export const sendFile = <T>(path: string, file: File) => call<T>(path, { method: "POST", headers: { "content-type": "application/octet-stream" }, body: file });

/** Speech from the microphone, straight to the Rust server: long ones take longer than Next.js waits. */
export const dictate = (sound: Int16Array<ArrayBuffer>) => call<{ text: string }>(`${SERVER}/api/dictate`, { method: "POST", headers: { "content-type": "application/octet-stream" }, body: sound });

/** Uploads with progress, which `fetch` can't report. */
export function upload<T>(path: string, file: File, onProgress: (part: number) => void): Promise<T> {
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest();
    request.open("POST", SERVER + path);
    request.setRequestHeader("content-type", "application/octet-stream");
    request.upload.onprogress = (e) => e.lengthComputable && onProgress(e.loaded / e.total);
    request.onerror = () => reject(new ApiError("The upload was interrupted", "offline"));
    request.onload = () => answer<T>(new Response(request.responseText, { status: request.status })).then(resolve, reject);
    request.send(file);
  });
}
