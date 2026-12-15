import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { init, inspectFont, renderGlyphSvg, ttfToWoff2 } from "../src/browser.mjs";

const PKG_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const WASM_PATH = path.join(PKG_ROOT, "wasm/ttf_woff2_bg.wasm");
const JET_PATH = path.join(PKG_ROOT, "demo/samples/JetBrainsMono-Variable.ttf");

test("browser entry enforces init(), retries after failure, and avoids deprecation warnings", async () => {
  const ttf = fs.readFileSync(JET_PATH);
  const wasmBytes = fs.readFileSync(WASM_PATH);

  assert.throws(() => ttfToWoff2(ttf), /WASM not initialized yet/);
  assert.throws(() => inspectFont(ttf), /WASM not initialized yet/);
  assert.throws(() => renderGlyphSvg(ttf, "A"), /WASM not initialized yet/);

  const warnings = [];
  const origWarn = console.warn;
  console.warn = (...args) => warnings.push(args.join(" "));
  try {
    // First attempt with invalid bytes must reject and NOT poison initPromise
    await assert.rejects(() => init(new Uint8Array([0, 1, 2, 3])));

    // Retry with valid raw WASM bytes must succeed cleanly without wasm-bindgen warnings
    await init(wasmBytes);
    await init(wasmBytes); // idempotent
  } finally {
    console.warn = origWarn;
  }

  assert.deepEqual(warnings, []);

  const woff2 = ttfToWoff2(ttf);
  assert.ok(woff2 instanceof Uint8Array);
  assert.equal(Buffer.from(woff2.subarray(0, 4)).toString("ascii"), "wOF2");
  assert.equal(woff2.length, 70648);

  const info = inspectFont(ttf);
  assert.equal(info.family_name, "JetBrains Mono");
  assert.equal(info.is_variable, true);

  const svg = renderGlyphSvg(ttf, "A");
  assert.ok(svg.svg_path.length > 0);
  assert.ok(svg.advance_width > 0);
});
