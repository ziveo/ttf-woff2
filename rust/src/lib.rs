use std::fmt::Write;

use ttf_parser::{name_id, Face, OutlineBuilder};
#[cfg(not(target_os = "wasi"))]
use wasm_bindgen::prelude::*;

pub mod transform;
pub mod woff2;

/// Variable font axis descriptor.
#[derive(Debug, Clone)]
pub struct VariationAxisInfo {
    pub tag: String,
    pub min_value: f32,
    pub default_value: f32,
    pub max_value: f32,
}

/// Parsed font metadata and metrics.
#[derive(Debug, Clone)]
pub struct FontInfo {
    pub family_name: String,
    pub subfamily_name: String,
    pub full_name: String,
    pub version: String,
    pub designer: Option<String>,
    pub license: Option<String>,
    pub copyright: Option<String>,
    pub format: String,
    pub file_size: usize,
    pub glyph_count: u16,
    pub units_per_em: u16,
    pub ascender: i16,
    pub descender: i16,
    pub line_gap: i16,
    pub weight: u16,
    pub is_italic: bool,
    pub is_bold: bool,
    pub is_monospaced: bool,
    pub is_variable: bool,
    pub variation_axes: Vec<VariationAxisInfo>,
}

/// Vector SVG outline and metrics for a single glyph.
#[derive(Debug, Clone)]
pub struct GlyphSvg {
    pub character: String,
    pub glyph_id: u16,
    pub svg_path: String,
    pub advance_width: u16,
    pub units_per_em: u16,
    pub ascender: i16,
    pub descender: i16,
    pub bbox: Option<[i16; 4]>,
}

struct SvgOutlineBuilder {
    path: String,
}

impl SvgOutlineBuilder {
    fn new() -> Self {
        Self {
            path: String::with_capacity(256),
        }
    }

    fn push_sep(&mut self) {
        if !self.path.is_empty() {
            self.path.push(' ');
        }
    }
}

impl OutlineBuilder for SvgOutlineBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.push_sep();
        self.path.push_str("M ");
        write_coord(&mut self.path, x);
        self.path.push(' ');
        write_coord(&mut self.path, -y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push_sep();
        self.path.push_str("L ");
        write_coord(&mut self.path, x);
        self.path.push(' ');
        write_coord(&mut self.path, -y);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.push_sep();
        self.path.push_str("Q ");
        write_coord(&mut self.path, x1);
        self.path.push(' ');
        write_coord(&mut self.path, -y1);
        self.path.push(' ');
        write_coord(&mut self.path, x);
        self.path.push(' ');
        write_coord(&mut self.path, -y);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.push_sep();
        self.path.push_str("C ");
        write_coord(&mut self.path, x1);
        self.path.push(' ');
        write_coord(&mut self.path, -y1);
        self.path.push(' ');
        write_coord(&mut self.path, x2);
        self.path.push(' ');
        write_coord(&mut self.path, -y2);
        self.path.push(' ');
        write_coord(&mut self.path, x);
        self.path.push(' ');
        write_coord(&mut self.path, -y);
    }

    fn close(&mut self) {
        self.push_sep();
        self.path.push('Z');
    }
}

fn write_coord(out: &mut String, val: f32) {
    if val.fract().abs() < 1e-4 {
        let _ = write!(out, "{}", val.round() as i32);
    } else {
        let _ = write!(out, "{val:.2}");
    }
}

fn detect_format(bytes: &[u8]) -> &'static str {
    if bytes.len() < 4 {
        return "Unknown";
    }
    match &bytes[0..4] {
        [0x00, 0x01, 0x00, 0x00] | b"true" => "TrueType (TTF)",
        b"OTTO" => "OpenType (CFF)",
        b"wOF2" => "WOFF2",
        b"wOFF" => "WOFF",
        _ => "Unknown",
    }
}

fn extract_name(face: &Face<'_>, target_id: u16) -> Option<String> {
    let mut fallback: Option<String> = None;
    for name in face.names() {
        if name.name_id == target_id {
            if let Some(s) = name.to_string() {
                let trimmed = s.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if name.is_unicode() {
                    return Some(trimmed.to_string());
                }
                if fallback.is_none() {
                    fallback = Some(trimmed.to_string());
                }
            }
        }
    }
    fallback
}

/// Pure-Rust font inspection helper.
pub fn inspect_font_internal(ttf_bytes: &[u8]) -> Result<FontInfo, String> {
    if ttf_bytes.is_empty() {
        return Err("Font data is empty".to_string());
    }

    let face =
        Face::parse(ttf_bytes, 0).map_err(|e| format!("Failed to parse font: {e:?}"))?;

    let family_name = extract_name(&face, name_id::TYPOGRAPHIC_FAMILY)
        .or_else(|| extract_name(&face, name_id::FAMILY))
        .unwrap_or_else(|| "Unknown Family".to_string());

    let subfamily_name = extract_name(&face, name_id::TYPOGRAPHIC_SUBFAMILY)
        .or_else(|| extract_name(&face, name_id::SUBFAMILY))
        .unwrap_or_else(|| "Regular".to_string());

    let full_name = extract_name(&face, name_id::FULL_NAME)
        .unwrap_or_else(|| format!("{family_name} {subfamily_name}"));

    let version = extract_name(&face, name_id::VERSION).unwrap_or_else(|| "1.0".to_string());
    let designer = extract_name(&face, name_id::DESIGNER);
    let license = extract_name(&face, name_id::LICENSE)
        .or_else(|| extract_name(&face, name_id::LICENSE_URL));
    let copyright = extract_name(&face, name_id::COPYRIGHT_NOTICE);

    let variation_axes = face
        .variation_axes()
        .into_iter()
        .map(|axis| VariationAxisInfo {
            tag: axis.tag.to_string(),
            min_value: axis.min_value,
            default_value: axis.def_value,
            max_value: axis.max_value,
        })
        .collect();

    Ok(FontInfo {
        family_name,
        subfamily_name,
        full_name,
        version,
        designer,
        license,
        copyright,
        format: detect_format(ttf_bytes).to_string(),
        file_size: ttf_bytes.len(),
        glyph_count: face.number_of_glyphs(),
        units_per_em: face.units_per_em(),
        ascender: face.ascender(),
        descender: face.descender(),
        line_gap: face.line_gap(),
        weight: face.weight().to_number(),
        is_italic: face.is_italic(),
        is_bold: face.is_bold(),
        is_monospaced: face.is_monospaced(),
        is_variable: face.is_variable(),
        variation_axes,
    })
}

/// Pure-Rust glyph SVG outline extraction helper.
pub fn render_glyph_svg_internal(ttf_bytes: &[u8], ch: &str) -> Result<GlyphSvg, String> {
    let c = ch
        .chars()
        .next()
        .ok_or_else(|| "Expected at least one character to inspect".to_string())?;

    let face =
        Face::parse(ttf_bytes, 0).map_err(|e| format!("Failed to parse font: {e:?}"))?;

    let gid = face
        .glyph_index(c)
        .ok_or_else(|| format!("Glyph not found in font for character '{c}'"))?;

    let mut builder = SvgOutlineBuilder::new();
    let rect = face.outline_glyph(gid, &mut builder);
    let bbox = rect.map(|r| [r.x_min, r.y_min, r.x_max, r.y_max]);
    let advance_width = face.glyph_hor_advance(gid).unwrap_or(0);

    Ok(GlyphSvg {
        character: c.to_string(),
        glyph_id: gid.0,
        svg_path: builder.path,
        advance_width,
        units_per_em: face.units_per_em(),
        ascender: face.ascender(),
        descender: face.descender(),
        bbox,
    })
}

/// Pure-Rust TTF/OTF to WOFF2 conversion helper.
pub fn convert_ttf_to_woff2_internal(
    ttf_bytes: &[u8],
    quality: Option<u8>,
) -> Result<Vec<u8>, String> {
    if ttf_bytes.is_empty() {
        return Err("Font data is empty".to_string());
    }
    if ttf_bytes.len() >= 4 && &ttf_bytes[0..4] == b"wOF2" {
        return Err("Input font is already in WOFF2 format".to_string());
    }

    woff2::encode_woff2(ttf_bytes, quality.unwrap_or(11).min(11))
}

#[cfg(not(target_os = "wasi"))]
fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(not(target_os = "wasi"))]
fn push_json_opt_str(out: &mut String, opt: &Option<String>) {
    match opt {
        Some(s) => push_json_str(out, s),
        None => out.push_str("null"),
    }
}

#[cfg(not(target_os = "wasi"))]
fn push_json_f32(out: &mut String, val: f32) {
    if val.is_finite() {
        let _ = write!(out, "{val}");
    } else {
        out.push_str("null");
    }
}

#[cfg(not(target_os = "wasi"))]
fn font_info_to_json(info: &FontInfo) -> String {
    let mut out = String::with_capacity(512);
    out.push('{');
    out.push_str("\"family_name\":");
    push_json_str(&mut out, &info.family_name);
    out.push_str(",\"subfamily_name\":");
    push_json_str(&mut out, &info.subfamily_name);
    out.push_str(",\"full_name\":");
    push_json_str(&mut out, &info.full_name);
    out.push_str(",\"version\":");
    push_json_str(&mut out, &info.version);
    out.push_str(",\"designer\":");
    push_json_opt_str(&mut out, &info.designer);
    out.push_str(",\"license\":");
    push_json_opt_str(&mut out, &info.license);
    out.push_str(",\"copyright\":");
    push_json_opt_str(&mut out, &info.copyright);
    out.push_str(",\"format\":");
    push_json_str(&mut out, &info.format);
    let _ = write!(
        &mut out,
        ",\"file_size\":{},\"glyph_count\":{},\"units_per_em\":{},\"ascender\":{},\"descender\":{},\"line_gap\":{},\"weight\":{},\"is_italic\":{},\"is_bold\":{},\"is_monospaced\":{},\"is_variable\":{},\"variation_axes\":[",
        info.file_size,
        info.glyph_count,
        info.units_per_em,
        info.ascender,
        info.descender,
        info.line_gap,
        info.weight,
        info.is_italic,
        info.is_bold,
        info.is_monospaced,
        info.is_variable
    );

    for (idx, axis) in info.variation_axes.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str("{\"tag\":");
        push_json_str(&mut out, &axis.tag);
        out.push_str(",\"min_value\":");
        push_json_f32(&mut out, axis.min_value);
        out.push_str(",\"default_value\":");
        push_json_f32(&mut out, axis.default_value);
        out.push_str(",\"max_value\":");
        push_json_f32(&mut out, axis.max_value);
        out.push('}');
    }
    out.push_str("]}");
    out
}

#[cfg(not(target_os = "wasi"))]
fn glyph_svg_to_json(glyph: &GlyphSvg) -> String {
    let mut out = String::with_capacity(glyph.svg_path.len() + 192);
    out.push('{');
    out.push_str("\"character\":");
    push_json_str(&mut out, &glyph.character);
    let _ = write!(&mut out, ",\"glyph_id\":{},\"svg_path\":", glyph.glyph_id);
    push_json_str(&mut out, &glyph.svg_path);
    let _ = write!(
        &mut out,
        ",\"advance_width\":{},\"units_per_em\":{},\"ascender\":{},\"descender\":{},\"bbox\":",
        glyph.advance_width, glyph.units_per_em, glyph.ascender, glyph.descender
    );
    match glyph.bbox {
        Some([a, b, c, d]) => {
            let _ = write!(&mut out, "[{a},{b},{c},{d}]");
        }
        None => out.push_str("null"),
    }
    out.push('}');
    out
}

/// Inspect TTF/OTF metadata, metrics, and variable font axes.
#[cfg(not(target_os = "wasi"))]
#[wasm_bindgen]
pub fn inspect_font(ttf_bytes: &[u8]) -> Result<JsValue, JsValue> {
    let info = inspect_font_internal(ttf_bytes).map_err(|e| JsValue::from_str(&e))?;
    let json = font_info_to_json(&info);
    js_sys::JSON::parse(&json)
}

/// Extract an SVG vector path and metrics for the first character of `ch`.
#[cfg(not(target_os = "wasi"))]
#[wasm_bindgen]
pub fn render_glyph_svg(ttf_bytes: &[u8], ch: &str) -> Result<JsValue, JsValue> {
    let glyph = render_glyph_svg_internal(ttf_bytes, ch).map_err(|e| JsValue::from_str(&e))?;
    let json = glyph_svg_to_json(&glyph);
    js_sys::JSON::parse(&json)
}

/// Convert TTF or OTF bytes to WOFF2 bytes (`Uint8Array` in JS).
#[cfg(not(target_os = "wasi"))]
#[wasm_bindgen]
pub fn convert_ttf_to_woff2(ttf_bytes: &[u8], quality: Option<u8>) -> Result<Vec<u8>, JsValue> {
    convert_ttf_to_woff2_internal(ttf_bytes, quality).map_err(|e| JsValue::from_str(&e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const SAMPLE_FILES: &[&str] = &[
        "../demo/samples/Lato-Regular.ttf",
        "../demo/samples/PlayfairDisplay-Variable.ttf",
        "../demo/samples/JetBrainsMono-Variable.ttf",
        "../demo/samples/Pacifico-Regular.ttf",
    ];

    fn load_sample(rel_path: &str) -> Vec<u8> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel_path);
        std::fs::read(&path).unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()))
    }

    #[test]
    fn inspects_renders_and_roundtrips_woff2_for_all_samples() {
        for rel_path in SAMPLE_FILES {
            let ttf = load_sample(rel_path);
            let orig_face = Face::parse(&ttf, 0).unwrap();
            let info = inspect_font_internal(&ttf)
                .unwrap_or_else(|e| panic!("inspect failed for {rel_path}: {e}"));

            let woff2 = convert_ttf_to_woff2_internal(&ttf, Some(11))
                .unwrap_or_else(|e| panic!("WOFF2 q=11 failed for {rel_path}: {e}"));
            assert!(woff2.starts_with(b"wOF2"), "{rel_path}: missing wOF2 header");
            assert!(
                woff2.len() < ttf.len(),
                "{rel_path}: expected woff2 ({}) < ttf ({})",
                woff2.len(),
                ttf.len()
            );

            // Round-trip decode with wuff to validate DSIG removal + glyf/loca + hmtx transforms.
            let decoded_ttf = wuff::decompress_woff2(&woff2).unwrap_or_else(|e| {
                panic!("wuff decompress_woff2 (q=11) failed for {rel_path}: {e:?}")
            });
            let rt_face = Face::parse(&decoded_ttf, 0).unwrap_or_else(|e| {
                panic!("roundtrip Face::parse failed for {rel_path}: {e:?}")
            });
            assert_eq!(rt_face.number_of_glyphs(), info.glyph_count);
            assert_eq!(rt_face.units_per_em(), info.units_per_em);

            // Verify hmtx advance widths and LSBs match across glyphs.
            for gid_num in 0..info.glyph_count {
                let gid = ttf_parser::GlyphId(gid_num);
                assert_eq!(
                    orig_face.glyph_hor_advance(gid),
                    rt_face.glyph_hor_advance(gid),
                    "{rel_path}: hor_advance mismatch at glyph {gid_num}"
                );
                assert_eq!(
                    orig_face.glyph_hor_side_bearing(gid),
                    rt_face.glyph_hor_side_bearing(gid),
                    "{rel_path}: lsb mismatch at glyph {gid_num}"
                );
            }

            for ch in ["A", "g", "0", "&"] {
                let orig_glyph = render_glyph_svg_internal(&ttf, ch).unwrap();
                let rt_glyph = render_glyph_svg_internal(&decoded_ttf, ch).unwrap();
                assert_eq!(orig_glyph.glyph_id, rt_glyph.glyph_id);
                assert_eq!(orig_glyph.advance_width, rt_glyph.advance_width);
                assert_eq!(orig_glyph.svg_path, rt_glyph.svg_path);
            }
        }
    }

    #[test]
    fn detects_variable_axes_on_variable_samples() {
        let playfair = load_sample("../demo/samples/PlayfairDisplay-Variable.ttf");
        let info = inspect_font_internal(&playfair).unwrap();
        assert!(info.is_variable);
        assert!(info.variation_axes.iter().any(|a| a.tag == "wght"));
    }

    #[test]
    fn rejects_invalid_and_empty_inputs() {
        assert!(inspect_font_internal(&[]).is_err());
        assert!(inspect_font_internal(b"not a font").is_err());
        assert!(render_glyph_svg_internal(b"not a font", "A").is_err());
        assert!(convert_ttf_to_woff2_internal(&[], Some(8)).is_err());
        assert!(convert_ttf_to_woff2_internal(b"wOF2dummy", Some(8)).is_err());
        assert!(convert_ttf_to_woff2_internal(b"invalid font bytes", Some(8)).is_err());
    }
}
