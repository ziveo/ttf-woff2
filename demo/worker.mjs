import { init, ttfToWoff2 } from "./src/browser.mjs";

const ready = init();

self.addEventListener("message", async (event) => {
  const { id, buffer } = event.data || {};
  if (id === undefined || !(buffer instanceof ArrayBuffer)) return;

  try {
    await ready;
    const t0 = performance.now();
    const woff2 = ttfToWoff2(new Uint8Array(buffer));
    const dt = performance.now() - t0;
    const out = woff2.slice();
    self.postMessage(
      { id, ok: true, buffer: out.buffer, byteOffset: 0, byteLength: out.byteLength, dt },
      [out.buffer],
    );
  } catch (err) {
    self.postMessage({ id, ok: false, error: String(err?.message || err) });
  }
});
