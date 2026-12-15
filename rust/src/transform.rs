#[inline]
fn align4(v: usize) -> usize {
    (v + 3) & !3
}

#[inline]
fn read_u16_be(data: &[u8], offset: usize) -> Result<u16, String> {
    let b = data
        .get(offset..offset + 2)
        .ok_or_else(|| "Unexpected end of glyph/table data".to_string())?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}

#[inline]
fn read_i16_be(data: &[u8], offset: usize) -> Result<i16, String> {
    let b = data
        .get(offset..offset + 2)
        .ok_or_else(|| "Unexpected end of glyph/table data".to_string())?;
    Ok(i16::from_be_bytes([b[0], b[1]]))
}

#[inline]
fn read_u32_be(data: &[u8], offset: usize) -> Result<u32, String> {
    let b = data
        .get(offset..offset + 4)
        .ok_or_else(|| "Unexpected end of table data".to_string())?;
    Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// 255UInt16 encoding per WOFF2 spec.
fn push_255_uint16(out: &mut Vec<u8>, value: u16) {
    if value < 253 {
        out.push(value as u8);
    } else if value < 506 {
        out.push(255);
        out.push((value - 253) as u8);
    } else if value < 762 {
        out.push(254);
        out.push((value - 506) as u8);
    } else {
        out.push(253);
        out.push((value >> 8) as u8);
        out.push((value & 0xFF) as u8);
    }
}

/// Encode `(dx, dy, on_curve)` using the WOFF2 coordinate triplet scheme.
#[inline]
fn encode_triplet(dx: i16, dy: i16, on_curve: bool) -> (u8, [u8; 4], usize) {
    let abs_x = dx.unsigned_abs();
    let abs_y = dy.unsigned_abs();
    let on_curve_bit: u8 = if on_curve { 0 } else { 128 };
    let x_sign: u8 = if dx < 0 { 0 } else { 1 };
    let y_sign: u8 = if dy < 0 { 0 } else { 1 };
    let xy_signs = x_sign + 2 * y_sign;

    if dx == 0 && abs_y < 1280 {
        let flag = on_curve_bit + ((abs_y & 0xF00) >> 7) as u8 + y_sign;
        return (flag, [(abs_y & 0xFF) as u8, 0, 0, 0], 1);
    }

    if dy == 0 && abs_x < 1280 {
        let flag = on_curve_bit + 10 + ((abs_x & 0xF00) >> 7) as u8 + x_sign;
        return (flag, [(abs_x & 0xFF) as u8, 0, 0, 0], 1);
    }

    if (1..65).contains(&abs_x) && (1..65).contains(&abs_y) {
        let flag = on_curve_bit
            + 20
            + (((abs_x - 1) & 0x30) as u8)
            + ((((abs_y - 1) & 0x30) >> 2) as u8)
            + xy_signs;
        let packed = ((((abs_x - 1) & 0xF) << 4) | ((abs_y - 1) & 0xF)) as u8;
        return (flag, [packed, 0, 0, 0], 1);
    }

    if (1..769).contains(&abs_x) && (1..769).contains(&abs_y) {
        let flag = on_curve_bit
            + 84
            + (12 * (((abs_x - 1) & 0x300) >> 8)) as u8
            + ((((abs_y - 1) & 0x300) >> 6) as u8)
            + xy_signs;
        return (
            flag,
            [((abs_x - 1) & 0xFF) as u8, ((abs_y - 1) & 0xFF) as u8, 0, 0],
            2,
        );
    }

    if abs_x < 4096 && abs_y < 4096 {
        let flag = on_curve_bit + 120 + xy_signs;
        return (
            flag,
            [
                (abs_x >> 4) as u8,
                (((abs_x & 0xF) << 4) | (abs_y >> 8)) as u8,
                (abs_y & 0xFF) as u8,
                0,
            ],
            3,
        );
    }

    let flag = on_curve_bit + 124 + xy_signs;
    (
        flag,
        [
            (abs_x >> 8) as u8,
            (abs_x & 0xFF) as u8,
            (abs_y >> 8) as u8,
            (abs_y & 0xFF) as u8,
        ],
        4,
    )
}

pub struct TransformResult {
    pub transformed_glyf: Vec<u8>,
    pub loca_orig_length: u32,
    pub upgraded_index_format: bool,
    pub num_glyphs: u16,
    pub x_mins: Vec<i16>,
}

struct Streams {
    n_contour: Vec<u8>,
    n_points: Vec<u8>,
    flag: Vec<u8>,
    glyph: Vec<u8>,
    composite: Vec<u8>,
    bbox_bitmap: Vec<u8>,
    bbox_stream: Vec<u8>,
    instruction: Vec<u8>,
    overlap_bitmap: Vec<u8>,
    has_overlap: bool,
    x_mins: Vec<i16>,
}

impl Streams {
    fn new(num_glyphs: u16, glyf_size: usize) -> Self {
        let bbox_bitmap_size = ((num_glyphs as usize + 31) >> 5) << 2;
        let overlap_bitmap_size = (num_glyphs as usize + 7) >> 3;
        Self {
            n_contour: Vec::with_capacity(num_glyphs as usize * 2),
            n_points: Vec::with_capacity(glyf_size / 4),
            flag: Vec::with_capacity(glyf_size / 2),
            glyph: Vec::with_capacity(glyf_size / 2),
            composite: Vec::with_capacity(glyf_size / 8),
            bbox_bitmap: vec![0u8; bbox_bitmap_size],
            bbox_stream: Vec::with_capacity(num_glyphs as usize),
            instruction: Vec::with_capacity(glyf_size / 4),
            overlap_bitmap: vec![0u8; overlap_bitmap_size],
            has_overlap: false,
            x_mins: Vec::with_capacity(num_glyphs as usize),
        }
    }

    fn set_bbox(&mut self, glyph_id: u16, x_min: i16, y_min: i16, x_max: i16, y_max: i16) {
        let idx = glyph_id as usize >> 3;
        let bit = 0x80 >> (glyph_id & 7);
        if let Some(byte) = self.bbox_bitmap.get_mut(idx) {
            *byte |= bit;
        }
        self.bbox_stream.extend_from_slice(&x_min.to_be_bytes());
        self.bbox_stream.extend_from_slice(&y_min.to_be_bytes());
        self.bbox_stream.extend_from_slice(&x_max.to_be_bytes());
        self.bbox_stream.extend_from_slice(&y_max.to_be_bytes());
    }

    fn set_overlap(&mut self, glyph_id: u16) {
        self.has_overlap = true;
        let idx = glyph_id as usize >> 3;
        let bit = 0x80 >> (glyph_id & 7);
        if let Some(byte) = self.overlap_bitmap.get_mut(idx) {
            *byte |= bit;
        }
    }

    fn push_empty(&mut self) {
        self.n_contour.extend_from_slice(&0i16.to_be_bytes());
        self.x_mins.push(0);
    }

    fn encode_simple(
        &mut self,
        glyph_id: u16,
        data: &[u8],
        num_contours: i16,
    ) -> Result<usize, String> {
        if data.len() < 10 {
            return Err("Simple glyph data too short".to_string());
        }
        if num_contours == 0 {
            self.push_empty();
            return Ok(0);
        }

        let x_min = read_i16_be(data, 2)?;
        let y_min = read_i16_be(data, 4)?;
        let x_max = read_i16_be(data, 6)?;
        let y_max = read_i16_be(data, 8)?;

        let nc = num_contours as usize;
        let mut pos = 10usize;
        let mut end_pts = Vec::with_capacity(nc);
        let mut prev_end: Option<u16> = None;
        for _ in 0..nc {
            let ep = read_u16_be(data, pos)?;
            if let Some(pe) = prev_end {
                if ep <= pe {
                    return Err("Invalid contour endPts ordering".to_string());
                }
            }
            prev_end = Some(ep);
            end_pts.push(ep);
            pos += 2;
        }

        let num_points = end_pts[nc - 1] as usize + 1;
        let instr_len = read_u16_be(data, pos)? as usize;
        pos += 2;
        if pos + instr_len > data.len() {
            return Err("Simple glyph instructions exceed bounds".to_string());
        }
        let instructions = &data[pos..pos + instr_len];
        pos += instr_len;

        let mut flags = Vec::with_capacity(num_points);
        while flags.len() < num_points {
            let flag = *data
                .get(pos)
                .ok_or_else(|| "Unexpected end of glyph flags".to_string())?;
            pos += 1;
            flags.push(flag);
            if flag & 0x08 != 0 {
                let repeat = *data
                    .get(pos)
                    .ok_or_else(|| "Unexpected end of repeat count".to_string())?
                    as usize;
                pos += 1;
                if flags.len() + repeat > num_points {
                    return Err("Repeat flag count exceeds number of points".to_string());
                }
                flags.resize(flags.len() + repeat, flag);
            }
        }

        if flags.first().is_some_and(|&f| f & 0x40 != 0) {
            self.set_overlap(glyph_id);
        }

        let mut xs = Vec::with_capacity(num_points);
        let mut acc_x: i16 = 0;
        for &flag in &flags {
            let delta = if flag & 0x02 != 0 {
                let v = i16::from(
                    *data
                        .get(pos)
                        .ok_or_else(|| "Unexpected end of x coordinates".to_string())?,
                );
                pos += 1;
                if flag & 0x10 != 0 { v } else { -v }
            } else if flag & 0x10 != 0 {
                0
            } else {
                let v = read_i16_be(data, pos)?;
                pos += 2;
                v
            };
            acc_x = acc_x.wrapping_add(delta);
            xs.push(acc_x);
        }

        let mut ys = Vec::with_capacity(num_points);
        let mut acc_y: i16 = 0;
        for &flag in &flags {
            let delta = if flag & 0x04 != 0 {
                let v = i16::from(
                    *data
                        .get(pos)
                        .ok_or_else(|| "Unexpected end of y coordinates".to_string())?,
                );
                pos += 1;
                if flag & 0x20 != 0 { v } else { -v }
            } else if flag & 0x20 != 0 {
                0
            } else {
                let v = read_i16_be(data, pos)?;
                pos += 2;
                v
            };
            acc_y = acc_y.wrapping_add(delta);
            ys.push(acc_y);
        }

        self.n_contour.extend_from_slice(&num_contours.to_be_bytes());
        let mut start_pt = 0u16;
        for &end_pt in &end_pts {
            let count = end_pt - start_pt + 1;
            push_255_uint16(&mut self.n_points, count);
            start_pt = end_pt + 1;
        }

        let mut prev_x: i16 = 0;
        let mut prev_y: i16 = 0;
        let mut calc_x_min = xs[0];
        let mut calc_y_min = ys[0];
        let mut calc_x_max = xs[0];
        let mut calc_y_max = ys[0];

        for i in 0..num_points {
            let x = xs[i];
            let y = ys[i];
            calc_x_min = calc_x_min.min(x);
            calc_y_min = calc_y_min.min(y);
            calc_x_max = calc_x_max.max(x);
            calc_y_max = calc_y_max.max(y);

            let dx = x.wrapping_sub(prev_x);
            let dy = y.wrapping_sub(prev_y);
            let on_curve = flags[i] & 0x01 != 0;
            let (t_flag, t_bytes, t_len) = encode_triplet(dx, dy, on_curve);
            self.flag.push(t_flag);
            self.glyph.extend_from_slice(&t_bytes[..t_len]);
            prev_x = x;
            prev_y = y;
        }

        push_255_uint16(&mut self.glyph, instr_len as u16);
        self.instruction.extend_from_slice(instructions);

        if x_min != calc_x_min || y_min != calc_y_min || x_max != calc_x_max || y_max != calc_y_max
        {
            self.set_bbox(glyph_id, x_min, y_min, x_max, y_max);
        }
        self.x_mins.push(x_min);

        Ok(align4(10 + 2 * nc + 2 + instr_len + 5 * num_points))
    }

    fn encode_composite(&mut self, glyph_id: u16, data: &[u8]) -> Result<usize, String> {
        if data.len() < 10 {
            return Err("Composite glyph data too short".to_string());
        }
        let num_contours = read_i16_be(data, 0)?;
        let x_min = read_i16_be(data, 2)?;
        let y_min = read_i16_be(data, 4)?;
        let x_max = read_i16_be(data, 6)?;
        let y_max = read_i16_be(data, 8)?;

        self.n_contour.extend_from_slice(&num_contours.to_be_bytes());

        let mut pos = 10usize;
        let mut have_instructions = false;
        loop {
            let flags = read_u16_be(data, pos)?;
            let args = if flags & 0x0001 != 0 { 4 } else { 2 };
            let xform = if flags & 0x0008 != 0 {
                2
            } else if flags & 0x0040 != 0 {
                4
            } else if flags & 0x0080 != 0 {
                8
            } else {
                0
            };
            let rec = 4 + args + xform;
            if flags & 0x0100 != 0 {
                have_instructions = true;
            }
            if pos + rec > data.len() {
                return Err("Composite glyph component exceeds bounds".to_string());
            }
            pos += rec;
            if flags & 0x0020 == 0 {
                break;
            }
        }

        self.composite.extend_from_slice(&data[10..pos]);
        let comp_bytes = pos - 10;
        let mut instr_len = 0usize;

        if have_instructions {
            instr_len = read_u16_be(data, pos)? as usize;
            let instr_start = pos + 2;
            let instr_end = instr_start + instr_len;
            if instr_end > data.len() {
                return Err("Composite glyph instructions exceed bounds".to_string());
            }
            push_255_uint16(&mut self.glyph, instr_len as u16);
            self.instruction
                .extend_from_slice(&data[instr_start..instr_end]);
        }

        self.set_bbox(glyph_id, x_min, y_min, x_max, y_max);
        self.x_mins.push(x_min);

        Ok(align4(
            10 + comp_bytes + if have_instructions { 2 + instr_len } else { 0 },
        ))
    }

    fn finish(self, num_glyphs: u16, index_format: u16) -> (Vec<u8>, Vec<i16>) {
        let option_flags: u16 = if self.has_overlap { 1 } else { 0 };
        let bbox_total = self.bbox_bitmap.len() + self.bbox_stream.len();
        let overlap_len = if self.has_overlap {
            self.overlap_bitmap.len()
        } else {
            0
        };

        let total_size = 36
            + self.n_contour.len()
            + self.n_points.len()
            + self.flag.len()
            + self.glyph.len()
            + self.composite.len()
            + bbox_total
            + self.instruction.len()
            + overlap_len;

        let mut out = Vec::with_capacity(total_size);
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&option_flags.to_be_bytes());
        out.extend_from_slice(&num_glyphs.to_be_bytes());
        out.extend_from_slice(&index_format.to_be_bytes());
        out.extend_from_slice(&(self.n_contour.len() as u32).to_be_bytes());
        out.extend_from_slice(&(self.n_points.len() as u32).to_be_bytes());
        out.extend_from_slice(&(self.flag.len() as u32).to_be_bytes());
        out.extend_from_slice(&(self.glyph.len() as u32).to_be_bytes());
        out.extend_from_slice(&(self.composite.len() as u32).to_be_bytes());
        out.extend_from_slice(&(bbox_total as u32).to_be_bytes());
        out.extend_from_slice(&(self.instruction.len() as u32).to_be_bytes());
        out.extend_from_slice(&self.n_contour);
        out.extend_from_slice(&self.n_points);
        out.extend_from_slice(&self.flag);
        out.extend_from_slice(&self.glyph);
        out.extend_from_slice(&self.composite);
        out.extend_from_slice(&self.bbox_bitmap);
        out.extend_from_slice(&self.bbox_stream);
        out.extend_from_slice(&self.instruction);
        if self.has_overlap {
            out.extend_from_slice(&self.overlap_bitmap);
        }
        (out, self.x_mins)
    }
}

/// Apply the WOFF2 `glyf`/`loca` geometric transform to a TrueType font.
pub fn transform_glyf_loca(
    glyf: &[u8],
    loca: &[u8],
    head: &[u8],
    maxp: &[u8],
) -> Result<TransformResult, String> {
    if maxp.len() < 6 {
        return Err("maxp table too short".to_string());
    }
    if head.len() < 52 {
        return Err("head table too short".to_string());
    }

    let num_glyphs = read_u16_be(maxp, 4)?;
    let orig_index_format = read_i16_be(head, 50)?;
    let short_loca = match orig_index_format {
        0 => true,
        1 => false,
        _ => return Err("Unsupported head.indexToLocFormat".to_string()),
    };

    let entry_size = if short_loca { 2 } else { 4 };
    let expected_loca_len = (num_glyphs as usize + 1) * entry_size;
    if loca.len() < expected_loca_len {
        return Err("loca table too short".to_string());
    }

    let read_loca_offset = |index: usize| -> Result<usize, String> {
        let off = index * entry_size;
        if short_loca {
            Ok(usize::from(read_u16_be(loca, off)?) * 2)
        } else {
            Ok(read_u32_be(loca, off)? as usize)
        }
    };

    let mut streams = Streams::new(num_glyphs, glyf.len());
    let mut reconstructed_glyf_bound = 0usize;
    let mut start = read_loca_offset(0)?;

    for glyph_id in 0..num_glyphs {
        let end = read_loca_offset(glyph_id as usize + 1)?;
        if start > end || end > glyf.len() {
            return Err("loca offsets out of bounds".to_string());
        }

        if start == end {
            streams.push_empty();
            start = end;
            continue;
        }

        let glyph_data = &glyf[start..end];
        if glyph_data.len() < 2 {
            streams.push_empty();
            start = end;
            continue;
        }

        let num_contours = read_i16_be(glyph_data, 0)?;
        let glyph_bound = if num_contours >= 0 {
            streams.encode_simple(glyph_id, glyph_data, num_contours)?
        } else {
            streams.encode_composite(glyph_id, glyph_data)?
        };
        reconstructed_glyf_bound += glyph_bound;
        start = end;
    }

    let upgraded_index_format = orig_index_format == 0 && reconstructed_glyf_bound > 131_070;
    let index_format: u16 = if upgraded_index_format {
        1
    } else {
        orig_index_format as u16
    };
    let loca_orig_length = (u32::from(num_glyphs) + 1) * if index_format == 0 { 2 } else { 4 };
    let (transformed_glyf, x_mins) = streams.finish(num_glyphs, index_format);

    Ok(TransformResult {
        transformed_glyf,
        loca_orig_length,
        upgraded_index_format,
        num_glyphs,
        x_mins,
    })
}

/// Apply the WOFF2 `hmtx` transform (spec §5.4): omit proportional/monospace LSBs
/// whenever they match the reconstructed `glyf` `xMin` values.
pub fn transform_hmtx(
    hmtx: &[u8],
    hhea: &[u8],
    num_glyphs: u16,
    x_mins: &[i16],
) -> Option<Vec<u8>> {
    if hhea.len() < 36 || x_mins.len() != num_glyphs as usize || num_glyphs == 0 {
        return None;
    }
    let num_hmetrics = u16::from_be_bytes([hhea[34], hhea[35]]);
    if num_hmetrics == 0 || num_hmetrics > num_glyphs {
        return None;
    }

    let nh = num_hmetrics as usize;
    let ng = num_glyphs as usize;
    let expected_len = 4 * nh + 2 * (ng - nh);
    if hmtx.len() < expected_len {
        return None;
    }

    let mut omit_prop = true;
    for i in 0..nh {
        let lsb = i16::from_be_bytes([hmtx[i * 4 + 2], hmtx[i * 4 + 3]]);
        if lsb != x_mins[i] {
            omit_prop = false;
            break;
        }
    }

    let mono_offset = nh * 4;
    let mut omit_mono = ng > nh;
    if omit_mono {
        for i in nh..ng {
            let off = mono_offset + (i - nh) * 2;
            let lsb = i16::from_be_bytes([hmtx[off], hmtx[off + 1]]);
            if lsb != x_mins[i] {
                omit_mono = false;
                break;
            }
        }
    }

    let flags: u8 = (if omit_prop { 1 } else { 0 }) | (if omit_mono { 2 } else { 0 });
    if flags == 0 {
        return None;
    }

    let out_len = 1
        + 2 * nh
        + if omit_prop { 0 } else { 2 * nh }
        + if omit_mono { 0 } else { 2 * (ng - nh) };
    if out_len >= hmtx.len() {
        return None;
    }

    let mut out = Vec::with_capacity(out_len);
    out.push(flags);
    for i in 0..nh {
        out.extend_from_slice(&hmtx[i * 4..i * 4 + 2]);
    }
    if !omit_prop {
        for i in 0..nh {
            out.extend_from_slice(&hmtx[i * 4 + 2..i * 4 + 4]);
        }
    }
    if !omit_mono && ng > nh {
        out.extend_from_slice(&hmtx[mono_offset..expected_len]);
    }

    Some(out)
}
