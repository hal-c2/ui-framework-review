//! Qt Bridge has no image provider, so the round avatar the Qt entry paints
//! in a QQuickImageProvider is made here: the fixture's square PNG, scaled by
//! area averaging, cut round with an antialiased edge, and handed to QML as a
//! data: URL.

use base64::Engine;
use std::path::Path;

fn decode(path: &Path) -> Option<(Vec<[f32; 4]>, usize, usize)> {
    let mut reader = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?)).read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width as usize, info.height as usize);
    let ch = info.color_type.samples();
    if info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let px = (0..w * h)
        .map(|i| {
            let p = &buf[i * ch..i * ch + ch];
            match ch {
                1 => [p[0] as f32, p[0] as f32, p[0] as f32, 255.0],
                2 => [p[0] as f32, p[0] as f32, p[0] as f32, p[1] as f32],
                3 => [p[0] as f32, p[1] as f32, p[2] as f32, 255.0],
                _ => [p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32],
            }
        })
        .collect();
    Some((px, w, h))
}

/// The PNG at `path` as a `px`×`px` circle, or None if it cannot be read.
pub fn round(path: &Path, px: usize) -> Option<String> {
    let (src, w, h) = decode(path)?;
    let (sx, sy) = (w as f32 / px as f32, h as f32 / px as f32);
    let mut out = Vec::with_capacity(px * px * 4);
    let r = px as f32 / 2.0;
    for y in 0..px {
        for x in 0..px {
            // Area average of the source pixels this output pixel covers.
            let (x0, x1) = (x as f32 * sx, (x + 1) as f32 * sx);
            let (y0, y1) = (y as f32 * sy, (y + 1) as f32 * sy);
            let mut acc = [0.0f32; 4];
            let mut total = 0.0;
            for yy in y0.floor() as usize..(y1.ceil() as usize).min(h) {
                let wy = (y1.min(yy as f32 + 1.0) - y0.max(yy as f32)).max(0.0);
                for xx in x0.floor() as usize..(x1.ceil() as usize).min(w) {
                    let wx = (x1.min(xx as f32 + 1.0) - x0.max(xx as f32)).max(0.0);
                    let k = wx * wy;
                    let p = src[yy * w + xx];
                    for c in 0..4 {
                        acc[c] += p[c] * k;
                    }
                    total += k;
                }
            }
            let d = ((x as f32 + 0.5 - r).powi(2) + (y as f32 + 0.5 - r).powi(2)).sqrt();
            let cover = (r - d + 0.5).clamp(0.0, 1.0);
            for c in 0..3 {
                out.push((acc[c] / total).round() as u8);
            }
            out.push((acc[3] / total * cover).round() as u8);
        }
    }
    let mut bytes = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut bytes, px as u32, px as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().ok()?;
        writer.write_image_data(&out).ok()?;
    }
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}
