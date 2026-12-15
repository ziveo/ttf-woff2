/* tslint:disable */
/* eslint-disable */

/**
 * Convert TTF or OTF bytes to WOFF2 bytes (`Uint8Array` in JS).
 */
export function convert_ttf_to_woff2(ttf_bytes: Uint8Array | number[], quality?: number | null): Uint8Array;

/**
 * Inspect TTF/OTF metadata, metrics, and variable font axes.
 */
export function inspect_font(ttf_bytes: Uint8Array | number[]): any;

/**
 * Extract an SVG vector path and metrics for the first character of `ch`.
 */
export function render_glyph_svg(ttf_bytes: Uint8Array | number[], ch: string): any;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly convert_ttf_to_woff2: (a: number, b: number, c: number) => [number, number, number, number];
    readonly inspect_font: (a: number, b: number) => [number, number, number];
    readonly render_glyph_svg: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
