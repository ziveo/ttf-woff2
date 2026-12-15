import wasmInit, {
  convert_ttf_to_woff2,
  inspect_font,
  render_glyph_svg,
} from "../wasm/ttf_woff2.js";

let initPromise = null;
let ready = false;

function toUint8Array(input) {
  if (input instanceof Uint8Array) return input;
  if (input instanceof ArrayBuffer) return new Uint8Array(input);
  if (ArrayBuffer.isView(input)) {
    return new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
  }
  throw new TypeError("Expected Uint8Array or ArrayBuffer");
}

function assertReady() {
  if (!ready) {
    throw new Error("WASM not initialized yet — await init() before calling font functions");
  }
}

/**
 * Initialize the WOFF2 WebAssembly module in browser / Web Worker / edge environments.
 * @param {RequestInfo | URL | Response | BufferSource | WebAssembly.Module | { module_or_path: RequestInfo | URL | Response | BufferSource | WebAssembly.Module }} [wasmInput]
 * @returns {Promise<void>}
 */
export async function init(wasmInput) {
  if (ready) return;
  if (!initPromise) {
    const source =
      wasmInput && typeof wasmInput === "object" && "module_or_path" in wasmInput
        ? wasmInput
        : { module_or_path: wasmInput ?? new URL("../wasm/ttf_woff2_bg.wasm", import.meta.url) };
    initPromise = wasmInit(source)
      .then(() => {
        ready = true;
      })
      .catch((err) => {
        initPromise = null;
        throw err;
      });
  }
  return initPromise;
}

/**
 * Convert TTF or OTF bytes to WOFF2 bytes (`Uint8Array`).
 * Requires `await init()` first.
 * @param {ArrayBufferView | ArrayBuffer} input
 * @returns {Uint8Array}
 */
export function ttfToWoff2(input) {
  assertReady();
  return convert_ttf_to_woff2(toUint8Array(input), 11);
}

/**
 * Inspect TTF/OTF metadata, metrics, and variable font axes.
 * Requires `await init()` first.
 * @param {ArrayBufferView | ArrayBuffer} input
 * @returns {object}
 */
export function inspectFont(input) {
  assertReady();
  return inspect_font(toUint8Array(input));
}

/**
 * Extract an SVG outline path and metrics for the first character of `ch`.
 * Requires `await init()` first.
 * @param {ArrayBufferView | ArrayBuffer} input
 * @param {string} ch
 * @returns {object}
 */
export function renderGlyphSvg(input, ch) {
  assertReady();
  return render_glyph_svg(toUint8Array(input), ch);
}

export default ttfToWoff2;
