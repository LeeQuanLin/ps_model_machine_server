use gpui::{prelude::*, *};
use std::borrow::Cow;

pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let d = match path {
            "products" => "M3 8l9-5 9 5-9 5z M3 12l9 5 9-5 M3 16l9 5 9-5",
            "exports" => "M3 4h18v5H3z M5 9v11h14V9 M10 13h4",
            "queue" => "M8 6h13 M8 12h13 M8 18h13 M3 6h.5 M3 12h.5 M3 18h.5",
            "logs" => "M5 3h11l3 3v15H5z M8 9h8 M8 13h8 M8 17h5",
            "outputs" => "M3 4h18v16H3z M4 17l5-6 4 4 3-3 4 4 M15 8h.5",
            "layers" => "M12 2l9 4.5-9 4.5-9-4.5z M3 12l9 4.5 9-4.5 M3 17.5l9 4.5 9-4.5",
            "plus" => "M12 5v14 M5 12h14",
            "refresh" => "M20 7v5h-5 M4 17v-5h5 M5 8a8 8 0 0114-1 M5 17a8 8 0 0014-1",
            "upload" => "M12 15V3 M7 8l5-5 5 5 M4 15v5h16v-5",
            "download" => "M12 3v12 M7 10l5 5 5-5 M4 15v5h16v-5",
            "trash" => "M3 6h18 M9 6V3h6v3 M6 6l1 15h10l1-15 M10 10v7 M14 10v7",
            "pencil" => "M4 16 16 4a2.8 2.8 0 0 1 4 4L8 20l-5 1z M14 6l4 4",
            "x" => "M5 5l14 14 M5 19L19 5",
            "check" => "M5 12l4 4L19 6",
            "drive" => "M3 13l3-9h12l3 9v6H3z M3 13h18 M15 16h.1 M18 16h.1",
            "link" => "M10 13a5 5 0 0 0 7.5.5l2-2a5 5 0 0 0-7-7l-1.5 1.5 M14 11a5 5 0 0 0-7.5-.5l-2 2a5 5 0 0 0 7 7l1.5-1.5",
            "sun" => "M17 12a5 5 0 1 1-10 0 5 5 0 0 1 10 0 M12 2v2 M12 20v2 M4 12H2 M22 12h-2 M5 5l1.5 1.5 M17.5 17.5L19 19 M19 5l-1.5 1.5 M6.5 17.5L5 19",
            "moon" => "M20.7 14A9.2 9.2 0 0 1 10 3.3 9 9 0 1 0 20.7 14z",
            "up" => "M12 19V5 M5 12l7-7 7 7",
            "down" => "M12 5v14 M5 12l7 7 7-7",
            _ => return Ok(None),
        };
        let xml = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="{d}"/></svg>"#
        );
        Ok(Some(Cow::Owned(xml.into_bytes())))
    }

    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

pub fn icon(name: &'static str, size: f32) -> Svg {
    svg().path(name).size(px(size)).flex_none()
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Rgba,
    pub panel: Rgba,
    pub sub: Rgba,
    pub field: Rgba,
    pub border: Rgba,
    pub ink: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub accent_bg: Rgba,
    pub button: Rgba,
    pub on_button: Rgba,
    pub success: Rgba,
    pub success_bg: Rgba,
    pub warn: Rgba,
    pub warn_bg: Rgba,
    pub danger: Rgba,
    pub danger_bg: Rgba,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                bg: rgb(0x1b1c1f),
                panel: rgb(0x232428),
                sub: rgb(0x2c2d33),
                field: rgb(0x32333a),
                border: rgb(0x3a3b42),
                ink: rgb(0xf2f0ec),
                muted: rgb(0xa5a4ac),
                accent: rgb(0xffa970),
                accent_bg: rgb(0x3e2d23),
                button: rgb(0xe88b52),
                on_button: rgb(0x1f140d),
                success: rgb(0x7cd4a1),
                success_bg: rgb(0x1f3529),
                warn: rgb(0xf2c66d),
                warn_bg: rgb(0x3a301e),
                danger: rgb(0xf28b82),
                danger_bg: rgb(0x3d2222),
            }
        } else {
            Self {
                bg: rgb(0xf4f2ee),
                panel: rgb(0xfbfaf8),
                sub: rgb(0xefece6),
                field: rgb(0xffffff),
                border: rgb(0xe1dcd3),
                ink: rgb(0x232220),
                muted: rgb(0x6d6a64),
                accent: rgb(0xb84c1c),
                accent_bg: rgb(0xf6e3d8),
                button: rgb(0xc25422),
                on_button: rgb(0xffffff),
                success: rgb(0x1e7a4f),
                success_bg: rgb(0xddf2e7),
                warn: rgb(0x9a640b),
                warn_bg: rgb(0xf9edd2),
                danger: rgb(0xbe3434),
                danger_bg: rgb(0xf9dede),
            }
        }
    }
}

pub fn row() -> Div {
    div().flex().flex_row().items_center()
}

pub fn col() -> Div {
    div().flex().flex_col()
}

pub fn label(text: impl Into<SharedString>, size: f32) -> Div {
    div()
        .text_size(px(size))
        .whitespace_nowrap()
        .child(text.into())
}

pub fn strong(text: impl Into<SharedString>, size: f32) -> Div {
    label(text, size).font_weight(FontWeight::SEMIBOLD)
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx >= 3 {
        format!("{val:.1} {}", UNITS[idx])
    } else {
        format!("{val:.0} {}", UNITS[idx])
    }
}

pub fn format_time(iso: &str) -> String {
    // 简化 ISO8601 时间显示：2026-12-17T17:30:12+08:00 -> 2026-12-17 17:30:12
    let clean = iso.replace('T', " ");
    clean.chars().take(19).collect()
}

pub fn status_label(status: &str) -> &'static str {
    match status {
        "draft" => "草稿",
        "blocked" => "等待前置任务",
        "pending" => "待投递",
        "queued" => "排队中",
        "running" => "处理中",
        "done" => "已完成",
        "failed" => "失败",
        "skipped" => "已跳过",
        "cancelled" => "已取消",
        "mockups" => "生成 SKU 样机",
        "subject" => "生成透明图",
        "detail" => "制作详情页",
        "removed" => "输出已删除",
        "info" => "信息",
        "warning" => "提示",
        "error" => "错误",
        _ => "未知",
    }
}

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "mockup" => "样机图",
        "subject" => "透明图",
        "detail" => "详情页",
        "image" => "图片图层",
        "color" => "纯色图层",
        _ => "—",
    }
}
