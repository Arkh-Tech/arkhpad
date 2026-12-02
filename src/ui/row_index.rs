//! Sparse row geometry for viewport-only decorations. Never owns a galley.
use eframe::egui;
use std::sync::{Arc, Weak};

const STRIDE: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RowPosition {
    pub character: usize,
    pub line: usize,
    pub starts_line: bool,
}

impl Default for RowPosition {
    fn default() -> Self {
        Self {
            character: 0,
            line: 1,
            starts_line: true,
        }
    }
}

impl RowPosition {
    pub fn advance(&mut self, glyphs: usize, newline: bool) {
        self.character += glyphs + usize::from(newline);
        self.starts_line = newline;
        self.line += usize::from(newline);
    }
}

pub(crate) struct RowIndex {
    checkpoints: Vec<RowPosition>,
    pub characters: usize,
}

impl RowIndex {
    pub fn new(galley: &egui::Galley) -> Self {
        let mut checkpoints = Vec::with_capacity(galley.rows.len().div_ceil(STRIDE));
        let mut position = RowPosition::default();
        for (i, row) in galley.rows.iter().enumerate() {
            if i.is_multiple_of(STRIDE) {
                checkpoints.push(position);
            }
            position.advance(row.glyphs.len(), row.ends_with_newline);
        }
        Self {
            checkpoints,
            characters: position.character,
        }
    }

    #[cfg(test)]
    pub fn storage_ptr(&self) -> *const RowPosition {
        self.checkpoints.as_ptr()
    }

    // The caller only requests existing rows, starting at the viewport.
    pub fn at(&self, galley: &egui::Galley, row: usize) -> RowPosition {
        let checkpoint = row / STRIDE;
        let mut position = self.checkpoints[checkpoint];
        for row in &galley.rows[checkpoint * STRIDE..row] {
            position.advance(row.glyphs.len(), row.ends_with_newline);
        }
        position
    }
}

/// Track the original, undecorated layout without extending its lifetime.
#[derive(Default)]
pub(crate) struct GutterCache {
    galley: Weak<egui::Galley>,
    index: Option<RowIndex>,
}

impl GutterCache {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn prepare(&mut self, galley: &Arc<egui::Galley>) {
        let key = Arc::downgrade(galley);
        if !self.galley.ptr_eq(&key) {
            self.index = Some(RowIndex::new(galley));
            self.galley = key;
        }
    }

    pub fn position(&self, galley: &egui::Galley, row: usize) -> RowPosition {
        if let Some(original) = self.galley.upgrade()
            && Arc::ptr_eq(&original.job, &galley.job)
            && original.rows.len() == galley.rows.len()
            && let Some(index) = &self.index
        {
            return index.at(galley, row);
        }
        // A different layout must never reuse stale logical line numbers.
        let mut position = RowPosition::default();
        for row in &galley.rows[..row] {
            position.advance(row.glyphs.len(), row.ends_with_newline);
        }
        position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(ui: &egui::Ui, text: &str, width: f32) -> Arc<egui::Galley> {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = width;
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::monospace(15.0),
                ..Default::default()
            },
        );
        ui.fonts_mut(|f| f.layout_job(job))
    }

    #[test]
    fn sparse_rows_match_sequential_unicode_and_wrapped_geometry() {
        let ctx = egui::Context::default();
        let text = "Olá😊 linha comprida\n\n".repeat(300);
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for width in [80.0, f32::INFINITY] {
                let galley = layout(ui, &text, width);
                let index = RowIndex::new(&galley);
                assert_eq!(index.characters, text.chars().count());
                assert_eq!(index.checkpoints.len(), galley.rows.len().div_ceil(STRIDE));
                let mut expected = RowPosition::default();
                for (i, row) in galley.rows.iter().enumerate() {
                    assert_eq!(index.at(&galley, i), expected);
                    expected.advance(row.glyphs.len(), row.ends_with_newline);
                }
                let last = index.at(&galley, galley.rows.len() - 1);
                assert!(last.starts_line);
                assert_eq!(last.line, 601);
            }
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn gutter_reuses_layout_and_rejects_stale_geometry() {
        let ctx = egui::Context::default();
        let mut cache = GutterCache::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let text = "Olá linha longa\n".repeat(300);
            let first = layout(ui, &text, f32::INFINITY);
            cache.prepare(&first);
            let pointer = cache.index.as_ref().unwrap().checkpoints.as_ptr();
            cache.prepare(&first);
            assert_eq!(pointer, cache.index.as_ref().unwrap().checkpoints.as_ptr());
            assert_eq!(cache.position(&first, 200).line, 201);
            let wrapped = layout(ui, &text, 60.0);
            let expected = RowIndex::new(&wrapped).at(&wrapped, 200);
            assert_eq!(cache.position(&wrapped, 200), expected);
            cache.prepare(&wrapped);
            assert_eq!(cache.position(&wrapped, 200), expected);
            cache.clear();
            assert!(cache.index.is_none());
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    #[ignore = "diagnóstico manual de desempenho, sem limite de tempo"]
    fn row_index_diagnostics() {
        use std::{hint::black_box, time::Instant};

        let ctx = egui::Context::default();
        let text = "Olá ArkhPad 😊\n".repeat(20_000);
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let start = Instant::now();
            let galley = layout(ui, &text, f32::INFINITY);
            let layout_time = start.elapsed();
            let start = Instant::now();
            let index = RowIndex::new(&galley);
            let index_time = start.elapsed();
            let start = Instant::now();
            for _ in 0..200 {
                let mut position = RowPosition::default();
                let rows = &black_box(&galley).rows;
                for row in &rows[..rows.len() - 1] {
                    position.advance(row.glyphs.len(), row.ends_with_newline);
                }
                black_box(position);
            }
            let sequential = start.elapsed();
            let start = Instant::now();
            for _ in 0..200 {
                black_box(index.at(black_box(&galley), galley.rows.len() - 1));
            }
            let sparse = start.elapsed();
            println!("bytes={}, rows={}", text.len(), galley.rows.len());
            println!("layout={layout_time:?}, index_build={index_time:?}");
            println!("200 bottom lookups: sequential={sequential:?}, sparse={sparse:?}");
            println!(
                "row index payload: dense={} B, sparse={} B",
                galley.rows.len() * std::mem::size_of::<usize>(),
                index.checkpoints.capacity() * std::mem::size_of::<RowPosition>(),
            );
        });
        output.drop_without_applying_deltas();
    }
}
