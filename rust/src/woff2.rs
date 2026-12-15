use mbrotli::{CompressionMode, Compressor, EncoderConfig, Quality};

use super::transform::{transform_glyf_loca, transform_hmtx};

const WOFF2_SIGNATURE: [u8; 4] = *b"wOF2";

const KNOWN_TAGS: [[u8; 4]; 63] = [
    *b"cmap", *b"head", *b"hhea", *b"hmtx", *b"maxp", *b"name", *b"OS/2", *b"post", *b"cvt ",
    *b"fpgm", *b"glyf", *b"loca", *b"prep", *b"CFF ", *b"VORG", *b"EBDT", *b"EBLC", *b"gasp",
    *b"hdmx", *b"kern", *b"LTSH", *b"PCLT", *b"VDMX", *b"vhea", *b"vmtx", *b"BASE", *b"GDEF",
    *b"GPOS", *b"GSUB", *b"EBSC", *b"JSTF", *b"MATH", *b"CBDT", *b"CBLC", *b"COLR", *b"CPAL",
    *b"SVG ", *b"sbix", *b"acnt", *b"avar", *b"bdat", *b"bloc", *b"bsln", *b"cvar", *b"fdsc",
    *b"feat", *b"fmtx", *b"fvar", *b"gvar", *b"hsty", *b"just", *b"lcar", *b"mort", *b"morx",
    *b"opbd", *b"prop", *b"trak", *b"Zapf", *b"Silf", *b"Glat", *b"Gloc", *b"Feat", *b"Sill",
];

#[derive(Clone, Copy)]
struct SfntTable {
    tag: [u8; 4],
    offset: u32,
    length: u32,
}

#[inline]
fn align4(value: u32) -> u32 {
    (value + 3) & !3
}

fn read_u16_be(data: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([data[offset], data[offset + 1]])
}

fn read_u32_be(data: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        data[offset],
        data[offset + 1],
        data[offset + 2],
        data[offset + 3],
    ])
}

fn push_uint_base128(out: &mut Vec<u8>, value: u32) {
    if value == 0 {
        out.push(0);
        return;
    }

    let mut buf = [0u8; 5];
    let mut len = 0usize;
    let mut v = value;
    while v > 0 {
        buf[len] = (v & 0x7F) as u8;
        v >>= 7;
        len += 1;
    }

    for i in (0..len).rev() {
        let mut byte = buf[i];
        if i > 0 {
            byte |= 0x80;
        }
        out.push(byte);
    }
}

/// Compress using Q11-only, no-static-dict `mbrotli` in `CompressionMode::Font`.
fn compress_brotli_font(data: &[u8]) -> Result<Vec<u8>, String> {
    let config = EncoderConfig::default()
        .with_mode(CompressionMode::Font)
        .with_quality(Quality::Q11);
    let mut compressor =
        Compressor::new(config).map_err(|e| format!("Brotli config error: {e}"))?;
    compressor
        .compress(data)
        .map_err(|e| format!("Brotli compression failed: {e}"))
}

/// Encode a TTF or OTF font into WOFF2 using WOFF2 `glyf`/`loca` + `hmtx` transforms,
/// `DSIG` stripping, and Q11-only `mbrotli` in `CompressionMode::Font`.
pub fn encode_woff2(ttf_bytes: &[u8], _quality: u8) -> Result<Vec<u8>, String> {
    if ttf_bytes.len() < 12 {
        return Err("Data too short for SFNT header".to_string());
    }

    let flavor: [u8; 4] = [ttf_bytes[0], ttf_bytes[1], ttf_bytes[2], ttf_bytes[3]];
    match &flavor {
        [0x00, 0x01, 0x00, 0x00] | b"true" | b"OTTO" => {}
        _ => {
            return Err(
                "Unsupported font format: expected TTF (0x00010000) or OTF (OTTO)".to_string(),
            )
        }
    }

    let num_input_tables = read_u16_be(ttf_bytes, 4);
    let table_dir_end = 12usize + (num_input_tables as usize) * 16;
    if ttf_bytes.len() < table_dir_end {
        return Err("Data too short for SFNT table directory".to_string());
    }

    let mut tables = Vec::with_capacity(num_input_tables as usize);
    for i in 0..(num_input_tables as usize) {
        let rec = 12 + i * 16;
        let tag = [
            ttf_bytes[rec],
            ttf_bytes[rec + 1],
            ttf_bytes[rec + 2],
            ttf_bytes[rec + 3],
        ];
        let offset = read_u32_be(ttf_bytes, rec + 8);
        let length = read_u32_be(ttf_bytes, rec + 12);
        let end = offset
            .checked_add(length)
            .ok_or_else(|| "Table offset overflow".to_string())?;
        if (end as usize) > ttf_bytes.len() {
            return Err("Table extends beyond data bounds".to_string());
        }
        // Per WOFF2 spec §5, DSIG is invalidated by reconstruction and stripped by reference encoders.
        if &tag == b"DSIG" {
            continue;
        }
        tables.push(SfntTable {
            tag,
            offset,
            length,
        });
    }

    if tables.is_empty() {
        return Err("Font contains no encodable tables".to_string());
    }

    tables.sort_by_key(|t| t.tag);

    // WOFF2 spec requires `loca` to immediately follow `glyf` in the table directory.
    if let Some(glyf_pos) = tables.iter().position(|t| &t.tag == b"glyf") {
        if let Some(loca_pos) = tables.iter().position(|t| &t.tag == b"loca") {
            if loca_pos != glyf_pos + 1 {
                let loca = tables.remove(loca_pos);
                let new_glyf_pos = tables.iter().position(|t| &t.tag == b"glyf").unwrap();
                tables.insert(new_glyf_pos + 1, loca);
            }
        }
    }

    let find_slice = |tag: &[u8; 4]| -> Option<&[u8]> {
        tables.iter().find(|t| &t.tag == tag).map(|t| {
            let s = t.offset as usize;
            &ttf_bytes[s..s + t.length as usize]
        })
    };

    let (major_version, minor_version) = find_slice(b"head")
        .and_then(|head| {
            let slice = head.get(4..8)?;
            Some((
                u16::from_be_bytes([slice[0], slice[1]]),
                u16::from_be_bytes([slice[2], slice[3]]),
            ))
        })
        .unwrap_or((0, 0));

    let transformed = match (
        find_slice(b"glyf"),
        find_slice(b"loca"),
        find_slice(b"head"),
        find_slice(b"maxp"),
    ) {
        (Some(glyf), Some(loca), Some(head), Some(maxp)) => {
            transform_glyf_loca(glyf, loca, head, maxp).ok()
        }
        _ => None,
    };

    let transformed_hmtx = match (&transformed, find_slice(b"hmtx"), find_slice(b"hhea")) {
        (Some(tr), Some(hmtx), Some(hhea)) => {
            transform_hmtx(hmtx, hhea, tr.num_glyphs, &tr.x_mins)
        }
        _ => None,
    };

    let mut directory = Vec::with_capacity(tables.len() * 6);
    let mut total_uncompressed = 0usize;
    let mut total_sfnt_size = 12u32 + 16u32 * (tables.len() as u32);

    for t in &tables {
        let is_glyf = &t.tag == b"glyf";
        let is_loca = &t.tag == b"loca";
        let is_hmtx = &t.tag == b"hmtx";

        let (transform_version, orig_length, transform_length, payload_len) =
            if let Some(ref tr) = transformed {
                if is_glyf {
                    let tlen = u32::try_from(tr.transformed_glyf.len())
                        .map_err(|_| "Transformed glyf exceeds 4 GiB".to_string())?;
                    (0u8, t.length, Some(tlen), tr.transformed_glyf.len())
                } else if is_loca {
                    (0u8, tr.loca_orig_length, Some(0u32), 0usize)
                } else if is_hmtx {
                    if let Some(ref thmtx) = transformed_hmtx {
                        let tlen = u32::try_from(thmtx.len())
                            .map_err(|_| "Transformed hmtx exceeds 4 GiB".to_string())?;
                        (1u8, t.length, Some(tlen), thmtx.len())
                    } else {
                        (0u8, t.length, None, t.length as usize)
                    }
                } else {
                    (0u8, t.length, None, t.length as usize)
                }
            } else {
                let tv = if is_glyf || is_loca { 3u8 } else { 0u8 };
                (tv, t.length, None, t.length as usize)
            };

        match KNOWN_TAGS.iter().position(|known| known == &t.tag) {
            Some(idx) => directory.push((idx as u8) | (transform_version << 6)),
            None => {
                directory.push(63u8 | (transform_version << 6));
                directory.extend_from_slice(&t.tag);
            }
        }
        push_uint_base128(&mut directory, orig_length);
        if let Some(tlen) = transform_length {
            push_uint_base128(&mut directory, tlen);
        }

        total_uncompressed += payload_len;
        total_sfnt_size = total_sfnt_size
            .checked_add(align4(orig_length))
            .ok_or_else(|| "Total SFNT size overflow".to_string())?;
    }

    let mut uncompressed_data = Vec::with_capacity(total_uncompressed);
    for t in &tables {
        if let Some(ref tr) = transformed {
            if &t.tag == b"glyf" {
                uncompressed_data.extend_from_slice(&tr.transformed_glyf);
                continue;
            }
            if &t.tag == b"loca" {
                continue;
            }
            if &t.tag == b"hmtx" {
                if let Some(ref thmtx) = transformed_hmtx {
                    uncompressed_data.extend_from_slice(thmtx);
                    continue;
                }
            }
            if &t.tag == b"head" && tr.upgraded_index_format {
                let start = t.offset as usize;
                let mut head_copy = ttf_bytes[start..start + t.length as usize].to_vec();
                if head_copy.len() >= 52 {
                    head_copy[50..52].copy_from_slice(&1u16.to_be_bytes());
                }
                uncompressed_data.extend_from_slice(&head_copy);
                continue;
            }
        }
        let start = t.offset as usize;
        let end = start + t.length as usize;
        uncompressed_data.extend_from_slice(&ttf_bytes[start..end]);
    }

    let compressed = compress_brotli_font(&uncompressed_data)?;

    let compressed_len_u32 = u32::try_from(compressed.len())
        .map_err(|_| "Compressed font exceeds 4 GiB".to_string())?;
    let unpadded_length = 48u32 + (directory.len() as u32) + compressed_len_u32;
    let total_length = align4(unpadded_length);

    let mut out = Vec::with_capacity(total_length as usize);
    out.extend_from_slice(&WOFF2_SIGNATURE);
    out.extend_from_slice(&flavor);
    out.extend_from_slice(&total_length.to_be_bytes());
    out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes()); // reserved
    out.extend_from_slice(&total_sfnt_size.to_be_bytes());
    out.extend_from_slice(&compressed_len_u32.to_be_bytes());
    out.extend_from_slice(&major_version.to_be_bytes());
    out.extend_from_slice(&minor_version.to_be_bytes());
    out.extend_from_slice(&[0u8; 20]); // meta_offset..priv_length
    out.extend_from_slice(&directory);
    out.extend_from_slice(&compressed);
    out.resize(total_length as usize, 0u8);

    Ok(out)
}
