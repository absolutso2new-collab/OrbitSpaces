//! Zero-dependency pure-Rust color-badged Windows `.ico` generator for Space shortcuts.
//!
//! Reads the 32-bpp BGRA DIB frames directly from Antigravity 2.0's unpacked
//! `resources\app.asar.unpacked\icon.ico`, composites an anti-aliased Space color badge
//! (plus a bilinearly upscaled `256x256` frame), and writes `<space>\space-<theme>.ico`
//! so Windows Explorer's path-keyed `IconCache.db` refreshes immediately on tint changes.

use std::fs;
use std::path::{Path, PathBuf};

use crate::CoGravityError;

#[derive(Debug, Clone)]
struct RgbaFrame {
    width: u32,
    height: u32,
    /// Top-down tightly packed RGBA pixels (`width * height * 4`).
    data: Vec<u8>,
}

fn sanitize_theme_slug(theme_id: &str) -> String {
    let cleaned: String = theme_id
        .trim()
        .chars()
        .map(|c| {
            let lower = c.to_ascii_lowercase();
            if lower.is_ascii_lowercase() || lower.is_ascii_digit() || lower == '-' || lower == '_'
            {
                lower
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() {
        "indigo".to_string()
    } else {
        trimmed.to_string()
    }
}

fn parse_hex_rgb(hex: &str) -> (u8, u8, u8) {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        ) {
            return (r, g, b);
        }
    }
    (0x63, 0x66, 0xf1)
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_i32_le(bytes: &[u8], offset: usize) -> Option<i32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn parse_32bpp_dib(dib: &[u8]) -> Option<RgbaFrame> {
    if dib.len() < 40 {
        return None;
    }
    let bi_size = read_u32_le(dib, 0)?;
    if bi_size != 40 {
        return None;
    }
    let bi_width = read_i32_le(dib, 4)?;
    let bi_height = read_i32_le(dib, 8)?;
    let bi_planes = read_u16_le(dib, 12)?;
    let bi_bit_count = read_u16_le(dib, 14)?;
    let bi_compression = read_u32_le(dib, 16)?;

    if bi_planes != 1 || bi_bit_count != 32 || bi_compression != 0 {
        return None;
    }
    if !(16..=256).contains(&bi_width) {
        return None;
    }

    let width = bi_width as u32;
    let abs_height = bi_height.unsigned_abs();
    let height = if abs_height == width * 2 || abs_height == width {
        width
    } else {
        return None;
    };
    let top_down = bi_height < 0;

    let xor_len = (width as usize) * (height as usize) * 4;
    let xor_bytes = dib.get(40..40 + xor_len)?;

    let mut rgba = vec![0u8; xor_len];
    let mut has_non_zero_alpha = false;
    for src_y in 0..(height as usize) {
        let dst_y = if top_down {
            src_y
        } else {
            (height as usize) - 1 - src_y
        };
        for x in 0..(width as usize) {
            let s_idx = (src_y * (width as usize) + x) * 4;
            let d_idx = (dst_y * (width as usize) + x) * 4;
            let b = xor_bytes[s_idx];
            let g = xor_bytes[s_idx + 1];
            let r = xor_bytes[s_idx + 2];
            let a = xor_bytes[s_idx + 3];
            if a != 0 {
                has_non_zero_alpha = true;
            }
            rgba[d_idx] = r;
            rgba[d_idx + 1] = g;
            rgba[d_idx + 2] = b;
            rgba[d_idx + 3] = a;
        }
    }

    // If a 32-bpp DIB uses a legacy 0-alpha channel with a 1-bpp AND mask, apply the mask.
    if !has_non_zero_alpha {
        let and_stride = (width as usize).div_ceil(32) * 4;
        let and_len = and_stride * (height as usize);
        if let Some(and_bytes) = dib.get(40 + xor_len..40 + xor_len + and_len) {
            for src_y in 0..(height as usize) {
                let dst_y = if top_down {
                    src_y
                } else {
                    (height as usize) - 1 - src_y
                };
                for x in 0..(width as usize) {
                    let mask_byte = and_bytes[src_y * and_stride + (x / 8)];
                    let mask_bit = (mask_byte >> (7 - (x % 8))) & 1;
                    let d_idx = (dst_y * (width as usize) + x) * 4;
                    rgba[d_idx + 3] = if mask_bit == 1 { 0 } else { 255 };
                }
            }
        }
    }

    Some(RgbaFrame {
        width,
        height,
        data: rgba,
    })
}

fn load_dib_frames_from_ico(ico_path: &Path) -> Vec<RgbaFrame> {
    let Ok(bytes) = fs::read(ico_path) else {
        return Vec::new();
    };
    if bytes.len() < 6 {
        return Vec::new();
    }
    let reserved = read_u16_le(&bytes, 0).unwrap_or(1);
    let ico_type = read_u16_le(&bytes, 2).unwrap_or(0);
    let count = read_u16_le(&bytes, 4).unwrap_or(0) as usize;
    if reserved != 0 || ico_type != 1 || count == 0 {
        return Vec::new();
    }

    let mut frames = Vec::new();
    for i in 0..count {
        let dir_off = 6 + i * 16;
        if dir_off + 16 > bytes.len() {
            break;
        }
        let img_len = read_u32_le(&bytes, dir_off + 8).unwrap_or(0) as usize;
        let img_off = read_u32_le(&bytes, dir_off + 12).unwrap_or(0) as usize;
        let Some(entry_bytes) = bytes.get(img_off..img_off.saturating_add(img_len)) else {
            continue;
        };
        if let Some(frame) = parse_32bpp_dib(entry_bytes) {
            if !frames.iter().any(|f: &RgbaFrame| f.width == frame.width) {
                frames.push(frame);
            }
        }
    }
    frames
}

fn resize_bilinear(src: &RgbaFrame, target_size: u32) -> RgbaFrame {
    let mut out = vec![0u8; (target_size as usize) * (target_size as usize) * 4];
    let sw = src.width as f32;
    let sh = src.height as f32;
    let tw = target_size as f32;

    for y in 0..target_size {
        let sy = ((y as f32 + 0.5) * sh / tw) - 0.5;
        let y0 = sy.floor().clamp(0.0, sh - 1.0) as u32;
        let y1 = (y0 + 1).min(src.height - 1);
        let fy = (sy - y0 as f32).clamp(0.0, 1.0);

        for x in 0..target_size {
            let sx = ((x as f32 + 0.5) * sw / tw) - 0.5;
            let x0 = sx.floor().clamp(0.0, sw - 1.0) as u32;
            let x1 = (x0 + 1).min(src.width - 1);
            let fx = (sx - x0 as f32).clamp(0.0, 1.0);

            let i00 = ((y0 * src.width + x0) * 4) as usize;
            let i10 = ((y0 * src.width + x1) * 4) as usize;
            let i01 = ((y1 * src.width + x0) * 4) as usize;
            let i11 = ((y1 * src.width + x1) * 4) as usize;
            let dst = ((y * target_size + x) * 4) as usize;

            let a00 = f32::from(src.data[i00 + 3]) / 255.0;
            let a10 = f32::from(src.data[i10 + 3]) / 255.0;
            let a01 = f32::from(src.data[i01 + 3]) / 255.0;
            let a11 = f32::from(src.data[i11 + 3]) / 255.0;
            let a_top = a00 * (1.0 - fx) + a10 * fx;
            let a_bot = a01 * (1.0 - fx) + a11 * fx;
            let out_a = (a_top * (1.0 - fy) + a_bot * fy).clamp(0.0, 1.0);

            if out_a <= 0.0001 {
                out[dst] = 0;
                out[dst + 1] = 0;
                out[dst + 2] = 0;
                out[dst + 3] = 0;
            } else {
                // Premultiplied-alpha bilinear filtering eliminates dark edge fringes on upscaled icons.
                for c in 0..3 {
                    let p00 = f32::from(src.data[i00 + c]) * a00;
                    let p10 = f32::from(src.data[i10 + c]) * a10;
                    let p01 = f32::from(src.data[i01 + c]) * a01;
                    let p11 = f32::from(src.data[i11 + c]) * a11;
                    let top = p00 * (1.0 - fx) + p10 * fx;
                    let bot = p01 * (1.0 - fx) + p11 * fx;
                    let premul = top * (1.0 - fy) + bot * fy;
                    out[dst + c] = (premul / out_a).round().clamp(0.0, 255.0) as u8;
                }
                out[dst + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    RgbaFrame {
        width: target_size,
        height: target_size,
        data: out,
    }
}

fn composite_over(dst: &mut [u8], src_r: f32, src_g: f32, src_b: f32, src_a: f32) {
    if src_a <= 0.0 {
        return;
    }
    let dst_a = f32::from(dst[3]) / 255.0;
    let out_a = src_a + dst_a * (1.0 - src_a);
    if out_a <= 0.0001 {
        dst[0] = 0;
        dst[1] = 0;
        dst[2] = 0;
        dst[3] = 0;
        return;
    }
    let blend = |s: f32, d: u8| -> u8 {
        let num = s * src_a + (f32::from(d) / 255.0) * dst_a * (1.0 - src_a);
        ((num / out_a) * 255.0).round().clamp(0.0, 255.0) as u8
    };
    dst[0] = blend(src_r, dst[0]);
    dst[1] = blend(src_g, dst[1]);
    dst[2] = blend(src_b, dst[2]);
    dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

fn render_fallback_base_frame(size: u32, accent: (u8, u8, u8)) -> RgbaFrame {
    let mut data = vec![0u8; (size as usize) * (size as usize) * 4];
    let s = size as f32;
    let margin = s * 0.06;
    let radius = s * 0.24;
    let half = (s * 0.5) - margin;
    let center = s * 0.5;
    let orb_r = s * 0.25;
    let ar = f32::from(accent.0) / 255.0;
    let ag = f32::from(accent.1) / 255.0;
    let ab = f32::from(accent.2) / 255.0;

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = (px - center).abs() - (half - radius);
            let dy = (py - center).abs() - (half - radius);
            let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
            let inside = dx.max(dy).min(0.0);
            let sdf = outside + inside - radius;
            let tile_cov = (0.5 - sdf).clamp(0.0, 1.0);
            if tile_cov <= 0.0 {
                continue;
            }

            let idx = ((y * size + x) * 4) as usize;
            let grad = (py / s).clamp(0.0, 1.0);
            let bg_r = 0.055 + 0.025 * (1.0 - grad);
            let bg_g = 0.065 + 0.03 * (1.0 - grad);
            let bg_b = 0.105 + 0.045 * (1.0 - grad);
            composite_over(&mut data[idx..idx + 4], bg_r, bg_g, bg_b, tile_cov);

            // Subtle border stroke
            let rim = (1.0 - (sdf + 0.7).abs()).clamp(0.0, 1.0) * tile_cov * 0.26;
            if rim > 0.0 {
                composite_over(&mut data[idx..idx + 4], 1.0, 1.0, 1.0, rim);
            }

            // Inner glowing planet mark tinted softly with Space accent
            let odx = px - (s * 0.44);
            let ody = py - (s * 0.44);
            let odist = (odx * odx + ody * ody).sqrt();
            let orb_cov = (orb_r - odist + 0.5).clamp(0.0, 1.0);
            if orb_cov > 0.0 {
                let spec = (1.0 - (((px - s * 0.36).powi(2) + (py - s * 0.36).powi(2)).sqrt() / (orb_r * 1.4)))
                    .clamp(0.0, 1.0);
                let r = (ar + (1.0 - ar) * spec * 0.42).clamp(0.0, 1.0);
                let g = (ag + (1.0 - ag) * spec * 0.42).clamp(0.0, 1.0);
                let b = (ab + (1.0 - ab) * spec * 0.42).clamp(0.0, 1.0);
                composite_over(&mut data[idx..idx + 4], r, g, b, orb_cov);
            }
        }
    }

    RgbaFrame {
        width: size,
        height: size,
        data,
    }
}

/// Stamps a crisp dark-rimmed accent-color orb in the bottom-right corner of the icon
/// so each Space shortcut on the Windows Desktop and Start Menu is visually distinct.
fn stamp_color_badge(frame: &mut RgbaFrame, accent: (u8, u8, u8)) {
    let s = frame.width as f32;
    let cx = s * 0.74;
    let cy = s * 0.74;
    let r_outer = (s * 0.24).max(3.6);
    let r_inner = (s * 0.175).max(2.3);
    let hx = cx - r_inner * 0.34;
    let hy = cy - r_inner * 0.34;

    let ar = f32::from(accent.0) / 255.0;
    let ag = f32::from(accent.1) / 255.0;
    let ab = f32::from(accent.2) / 255.0;

    let min_x = (cx - r_outer - 2.0).floor().max(0.0) as u32;
    let max_x = (cx + r_outer + 2.0).ceil().min(s) as u32;
    let min_y = (cy - r_outer - 2.0).floor().max(0.0) as u32;
    let max_y = (cy + r_outer + 2.0).ceil().min(s) as u32;

    for y in min_y..max_y {
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dist = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            let outer_cov = (r_outer - dist + 0.5).clamp(0.0, 1.0);
            if outer_cov <= 0.0 {
                continue;
            }
            let idx = ((y * frame.width + x) * 4) as usize;
            composite_over(
                &mut frame.data[idx..idx + 4],
                0.027,
                0.035,
                0.055,
                outer_cov * 0.96,
            );

            let inner_cov = (r_inner - dist + 0.5).clamp(0.0, 1.0);
            if inner_cov > 0.0 {
                let hdist = ((px - hx).powi(2) + (py - hy).powi(2)).sqrt();
                let spec = (1.0 - (hdist / (r_inner * 1.45))).clamp(0.0, 1.0);
                let r = (ar + (1.0 - ar) * spec * 0.32).clamp(0.0, 1.0);
                let g = (ag + (1.0 - ag) * spec * 0.32).clamp(0.0, 1.0);
                let b = (ab + (1.0 - ab) * spec * 0.32).clamp(0.0, 1.0);
                composite_over(&mut frame.data[idx..idx + 4], r, g, b, inner_cov);
            }
        }
    }
}

fn encode_32bpp_dib(frame: &RgbaFrame) -> Vec<u8> {
    let w = frame.width as usize;
    let h = frame.height as usize;
    let xor_len = w * h * 4;
    let and_stride = w.div_ceil(32) * 4;
    let and_len = and_stride * h;
    let mut out = Vec::with_capacity(40 + xor_len + and_len);

    // 40-byte BITMAPINFOHEADER
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(frame.width as i32).to_le_bytes());
    out.extend_from_slice(&((frame.height * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&((xor_len + and_len) as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);

    // Bottom-up BGRA XOR bitmap
    for row in (0..h).rev() {
        for x in 0..w {
            let idx = (row * w + x) * 4;
            out.push(frame.data[idx + 2]);
            out.push(frame.data[idx + 1]);
            out.push(frame.data[idx]);
            out.push(frame.data[idx + 3]);
        }
    }

    // Bottom-up 1-bpp AND mask (32-bit aligned rows; 1 = transparent)
    for row in (0..h).rev() {
        let mut mask_row = vec![0u8; and_stride];
        for x in 0..w {
            let alpha = frame.data[(row * w + x) * 4 + 3];
            if alpha < 16 {
                mask_row[x / 8] |= 1u8 << (7 - (x % 8));
            }
        }
        out.extend_from_slice(&mask_row);
    }

    out
}

fn encode_ico(frames: &[RgbaFrame]) -> Vec<u8> {
    let dibs: Vec<Vec<u8>> = frames.iter().map(encode_32bpp_dib).collect();
    let header_size = 6 + frames.len() * 16;
    let total_size = header_size + dibs.iter().map(Vec::len).sum::<usize>();
    let mut out = Vec::with_capacity(total_size);

    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = header_size as u32;
    for (frame, dib) in frames.iter().zip(dibs.iter()) {
        let w_byte = if frame.width >= 256 {
            0u8
        } else {
            frame.width as u8
        };
        let h_byte = if frame.height >= 256 {
            0u8
        } else {
            frame.height as u8
        };
        out.push(w_byte);
        out.push(h_byte);
        out.push(0u8);
        out.push(0u8);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(dib.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset = offset.saturating_add(dib.len() as u32);
    }

    for dib in dibs {
        out.extend_from_slice(&dib);
    }
    out
}

/// Generates a color-badged Windows `.ico` file for a Space at `<space_root>/space-<theme_id>.ico`.
/// Reads Antigravity 2.0's unpacked `resources/app.asar.unpacked/icon.ico` DIB frames when present
/// (falling back to a clean procedural Space orb icon) and cleans stale `space-*.ico` siblings so
/// Windows Explorer refreshes Desktop and Start Menu icons immediately when a Space changes tint.
pub fn generate_space_icon(
    space_root: &Path,
    theme_id: &str,
    badge_hex: &str,
    antigravity_exe: &Path,
) -> Result<PathBuf, CoGravityError> {
    fs::create_dir_all(space_root)?;
    let slug = sanitize_theme_slug(theme_id);
    let target_name = format!("space-{slug}.ico");
    let target_path = space_root.join(&target_name);

    let accent = parse_hex_rgb(badge_hex);
    let unpacked_ico = antigravity_exe
        .parent()
        .map(|dir| dir.join("resources").join("app.asar.unpacked").join("icon.ico"));

    let mut frames = unpacked_ico
        .as_deref()
        .map(load_dib_frames_from_ico)
        .unwrap_or_default();

    if frames.is_empty() {
        frames = [256u32, 128, 64, 48, 32, 16]
            .into_iter()
            .map(|sz| render_fallback_base_frame(sz, accent))
            .collect();
    } else if !frames.iter().any(|f| f.width == 256) {
        if let Some(largest) = frames.iter().max_by_key(|f| f.width).cloned() {
            frames.push(resize_bilinear(&largest, 256));
        }
    }

    frames.sort_by_key(|a| std::cmp::Reverse(a.width));
    for frame in &mut frames {
        stamp_color_badge(frame, accent);
    }

    let encoded = encode_ico(&frames);
    crate::atomic_write_bytes(&target_path, &encoded)?;

    // Clean older space-*.ico variants only after the new icon is safely persisted so
    // theme changes defeat Windows Explorer IconCache.db without leaving zero icons on failure.
    if let Ok(entries) = fs::read_dir(space_root) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with("space-")
                && name_str.ends_with(".ico")
                && name_str != target_name
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    Ok(target_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_badged_ico_from_source_dibs_and_replaces_stale_theme_icons() {
        let base = std::env::temp_dir().join(format!("cogravity_icon_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let install_dir = base.join("antigravity");
        let unpacked_dir = install_dir.join("resources").join("app.asar.unpacked");
        let space_root = base.join("space-a");
        fs::create_dir_all(&unpacked_dir).expect("create unpacked dir");
        fs::create_dir_all(&space_root).expect("create space root");

        let fake_exe = install_dir.join("Antigravity.exe");
        fs::write(&fake_exe, b"exe").expect("write fake exe");

        // Build a valid multi-frame 32-bpp DIB source icon (128x128 + 32x32).
        let src_frames = vec![
            RgbaFrame {
                width: 128,
                height: 128,
                data: vec![30u8; 128 * 128 * 4],
            },
            RgbaFrame {
                width: 32,
                height: 32,
                data: vec![30u8; 32 * 32 * 4],
            },
        ];
        fs::write(unpacked_dir.join("icon.ico"), encode_ico(&src_frames))
            .expect("write synthetic source icon");

        let indigo_path =
            generate_space_icon(&space_root, "indigo", "#6366f1", &fake_exe).expect("indigo ico");
        assert!(indigo_path.ends_with("space-indigo.ico"));
        let indigo_bytes = fs::read(&indigo_path).expect("read indigo ico");
        assert_eq!(&indigo_bytes[0..4], &[0, 0, 1, 0]);
        // Expect 3 frames: upscaled 256x256 + 128x128 + 32x32
        assert_eq!(u16::from_le_bytes([indigo_bytes[4], indigo_bytes[5]]), 3);

        // Parse back and confirm the bottom-right badge pixel is opaque & tinted.
        let reloaded = load_dib_frames_from_ico(&indigo_path);
        assert_eq!(reloaded.len(), 3);
        let f32_frame = reloaded.iter().find(|f| f.width == 32).expect("32px frame");
        let bx = (32.0 * 0.74) as usize;
        let by = (32.0 * 0.74) as usize;
        let p = &f32_frame.data[(by * 32 + bx) * 4..((by * 32 + bx) * 4) + 4];
        assert_eq!(p[3], 255);
        assert!(p[2] > p[0], "expected indigo blue channel to dominate red");

        // Switch theme to emerald and confirm stale space-indigo.ico is removed.
        let emerald_path = generate_space_icon(&space_root, "emerald", "#10b981", &fake_exe)
            .expect("emerald ico");
        assert!(emerald_path.ends_with("space-emerald.ico"));
        assert!(emerald_path.is_file());
        assert!(!indigo_path.exists());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn falls_back_to_procedural_ico_when_unpacked_icon_missing() {
        let base = std::env::temp_dir().join(format!("cogravity_icon_fb_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let space_root = base.join("space-fb");
        let missing_exe = base.join("missing").join("Antigravity.exe");

        let out = generate_space_icon(&space_root, "amber", "#f59e0b", &missing_exe)
            .expect("fallback ico");
        let bytes = fs::read(&out).expect("read fallback ico");
        assert_eq!(&bytes[0..4], &[0, 0, 1, 0]);
        assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 6);

        let _ = fs::remove_dir_all(&base);
    }
}
