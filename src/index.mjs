import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";
import {
  convert_ttf_to_woff2,
  initSync,
  inspect_font,
  render_glyph_svg,
} from "../wasm/ttf_woff2.js";

let initialized = false;

function ensureInit() {
  if (initialized) return;
  const wasmUrl = new URL("../wasm/ttf_woff2_bg.wasm", import.meta.url);
  const wasmBytes = fs.readFileSync(wasmUrl);
  initSync({ module: wasmBytes });
  initialized = true;
}

function toUint8Array(input) {
  if (input instanceof Uint8Array) {
    return input;
  }
  if (input instanceof ArrayBuffer) {
    return new Uint8Array(input);
  }
  if (ArrayBuffer.isView(input)) {
    return new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
  }
  throw new TypeError("Expected Uint8Array, Buffer, or ArrayBuffer");
}

/**
 * Convert TTF or OTF font bytes to a WOFF2 Buffer (Brotli Q11 + SIMD128).
 * @param {ArrayBufferView | ArrayBuffer} input
 * @returns {Buffer}
 */
export function ttfToWoff2(input) {
  ensureInit();
  const out = convert_ttf_to_woff2(toUint8Array(input), 11);
  return Buffer.from(out.buffer, out.byteOffset, out.byteLength);
}

/**
 * Derive the default `.woff2` path next to `inputPath` unless `outputPath` is given.
 * @param {string} inputPath
 * @param {string} [outputPath]
 * @returns {string}
 */
export function resolveOutputPath(inputPath, outputPath) {
  if (outputPath) return outputPath;
  const parsed = path.parse(inputPath);
  return path.join(parsed.dir, `${parsed.name}.woff2`);
}

/**
 * Convert a local `.ttf` / `.otf` file to `.woff2`.
 * @param {string} inputPath
 * @param {string} [outputPath]
 * @returns {{
 *   inputPath: string,
 *   outputPath: string,
 *   inputBytes: number,
 *   outputBytes: number,
 *   savedBytes: number,
 *   savedPercent: number,
 *   elapsedMs: number
 * }}
 */
export function convertFile(inputPath, outputPath) {
  const input = fs.readFileSync(inputPath);
  const t0 = performance.now();
  const woff2 = ttfToWoff2(input);
  const elapsedMs = performance.now() - t0;

  const resolvedOut = resolveOutputPath(inputPath, outputPath);
  const parent = path.dirname(resolvedOut);
  if (parent && parent !== ".") {
    fs.mkdirSync(parent, { recursive: true });
  }
  fs.writeFileSync(resolvedOut, woff2);

  const savedBytes = input.length - woff2.length;
  const savedPercent = input.length > 0 ? (savedBytes / input.length) * 100 : 0;

  return {
    inputPath,
    outputPath: resolvedOut,
    inputBytes: input.length,
    outputBytes: woff2.length,
    savedBytes,
    savedPercent,
    elapsedMs,
  };
}

/**
 * Inspect TTF/OTF metadata, metrics, and variable font axes.
 * @param {ArrayBufferView | ArrayBuffer} input
 * @returns {object}
 */
export function inspectFont(input) {
  ensureInit();
  return inspect_font(toUint8Array(input));
}

/**
 * Extract an SVG outline path and metrics for the first character of `ch`.
 * @param {ArrayBufferView | ArrayBuffer} input
 * @param {string} ch
 * @returns {object}
 */
export function renderGlyphSvg(input, ch) {
  ensureInit();
  return render_glyph_svg(toUint8Array(input), ch);
}

export default ttfToWoff2;
