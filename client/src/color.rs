use gpui::RenderImage;
use image::imageops::FilterType;
use image::{Frame, RgbaImage};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// 从图片中提取主色调（与原工作台前端 Canvas 算法一致：缩放到最长边 96px，忽略低透明度像素，RGB 高 4 位分桶加权平均）。
pub fn extract_dominant_color(path: &Path) -> anyhow::Result<Option<String>> {
    let img = image::open(path)?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return Ok(None);
    }
    let scale = 96.0 / (w.max(h) as f64);
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);
    let resized = img.resize_exact(tw, th, FilterType::Triangle).to_rgba8();

    let mut bins: HashMap<u16, [f64; 4]> = HashMap::new();
    let mut best: Option<[f64; 4]> = None;

    for pixel in resized.pixels() {
        let weight = pixel[3] as f64 / 255.0;
        if weight < 0.15 {
            continue;
        }
        let key = (((pixel[0] >> 4) as u16) << 8)
            | (((pixel[1] >> 4) as u16) << 4)
            | ((pixel[2] >> 4) as u16);
        let entry = bins.entry(key).or_insert([0.0; 4]);
        entry[0] += weight;
        entry[1] += pixel[0] as f64 * weight;
        entry[2] += pixel[1] as f64 * weight;
        entry[3] += pixel[2] as f64 * weight;
        if best.is_none_or(|b| entry[0] > b[0]) {
            best = Some(*entry);
        }
    }

    Ok(best.map(|b| {
        let r = (b[1] / b[0]).round().clamp(0.0, 255.0) as u8;
        let g = (b[2] / b[0]).round().clamp(0.0, 255.0) as u8;
        let bl = (b[3] / b[0]).round().clamp(0.0, 255.0) as u8;
        format!("#{r:02x}{g:02x}{bl:02x}")
    }))
}

/// 将 PNG/JPEG 字节流解码为 GPUI 可直接渲染的 `Arc<RenderImage>`（BGRA8）。
pub fn decode_render_image(bytes: &[u8], max_dim: Option<u32>) -> Option<Arc<RenderImage>> {
    let mut img = image::load_from_memory(bytes).ok()?;
    if let Some(limit) = max_dim {
        let (w, h) = (img.width(), img.height());
        if w > limit || h > limit {
            img = img.thumbnail(limit, limit);
        }
    }
    let mut rgba: RgbaImage = img.to_rgba8();
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2); // RGBA -> BGRA for GPUI
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(rgba)])))
}

/// 解析 `#RRGGBB` 为 `gpui::Rgba`。
pub fn parse_hex_rgb(hex: &str) -> Option<gpui::Rgba> {
    let s = hex.trim().strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let val = u32::from_str_radix(s, 16).ok()?;
    Some(gpui::rgb(val))
}
