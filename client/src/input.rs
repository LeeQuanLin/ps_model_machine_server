//! 单行 IME 文本编辑器（内部 UTF-8 字节偏移，IME 接口 UTF-16）。
use gpui::{App, ClipboardItem, Keystroke};
use std::ops::Range;

#[derive(Default, Clone, Debug)]
pub struct Editor {
    pub text: String,
    pub selection: Range<usize>,
    pub marked: Option<Range<usize>>,
}

fn utf16_to_byte(s: &str, units: usize) -> usize {
    let mut n = 0;
    for (i, c) in s.char_indices() {
        n += c.len_utf16();
        if n > units {
            return i;
        }
    }
    s.len()
}

impl Editor {
    pub fn reset(&mut self, s: String) {
        let len = s.len();
        self.text = s;
        self.selection = len..len;
        self.marked = None;
    }

    pub fn select_all(&mut self) {
        self.selection = 0..self.text.len();
    }

    pub fn bytes(&self, range: Range<usize>) -> Range<usize> {
        utf16_to_byte(&self.text, range.start)..utf16_to_byte(&self.text, range.end)
    }

    pub fn units(&self, range: Range<usize>) -> Range<usize> {
        let start = range.start.min(self.text.len());
        let end = range.end.min(self.text.len());
        self.text[..start].encode_utf16().count()..self.text[..end].encode_utf16().count()
    }

    pub fn update(
        &mut self,
        range: Option<Range<usize>>,
        s: &str,
        mark: bool,
        cursor: Option<Range<usize>>,
    ) {
        let r = range
            .map(|r| self.bytes(r))
            .or(self.marked.take())
            .unwrap_or_else(|| self.selection.clone());
        let start = r.start.min(self.text.len());
        let end_old = r.end.min(self.text.len());
        let clean = s.replace(['\r', '\n'], "");
        let end = start + clean.len();
        self.text.replace_range(start..end_old, &clean);
        if mark && !clean.is_empty() {
            self.marked = Some(start..end);
        }
        self.selection = match cursor {
            Some(c) => {
                (start + utf16_to_byte(&clean, c.start))..(start + utf16_to_byte(&clean, c.end))
            }
            None => end..end,
        };
    }

    pub fn key(&mut self, k: &Keystroke, cx: &mut App) -> bool {
        if self.marked.is_some() {
            return false;
        }
        let r = self.selection.clone();
        let prev = self.text[..r.start.min(self.text.len())]
            .char_indices()
            .next_back()
            .map_or(0, |(n, _)| n);
        let next = r.end.min(self.text.len())
            + self.text[r.end.min(self.text.len())..]
                .chars()
                .next()
                .map_or(0, char::len_utf8);
        match (k.modifiers.control, k.key.as_str()) {
            (true, "a") => {
                self.selection = 0..self.text.len();
                true
            }
            (true, "x" | "c") if !r.is_empty() => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.text[r].to_string()));
                if k.key == "x" {
                    self.update(None, "", false, None);
                }
                true
            }
            (true, "v") => {
                if let Some(s) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.update(None, &s, false, None);
                    return true;
                }
                false
            }
            (_, "backspace" | "delete") => {
                if r.is_empty() {
                    self.selection = if k.key == "backspace" {
                        prev..r.start
                    } else {
                        r.end..next
                    };
                }
                self.update(None, "", false, None);
                true
            }
            (_, "left" | "right" | "home" | "end") => {
                let pos = match k.key.as_str() {
                    "home" => 0,
                    "end" => self.text.len(),
                    "left" => {
                        if r.is_empty() {
                            prev
                        } else {
                            r.start
                        }
                    }
                    _ => {
                        if r.is_empty() {
                            next
                        } else {
                            r.end
                        }
                    }
                };
                self.selection = pos..pos;
                true
            }
            _ => false,
        }
    }
}
