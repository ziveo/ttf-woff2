import type { FontInfo, GlyphSvg } from "./index.js";
export type { FontInfo, GlyphSvg, VariationAxisInfo } from "./index.js";

export type WasmInitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export function init(
  wasmInput?: WasmInitInput | { module_or_path: WasmInitInput },
): Promise<void>;
export function ttfToWoff2(input: ArrayBufferView | ArrayBuffer): Uint8Array;
export function inspectFont(input: ArrayBufferView | ArrayBuffer): FontInfo;
export function renderGlyphSvg(input: ArrayBufferView | ArrayBuffer, ch: string): GlyphSvg;
export default ttfToWoff2;
