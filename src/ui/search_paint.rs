//! Paint dense search results over the visible portion of the existing layout.
//! The complete search ranges remain in the search cache, never in this index.
use super::row_index::RowIndex;
use crate::editor::search::Highlights;
use eframe::egui;
use std::sync::{Arc, Weak};

const STRIDE: usize = 128;

/// Sparse UTF-8 character/byte mapping. ASCII needs no offset table.
struct ByteIndex {
    checkpoints: Vec<usize>,
    chars: usize,
}

impl ByteIndex {
    fn new(text: &str) -> Self {
        if text.is_ascii() {
            return Self {
                checkpoints: Vec::new(),
                chars: text.len(),
            };
        }
        let mut checkpoints = Vec::new();
        let mut chars = 0;
        for (i, (byte, _)) in text.char_indices().enumerate() {
            if i.is_multiple_of(STRIDE) {
                checkpoints.push(byte);
            }
            chars = i + 1;
        }
        Self { checkpoints, chars }
    }

    fn byte_at(&self, text: &str, character: usize) -> usize {
        if character == self.chars {
            return text.len();
        }
        if self.checkpoints.is_empty() {
            return character;
        }
        let base = self.checkpoints[character / STRIDE];
        base + text[base..]
            .char_indices()
            .nth(character % STRIDE)
            .map(|(byte, _)| byte)
            .expect("character index is within the layout")
    }

    fn char_at(&self, text: &str, byte: usize) -> usize {
        if self.checkpoints.is_empty() {
            return byte;
        }
        let checkpoint = self.checkpoints.partition_point(|&start| start <= byte) - 1;
        checkpoint * STRIDE + text[self.checkpoints[checkpoint]..byte].chars().count()
    }
}

struct LayoutIndex {
    bytes: ByteIndex,
    rows: RowIndex,
}

impl LayoutIndex {
    fn new(galley: &egui::Galley) -> Option<Self> {
        if galley.elided {
            return None;
        }
        let bytes = ByteIndex::new(&galley.job.text);
        let rows = RowIndex::new(galley);
        // Reject unexpected geometry instead of applying byte ranges to the
        // wrong characters (including layouts with truncated text).
        (rows.characters == bytes.chars).then_some(Self { bytes, rows })
    }

    fn visit_visible(
        &self,
        galley: &egui::Galley,
        origin: egui::Pos2,
        clip: egui::Rect,
        highlights: &Highlights,
        mut visit: impl FnMut(egui::Rect, bool),
    ) {
        let text = &galley.job.text;
        // Rows are ordered vertically. Skip everything above the viewport.
        let first_row = galley
            .rows
            .partition_point(|row| origin.y + row.max_y() < clip.top());
        if first_row == galley.rows.len() {
            return;
        }
        let mut position = self.rows.at(galley, first_row);
        for row in &galley.rows[first_row..] {
            let top = origin.y + row.min_y();
            if top > clip.bottom() {
                break;
            }
            let bottom = origin.y + row.max_y();
            let row_x = origin.x + row.pos.x;
            let glyph_count = row.glyphs.len();
            let row_start = position.character;
            position.advance(glyph_count, row.ends_with_newline);
            // Also skip horizontally hidden characters in very long lines.
            let first = row
                .glyphs
                .partition_point(|glyph| row_x + glyph.max_x() < clip.left());
            let mut last = row
                .glyphs
                .partition_point(|glyph| row_x + glyph.pos.x <= clip.right());
            let newline_width = (row.height() * 0.5).max(1.0);
            let row_end = row_x + row.size.x;
            if row.ends_with_newline
                && last == glyph_count
                && row_end <= clip.right()
                && row_end + newline_width >= clip.left()
            {
                // A newline has no glyph. Give a matched newline a short mark.
                last += 1;
            }
            if first >= last {
                continue;
            }
            let visible_start = self.bytes.byte_at(text, row_start + first);
            let visible_end = self.bytes.byte_at(text, row_start + last);
            let x = |column: usize| {
                if let Some(glyph) = row.glyphs.get(column) {
                    row_x + glyph.pos.x
                } else if column == glyph_count {
                    row_end
                } else {
                    row_end + newline_width
                }
            };
            for &(start, end) in highlights.overlapping(visible_start, visible_end) {
                let a = self.bytes.char_at(text, start.max(visible_start)) - row_start;
                let b = self.bytes.char_at(text, end.min(visible_end)) - row_start;
                let left = x(a);
                let right = x(b).max(left + 1.0);
                let rect =
                    egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom))
                        .intersect(clip);
                if rect.width() > 0.0 && rect.height() > 0.0 {
                    visit(rect, highlights.active == Some((start, end)));
                }
            }
        }
    }
}

/// Per-tab cache. A weak reference avoids retaining a second full document
/// layout. Use the undecorated galley returned by the font cache as identity.
#[derive(Default)]
pub(crate) struct IndexCache {
    galley: Weak<egui::Galley>,
    index: Option<LayoutIndex>,
}

impl IndexCache {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    fn get(&mut self, galley: &Arc<egui::Galley>) -> Option<&LayoutIndex> {
        let key = Arc::downgrade(galley);
        if !self.galley.ptr_eq(&key) {
            self.index = LayoutIndex::new(galley);
            self.galley = key;
        }
        self.index.as_ref()
    }

    pub fn paint(
        &mut self,
        ui: &egui::Ui,
        output: &egui::widgets::text_edit::TextEditOutput,
        layout: &Arc<egui::Galley>,
        highlights: &Highlights,
    ) {
        // TextEdit may decorate a selection in a cloned galley. Its job and
        // positions are still the same; never paint on a different layout.
        if !Arc::ptr_eq(&layout.job, &output.galley.job) {
            return;
        }
        let clip = output.text_clip_rect.intersect(ui.clip_rect());
        if clip.width() <= 0.0 || clip.height() <= 0.0 {
            return;
        }
        let Some(index) = self.get(layout) else {
            return;
        };
        let origin = output.galley_pos - egui::vec2(layout.rect.left(), 0.0);
        let painter = ui.painter().with_clip_rect(clip);
        let accent = ui.visuals().selection.stroke.color;
        let tint = |alpha| {
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha)
        };
        // A translucent overlay leaves the existing syntax, caret and native
        // selection visible. It doesn't create new LayoutJob sections.
        index.visit_visible(layout, origin, clip, highlights, |rect, active| {
            painter.rect_filled(rect, 0.0, tint(if active { 88 } else { 56 }));
            if active {
                let y = rect.bottom() - 1.0;
                painter.line_segment(
                    [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                    egui::Stroke::new(1.0, accent),
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::search::occurrences;
    use std::rc::Rc;

    #[test]
    fn sparse_utf8_offsets_round_trip() {
        for text in [String::new(), "abc\r\n".repeat(200), "Olá😊İ\n".repeat(200)] {
            let index = ByteIndex::new(&text);
            for (character, (byte, _)) in text.char_indices().enumerate() {
                assert_eq!(index.byte_at(&text, character), byte);
                assert_eq!(index.char_at(&text, byte), character);
            }
            assert_eq!(index.byte_at(&text, index.chars), text.len());
            assert_eq!(index.char_at(&text, text.len()), index.chars);
        }
    }

    #[test]
    fn visible_rows_are_highlighted_and_scroll_reuses_geometry() {
        let ctx = egui::Context::default();
        let text = "Olá ArkhPad 😊\n".repeat(3_000);
        let matches = Rc::new(occurrences(&text, "ArkhPad", true));
        let active = matches[1_500];
        let highlights = Highlights::for_search(&text, matches, Some(active));
        let mut cache = IndexCache::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = f32::INFINITY;
            job.append(
                &text,
                0.0,
                egui::TextFormat {
                    font_id: egui::FontId::monospace(15.0),
                    ..Default::default()
                },
            );
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            let index = cache.get(&galley).unwrap();
            let first = index.rows.storage_ptr();
            let row = &galley.rows[1_500];
            let clip = egui::Rect::from_min_max(
                egui::pos2(0.0, row.min_y() + 0.5),
                egui::pos2(1_000.0, row.max_y() - 0.5),
            );
            let mut painted = Vec::new();
            index.visit_visible(
                &galley,
                egui::Pos2::ZERO,
                clip,
                &highlights,
                |rect, active| {
                    painted.push((rect, active));
                },
            );
            assert_eq!(painted.len(), 1);
            assert!(painted[0].1);
            assert_eq!(painted[0].0.intersect(clip), painted[0].0);
            let index = cache.get(&galley).unwrap();
            assert_eq!(first, index.rows.storage_ptr());
            let row = &galley.rows[2_000];
            let clip = egui::Rect::from_min_max(
                egui::pos2(0.0, row.min_y() + 0.5),
                egui::pos2(1_000.0, row.max_y() - 0.5),
            );
            painted.clear();
            index.visit_visible(
                &galley,
                egui::Pos2::ZERO,
                clip,
                &highlights,
                |rect, active| {
                    painted.push((rect, active));
                },
            );
            assert_eq!(painted.len(), 1);
            assert!(!painted[0].1);
        });
        output.drop_without_applying_deltas();
        cache.clear();
        assert!(cache.index.is_none());
    }

    #[test]
    fn wrapped_and_horizontally_clipped_matches_are_painted() {
        let ctx = egui::Context::default();
        let text = "Olá😊".repeat(32);
        let highlights = Highlights {
            matches: Some(Rc::new(vec![(0, text.len())])),
            active: None,
            viewport_only: true,
        };
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for width in [f32::INFINITY, 80.0] {
                let mut job = egui::text::LayoutJob::default();
                job.wrap.max_width = width;
                job.append(
                    &text,
                    0.0,
                    egui::TextFormat {
                        font_id: egui::FontId::monospace(15.0),
                        ..Default::default()
                    },
                );
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                let index = LayoutIndex::new(&galley).unwrap();
                let i = if width.is_infinite() { 0 } else { 2 };
                let row = &galley.rows[i];
                let clip = egui::Rect::from_min_max(
                    egui::pos2(row.pos.x + 5.0, row.min_y() + 0.5),
                    egui::pos2(row.pos.x + 35.0, row.max_y() - 0.5),
                );
                let mut painted = Vec::new();
                index.visit_visible(&galley, egui::Pos2::ZERO, clip, &highlights, |rect, _| {
                    painted.push(rect);
                });
                assert_eq!(painted, vec![clip]);
            }
        });
        output.drop_without_applying_deltas();
    }
}
