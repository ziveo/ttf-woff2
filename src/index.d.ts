export interface VariationAxisInfo {
  tag: string;
  min_value: number;
  default_value: number;
  max_value: number;
}

export interface FontInfo {
  family_name: string;
  subfamily_name: string;
  full_name: string;
  version: string;
  designer: string | null;
  license: string | null;
  copyright: string | null;
  format: string;
  file_size: number;
  glyph_count: number;
  units_per_em: number;
  ascender: number;
  descender: number;
  line_gap: number;
  weight: number;
  is_italic: boolean;
  is_bold: boolean;
  is_monospaced: boolean;
  is_variable: boolean;
  variation_axes: VariationAxisInfo[];
}

export interface GlyphSvg {
  character: string;
  glyph_id: number;
  svg_path: string;
  advance_width: number;
  units_per_em: number;
  ascender: number;
  descender: number;
  bbox: [number, number, number, number] | null;
}

export interface ConvertResult {
  inputPath: string;
  outputPath: string;
  inputBytes: number;
  outputBytes: number;
  savedBytes: number;
  savedPercent: number;
  elapsedMs: number;
}

export function ttfToWoff2(input: ArrayBufferView | ArrayBuffer): Buffer;
export function resolveOutputPath(inputPath: string, outputPath?: string): string;
export function convertFile(inputPath: string, outputPath?: string): ConvertResult;
export function inspectFont(input: ArrayBufferView | ArrayBuffer): FontInfo;
export function renderGlyphSvg(input: ArrayBufferView | ArrayBuffer, ch: string): GlyphSvg;
export default ttfToWoff2;
