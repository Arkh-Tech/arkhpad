use super::editing::Editing;
use crate::editor::{document::Document, search::Highlights};
use crate::{
    syntax::{self, Kind, Language, Span},
    themes::Theme,
};
use eframe::egui;

pub fn show(
    ui: &mut egui::Ui,
    doc: &mut Document,
    editing: &mut Editing,
    language: Language,
    theme: Theme,
) {
    let fill = ui.visuals().extreme_bg_color;
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(fill)
                .inner_margin(if editing.line_numbers { 0 } else { 8 }),
        )
        .show(ui, |ui| {
            let size = ui.available_size();
            let scroll = if editing.wrap {
                egui::ScrollArea::vertical()
            } else {
                egui::ScrollArea::both()
            }
            .id_salt(("document_scroll", editing.generation));
            scroll.auto_shrink([false, false]).show(ui, |ui| {
                let font = egui::FontId::monospace(15.0 * editing.zoom as f32 / 100.0);
                if editing.line_numbers {
                    // Include the empty last line after a trailing newline.
                    let line_count = doc.line_count();
                    let digits = line_count.to_string().len().max(2);
                    let line_number_font = egui::FontId::monospace((font.size - 2.0).max(11.0));
                    let number_width = ui
                        .painter()
                        .layout_no_wrap(
                            "9".repeat(digits),
                            line_number_font.clone(),
                            ui.visuals().weak_text_color(),
                        )
                        .size()
                        .x;
                    let gutter_width = number_width + 6.0;
                    ui.horizontal_top(|ui| {
                        let (gutter, _) = ui.allocate_exact_size(
                            egui::vec2(gutter_width, 1.0),
                            egui::Sense::hover(),
                        );
                        let editor_size = egui::vec2(
                            (size.x - gutter_width - ui.spacing().item_spacing.x).max(1.0),
                            size.y,
                        );
                        let output = doc.edit(|text| {
                            let output =
                                show_editor(ui, text, editing, editor_size, &font, language, theme);
                            let changed = output.response.changed();
                            (output, changed)
                        });
                        paint_line_numbers(
                            ui,
                            &output,
                            gutter,
                            &line_number_font,
                            doc.position(editing.cursor).0,
                            &editing.gutter_cache,
                        );
                    });
                } else {
                    doc.edit(|text| {
                        let output = show_editor(ui, text, editing, size, &font, language, theme);
                        ((), output.response.changed())
                    });
                }
            });
        });
}

fn show_editor(
    ui: &mut egui::Ui,
    text: &mut String,
    editing: &mut Editing,
    size: egui::Vec2,
    font: &egui::FontId,
    language: Language,
    theme: Theme,
) -> egui::widgets::text_edit::TextEditOutput {
    let wrap = editing.wrap;
    let mut viewport_search = None;
    let mut gutter_layout = None;
    let line_numbers = editing.line_numbers;
    let mut layout = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, width: f32| {
        let text = buf.as_str();
        let highlights = editing.search_highlights(text, ui.ctx());
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = if wrap { width } else { f32::INFINITY };
        let text_color = ui.visuals().text_color();
        let base = egui::TextFormat {
            font_id: font.clone(),
            color: text_color,
            ..Default::default()
        };
        let mut cache = editing.syntax_cache.borrow_mut();
        let ctx = ui.ctx().clone();
        let (spans, delay) = cache.preview(language, text, std::time::Instant::now(), move || {
            ctx.request_repaint();
        });
        if let Some(delay) = delay {
            ui.ctx().request_repaint_after(delay);
        }
        append_highlighted(
            &mut job,
            text,
            spans,
            &highlights,
            &base,
            ui.visuals(),
            theme,
        );
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        if line_numbers {
            gutter_layout = Some(std::sync::Arc::clone(&galley));
        }
        // Keep the unmodified galley from the last layouter call. TextEdit
        // may clone it to decorate a selection, but the geometry is unchanged.
        viewport_search = if highlights.viewport_ranges().is_empty() {
            None
        } else {
            Some((highlights, std::sync::Arc::clone(&galley)))
        };
        galley
    };
    let id = super::document_actions::editor_id(editing.generation);
    // Handle page keys only when the document owns keyboard focus. Leave
    // search fields, popups and modified shortcuts to their normal handlers.
    let page_keys = if ui.is_enabled()
        && editing.selection.is_none()
        && ui.memory(|memory| memory.has_focus(id))
    {
        take_page_keys(ui)
    } else {
        Vec::new()
    };
    // egui 0.37.0 clears a TextEdit selection when another widget takes focus
    // (upstream issue #8763). Save the document range before showing the editor.
    let previous_selection = egui::TextEdit::load_state(ui.ctx(), id)
        .and_then(|state| state.cursor.char_range())
        .filter(|range| !range.is_empty());
    let mut output = egui::TextEdit::multiline(text)
        .id(id)
        .font(font.clone())
        .frame(egui::Frame::NONE)
        .desired_width(size.x)
        .min_size(size)
        .lock_focus(true)
        .layouter(&mut layout)
        .show(ui);
    if let Some((a, b)) = editing.selection.take() {
        let range =
            egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b));
        output.state.cursor.set_char_range(Some(range));
        output.state.clone().store(ui.ctx(), output.response.id);
        output.response.request_focus();
        output.cursor_range = Some(range);
        editing.cursor = b;
        // The native TextEdit has already run. Explicitly reveal this new
        // selection; its own scroll logic did not see the programmatic move.
        reveal_range(ui, &output, range, None);
        ui.ctx().request_repaint();
    } else if !page_keys.is_empty() && ui.memory(|memory| memory.has_focus(id)) {
        let mut range = output.cursor_range.unwrap_or_else(|| {
            egui::text::CCursorRange::one(egui::text::CCursor::new(editing.cursor))
        });
        let previous = range.primary;
        let height = output.text_clip_rect.intersect(ui.clip_rect()).height();
        for (down, extend) in page_keys {
            range = page_range(&output.galley, range, height, down, extend);
        }
        output.state.cursor.set_char_range(Some(range));
        output.state.clone().store(ui.ctx(), id);
        output.cursor_range = Some(range);
        editing.cursor = range.primary.index.into();
        reveal_range(ui, &output, range, Some(previous));
        ui.ctx().request_repaint();
    } else if let Some(range) = previous_selection
        && !ui.memory(|memory| memory.has_focus(id))
        && !output.response.changed()
    {
        // Keep the document selection available to menu actions even while
        // the editor is not focused. Do not steal focus from search or menus.
        output.state.cursor.set_char_range(Some(range));
        output.state.clone().store(ui.ctx(), id);
        editing.cursor = range.primary.index.into();
        paint_inactive_selection(ui, &output, &range);
    } else if let Some(range) = output.cursor_range {
        editing.cursor = range.primary.index.into();
    }
    if let Some((highlights, galley)) = viewport_search
        && (!output.response.changed() || galley.job.text.as_str() == text.as_str())
    {
        editing
            .visible_search
            .borrow_mut()
            .paint(ui, &output, &galley, &highlights);
    }
    if let Some(layout) = gutter_layout
        && std::sync::Arc::ptr_eq(&layout.job, &output.galley.job)
    {
        editing.gutter_cache.prepare(&layout);
    } else {
        editing.gutter_cache.clear();
    }
    output
}

// Consume only plain PageUp/PageDown and their Shift selection variants.
// Preserve event order, including auto-repeat, and leave other keys untouched.
fn take_page_keys(ui: &egui::Ui) -> Vec<(bool, bool)> {
    ui.input_mut(|input| {
        let mut pages = Vec::new();
        input.events.retain(|event| {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
                && matches!(*key, egui::Key::PageUp | egui::Key::PageDown)
                && !modifiers.ctrl
                && !modifiers.alt
                && !modifiers.command
                && !modifiers.mac_cmd
            {
                pages.push((*key == egui::Key::PageDown, modifiers.shift));
                false
            } else {
                true
            }
        });
        pages
    })
}

fn page_range(
    galley: &egui::Galley,
    mut range: egui::text::CCursorRange,
    height: f32,
    down: bool,
    extend: bool,
) -> egui::text::CCursorRange {
    let rect = galley.pos_from_cursor(range.primary);
    let row_height = rect.height().max(1.0);
    let distance = (height - row_height).max(row_height);
    let x = range.h_pos.unwrap_or(rect.center().x);
    let y = rect.center().y + if down { distance } else { -distance };
    range.primary = galley.cursor_from_pos(egui::vec2(x, y));
    if !extend {
        range.secondary = range.primary;
    }
    range.h_pos = Some(x);
    range
}

fn reveal_range(
    ui: &egui::Ui,
    output: &egui::widgets::text_edit::TextEditOutput,
    range: egui::text::CCursorRange,
    page_from: Option<egui::text::CCursor>,
) {
    let galley = &output.galley;
    let origin = output.galley_pos.to_vec2() - egui::vec2(galley.rect.left(), 0.0);
    let cursor_rect = |cursor| galley.pos_from_cursor(cursor).translate(origin);
    let primary = cursor_rect(range.primary).expand(2.0);
    let clip = output.text_clip_rect.intersect(ui.clip_rect());
    if clip.width() <= 0.0 || clip.height() <= 0.0 {
        return;
    }
    let mut target = primary;
    if let Some(previous) = page_from {
        let old = cursor_rect(previous);
        // When the caret was visible, move the viewport with it by one page,
        // retaining its approximate vertical position. If it was offscreen,
        // just reveal the destination instead of jumping an unrelated amount.
        if old.bottom() >= clip.top() && old.top() <= clip.bottom() {
            let delta = cursor_rect(range.primary).center().y - old.center().y;
            if delta > 0.0 {
                target.max.y = target.max.y.max(clip.bottom() + delta - 4.0);
            } else if delta < 0.0 {
                target.min.y = target.min.y.min(clip.top() + delta + 4.0);
            }
        }
    } else {
        // Reveal the complete match when it fits, otherwise follow the caret.
        let both = primary.union(cursor_rect(range.secondary).expand(2.0));
        if both.width() <= clip.width() && both.height() <= clip.height() {
            target = both;
        }
    }
    if !clip.contains_rect(target) {
        ui.scroll_to_rect(target, None);
    }
}

// Merge two sorted UTF-8 byte-range streams without changing the buffer.
// Search colors always take precedence, even across syntax-token boundaries.
fn append_highlighted(
    job: &mut egui::text::LayoutJob,
    text: &str,
    spans: &[Span],
    highlights: &Highlights,
    base: &egui::TextFormat,
    visuals: &egui::Visuals,
    theme: Theme,
) {
    let ranges = highlights.ranges();
    if spans.is_empty() && ranges.is_empty() {
        job.append(text, 0.0, base.clone());
        return;
    }
    // The final byte length is known. Avoid growing the string a fragment at
    // a time, while leaving section merging to egui's native append method.
    job.text.reserve_exact(text.len());
    if ranges.is_empty() {
        // Syntax only: walk the already sorted spans directly.
        let mut start = 0;
        for span in spans {
            if span.end <= start {
                continue;
            }
            let mut format = base.clone();
            format.color = syntax::color(theme, span.kind, base.color);
            job.append(&text[start..span.end], 0.0, format);
            start = span.end;
        }
        if start < text.len() {
            job.append(&text[start..], 0.0, base.clone());
        }
        return;
    }
    if spans.is_empty() {
        // Search only: emit the gaps and matches without a token cursor.
        let mut start = 0;
        for &(a, b) in ranges {
            if start < a {
                job.append(&text[start..a], 0.0, base.clone());
            }
            let mut format = base.clone();
            format.background = visuals.selection.bg_fill;
            format.color = visuals.selection.stroke.color;
            if highlights.active == Some((a, b)) {
                format.underline = egui::Stroke::new(1.0, visuals.selection.stroke.color);
            }
            job.append(&text[a..b], 0.0, format);
            start = b;
        }
        if start < text.len() {
            job.append(&text[start..], 0.0, base.clone());
        }
        return;
    }
    let mut cursor = 0;
    let mut token = 0;
    let mut found = 0;
    while cursor < text.len() {
        while spans.get(token).is_some_and(|span| span.end <= cursor) {
            token += 1;
        }
        while ranges.get(found).is_some_and(|&(_, end)| end <= cursor) {
            found += 1;
        }
        let (mut end, kind) = spans
            .get(token)
            .map_or((text.len(), Kind::Plain), |span| (span.end, span.kind));
        let mut format = base.clone();
        format.color = syntax::color(theme, kind, base.color);
        if let Some(&(start, stop)) = ranges.get(found) {
            if cursor < start {
                end = end.min(start);
            } else {
                // All syntax tokens inside a match share the same search
                // format. Emit the complete match without splitting it.
                end = stop;
                format.background = visuals.selection.bg_fill;
                format.color = visuals.selection.stroke.color;
                if highlights.active == Some((start, stop)) {
                    format.underline = egui::Stroke::new(1.0, visuals.selection.stroke.color);
                }
            }
        }
        job.append(&text[cursor..end], 0.0, format);
        cursor = end;
    }
}

fn paint_inactive_selection(
    ui: &egui::Ui,
    output: &egui::widgets::text_edit::TextEditOutput,
    range: &egui::text::CCursorRange,
) {
    if !ui.is_rect_visible(output.text_clip_rect) {
        return;
    }
    // Reuse egui's selection rendering so wrapped lines and UTF-8 text keep
    // their native layout. Replace only the clipped, unfocused text area.
    let mut galley = output.galley.clone();
    egui::text_selection::visuals::paint_text_selection(&mut galley, ui.visuals(), range, None);
    let painter = ui.painter().with_clip_rect(output.text_clip_rect);
    painter.rect_filled(output.text_clip_rect, 0.0, ui.visuals().extreme_bg_color);
    let pos = output.galley_pos - egui::vec2(galley.rect.left(), 0.0);
    painter.galley(pos, galley, ui.visuals().text_color());
}

fn paint_line_numbers(
    ui: &egui::Ui,
    output: &egui::widgets::text_edit::TextEditOutput,
    gutter: egui::Rect,
    font: &egui::FontId,
    active_line: usize,
    cache: &super::row_index::GutterCache,
) {
    // Keep the gutter in the same scroll area and use the actual text layout.
    let clip = egui::Rect::from_min_max(
        egui::pos2(gutter.left(), output.text_clip_rect.top()),
        egui::pos2(gutter.right(), output.text_clip_rect.bottom()),
    )
    .intersect(ui.clip_rect());
    let painter = ui.painter().with_clip_rect(clip);
    let gutter_fill = ui.visuals().panel_fill;
    let viewport = ui.clip_rect();
    let gutter_background = egui::Rect::from_min_max(
        egui::pos2(gutter.left(), viewport.top()),
        egui::pos2(gutter.right(), viewport.bottom()),
    );
    ui.painter()
        .rect_filled(gutter_background, 0.0, gutter_fill);
    let muted = ui.visuals().weak_text_color();
    let accent = ui.visuals().selection.stroke.color;
    let rows = &output.galley.rows;
    let first = rows.partition_point(|row| output.galley_pos.y + row.max_y() < clip.top());
    if first == rows.len() {
        return;
    }
    let mut position = cache.position(&output.galley, first);
    for row in &rows[first..] {
        let top = output.galley_pos.y + row.min_y();
        let bottom = output.galley_pos.y + row.max_y();
        if top > clip.bottom() {
            break;
        }
        if position.starts_line && bottom >= clip.top() {
            painter.text(
                egui::pos2(gutter.right() - 3.0, (top + bottom) / 2.0),
                egui::Align2::RIGHT_CENTER,
                position.line.to_string(),
                font.clone(),
                if position.line == active_line {
                    accent
                } else {
                    muted
                },
            );
        }
        // Wrapped rows do not increment the logical document line number.
        position.advance(row.glyphs.len(), row.ends_with_newline);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::document_actions;

    #[test]
    #[ignore = "diagnóstico local de desempenho, sem limite de tempo obrigatório"]
    fn performance_matrix_diagnostics() {
        use crate::ui::row_index::{RowIndex, RowPosition};
        use std::{hint::black_box, rc::Rc, time::Instant};

        let line = "let ação = \"Olá😊\"; // fim\n";
        for lines in [1_000, 12_000, 32_000] {
            let doc = Document::from_file("diagnostic.rs".into(), line.repeat(lines));
            let text = doc.text();
            let characters = text.chars().count();
            let start = Instant::now();
            assert_eq!(doc.char_count(), characters);
            assert_eq!(doc.line_count(), lines + 1);
            assert_eq!(doc.position(characters), (lines + 1, 1));
            let statistics = start.elapsed();

            let start = Instant::now();
            let matches = Rc::new(crate::editor::search::occurrences(text, "ação", true));
            let search = start.elapsed();
            assert_eq!(matches.len(), lines);
            let active = matches.last().copied();
            let highlights = Highlights::for_search(text, matches, active);
            let start = Instant::now();
            let spans = syntax::analyze(Language::Rust, text);
            let syntax = start.elapsed();
            println!(
                "bytes={}, characters={characters}, lines={lines}, statistics={statistics:?}, search={search:?}, syntax={syntax:?}, spans={}, viewport_only={}",
                text.len(),
                spans.len(),
                highlights.viewport_only,
            );

            for (mode, width) in [("no_wrap", f32::INFINITY), ("wrap", 180.0)] {
                // Fresh context for each case: no reuse of the previous galley.
                let ctx = egui::Context::default();
                let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let visuals = egui::Visuals::dark();
                    let base = egui::TextFormat {
                        font_id: egui::FontId::monospace(15.0),
                        color: visuals.text_color(),
                        ..Default::default()
                    };
                    let build = || {
                        let mut job = egui::text::LayoutJob::default();
                        job.wrap.max_width = width;
                        append_highlighted(
                            &mut job,
                            text,
                            &spans,
                            &highlights,
                            &base,
                            &visuals,
                            Theme::Dark,
                        );
                        job
                    };
                    let start = Instant::now();
                    let job = build();
                    let job_build = start.elapsed();
                    let start = Instant::now();
                    let galley = ui.fonts_mut(|f| f.layout_job(job));
                    let first_layout = start.elapsed();
                    assert_eq!(galley.job.text.as_str(), text);
                    let start = Instant::now();
                    let index = RowIndex::new(&galley);
                    let index_build = start.elapsed();
                    let last = galley.rows.len() - 1;
                    let mut reference = RowPosition::default();
                    for row in &galley.rows[..last] {
                        reference.advance(row.glyphs.len(), row.ends_with_newline);
                    }
                    assert_eq!(index.at(&galley, last), reference);
                    let start = Instant::now();
                    for _ in 0..5 {
                        let job = build();
                        black_box(ui.fonts_mut(|f| f.layout_job(job)));
                    }
                    let repeated = start.elapsed();
                    println!(
                        "  {mode}: visual_rows={}, job_build={job_build:?}, first_layout={first_layout:?}, index_build={index_build:?}, 5_same_frame_builds_and_layouts={repeated:?}",
                        galley.rows.len(),
                    );
                });
                output.drop_without_applying_deltas();
            }
        }
    }

    // Compare exact jobs, including egui's section merging, not just text.
    fn reference_append_highlighted(
        job: &mut egui::text::LayoutJob,
        text: &str,
        spans: &[Span],
        highlights: &Highlights,
        base: &egui::TextFormat,
        visuals: &egui::Visuals,
        theme: Theme,
    ) {
        let ranges = highlights.ranges();
        if spans.is_empty() && ranges.is_empty() {
            job.append(text, 0.0, base.clone());
            return;
        }
        let mut cursor = 0;
        let mut token = 0;
        let mut found = 0;
        while cursor < text.len() {
            while spans.get(token).is_some_and(|span| span.end <= cursor) {
                token += 1;
            }
            while ranges.get(found).is_some_and(|&(_, end)| end <= cursor) {
                found += 1;
            }
            let (mut end, kind) = spans
                .get(token)
                .map_or((text.len(), Kind::Plain), |span| (span.end, span.kind));
            let mut format = base.clone();
            format.color = syntax::color(theme, kind, base.color);
            if let Some(&(start, stop)) = ranges.get(found) {
                if cursor < start {
                    end = end.min(start);
                } else {
                    // All syntax tokens inside a match share the same search
                    // format. Emit the complete match without splitting it.
                    end = stop;
                    format.background = visuals.selection.bg_fill;
                    format.color = visuals.selection.stroke.color;
                    if highlights.active == Some((start, stop)) {
                        format.underline = egui::Stroke::new(1.0, visuals.selection.stroke.color);
                    }
                }
            }
            job.append(&text[cursor..end], 0.0, format);
            cursor = end;
        }
    }

    #[test]
    fn specialized_layout_matches_previous_builder() {
        for text in ["", "let ação = \"Olá😊\"; // fim\nlet ação = 42;", "aaaa\n"] {
            let spans = syntax::analyze(Language::Rust, text);
            let matches = std::rc::Rc::new(crate::editor::search::occurrences(text, "a", true));
            for theme in Theme::ALL {
                let visuals = match theme {
                    Theme::Light | Theme::CharmLight => egui::Visuals::light(),
                    Theme::Dark | Theme::CharmDark => egui::Visuals::dark(),
                };
                let base = egui::TextFormat {
                    font_id: egui::FontId::monospace(15.0),
                    color: visuals.text_color(),
                    ..Default::default()
                };
                for tokens in [spans.as_slice(), &[]] {
                    for highlights in [
                        Highlights::default(),
                        Highlights {
                            matches: Some(std::rc::Rc::clone(&matches)),
                            active: matches.last().copied(),
                            viewport_only: false,
                        },
                        Highlights {
                            matches: Some(std::rc::Rc::clone(&matches)),
                            active: matches.last().copied(),
                            viewport_only: true,
                        },
                    ] {
                        let mut expected = egui::text::LayoutJob::default();
                        reference_append_highlighted(
                            &mut expected,
                            text,
                            tokens,
                            &highlights,
                            &base,
                            &visuals,
                            theme,
                        );
                        let mut actual = egui::text::LayoutJob::default();
                        append_highlighted(
                            &mut actual,
                            text,
                            tokens,
                            &highlights,
                            &base,
                            &visuals,
                            theme,
                        );
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "diagnóstico local de desempenho, sem limite de tempo obrigatório"]
    fn layout_allocation_diagnostics() {
        use std::{hint::black_box, time::Instant};

        let text = "let ação = \"Olá😊\"; // fim\n".repeat(1_000);
        let spans = syntax::analyze(Language::Rust, &text);
        assert!(!spans.is_empty());
        let visuals = egui::Visuals::dark();
        let base = egui::TextFormat {
            font_id: egui::FontId::monospace(15.0),
            color: visuals.text_color(),
            ..Default::default()
        };
        let matches = std::rc::Rc::new(crate::editor::search::occurrences(&text, "ação", true));
        let search = Highlights::for_search(&text, matches, None);
        let empty = Highlights::default();
        for (label, tokens, highlights) in [
            ("syntax", spans.as_slice(), &empty),
            ("search", &[][..], &search),
            ("mixed", spans.as_slice(), &search),
        ] {
            let build = |optimized| {
                let mut job = egui::text::LayoutJob::default();
                let builder = if optimized {
                    append_highlighted
                } else {
                    reference_append_highlighted
                };
                builder(
                    &mut job,
                    black_box(text.as_str()),
                    black_box(tokens),
                    black_box(highlights),
                    &base,
                    &visuals,
                    Theme::Dark,
                );
                job
            };
            let before = build(false);
            let after = build(true);
            assert_eq!(before, after);
            let start = Instant::now();
            for _ in 0..200 {
                black_box(build(false));
            }
            let sequential = start.elapsed();
            let start = Instant::now();
            for _ in 0..200 {
                black_box(build(true));
            }
            let optimized = start.elapsed();
            println!("{label}: 200 builds: previous={sequential:?}, optimized={optimized:?}");
            println!(
                "bytes={}, sections={}, text capacity: previous={} B, optimized={} B",
                text.len(),
                after.sections.len(),
                before.text.capacity(),
                after.text.capacity()
            );
        }
    }

    #[test]
    fn syntax_and_search_preserve_the_text_and_match_colors() {
        let text = "let nome = \"Olá\";";
        let spans = syntax::analyze(Language::Rust, text);
        let mut job = egui::text::LayoutJob::default();
        let visuals = egui::Visuals::dark();
        let base = egui::TextFormat {
            font_id: egui::FontId::monospace(15.0),
            color: visuals.text_color(),
            ..Default::default()
        };
        // Match crosses keyword, whitespace and identifier spans.
        let matches = Highlights {
            matches: Some(std::rc::Rc::new(vec![(0, 8)])),
            active: Some((0, 8)),
            viewport_only: false,
        };
        append_highlighted(
            &mut job,
            text,
            &spans,
            &matches,
            &base,
            &visuals,
            Theme::Dark,
        );
        assert_eq!(job.text, text);
        let match_end: usize = job.sections[0].byte_range.end.into();
        assert_eq!(match_end, 8);
        let mut end = 0;
        for section in &job.sections {
            let start: usize = section.byte_range.start.into();
            assert_eq!(start, end);
            end = section.byte_range.end.into();
            assert!(text.is_char_boundary(end));
            if start < 8 {
                assert_eq!(section.format.background, visuals.selection.bg_fill);
                assert_eq!(section.format.color, visuals.selection.stroke.color);
                assert_eq!(
                    section.format.underline,
                    egui::Stroke::new(1.0, visuals.selection.stroke.color)
                );
            }
        }
        assert_eq!(end, text.len());
        assert!(
            job.sections
                .iter()
                .any(|s| s.format.color == syntax::color(Theme::Dark, Kind::String, base.color))
        );
    }

    #[test]
    fn adjacent_matches_keep_only_the_active_underline() {
        let text = "OláOlá";
        let mut job = egui::text::LayoutJob::default();
        let visuals = egui::Visuals::dark();
        let base = egui::TextFormat::default();
        let matches = Highlights {
            matches: Some(std::rc::Rc::new(vec![(0, 4), (4, 8)])),
            active: Some((4, 8)),
            viewport_only: false,
        };
        append_highlighted(&mut job, text, &[], &matches, &base, &visuals, Theme::Dark);
        assert_eq!(job.text, text);
        assert_eq!(job.sections.len(), 2);
        assert_eq!(job.sections[0].format.underline, base.underline);
        assert_eq!(
            job.sections[1].format.underline,
            egui::Stroke::new(1.0, visuals.selection.stroke.color)
        );
    }

    #[test]
    fn page_navigation_uses_visual_rows_and_preserves_selection_anchor() {
        let ctx = egui::Context::default();
        let text = "Olá 😊 ArkhPad texto longo\n".repeat(100);
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for width in [f32::INFINITY, 90.0] {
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
                let start = egui::text::CCursorRange::one(egui::text::CCursor::new(2));
                let down = page_range(&galley, start, 120.0, true, true);
                assert_eq!(down.secondary, start.primary);
                let down_index: usize = down.primary.index.into();
                assert!(down_index > 2);
                assert!(galley.pos_from_cursor(down.primary).top() > 0.0);
                let up = page_range(&galley, down, 120.0, false, false);
                assert!(up.is_empty());
                let up_index: usize = up.primary.index.into();
                assert!(up_index < down_index);
                let end = page_range(&galley, down, 1_000_000.0, true, false);
                assert_eq!(end.primary.index, galley.end().index);
                let beginning = page_range(&galley, end, 1_000_000.0, false, false);
                assert_eq!(beginning.primary.index, galley.begin().index);
            }
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn programmatic_selection_reveals_an_offscreen_match() {
        let ctx = egui::Context::default();
        let mut text = "Olá ArkhPad\n".repeat(200);
        let start = "Olá ArkhPad\n".chars().count() * 150 + 4;
        let mut editing = Editing::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            editing.selection = Some((start, start + 7));
            let scroll = egui::ScrollArea::vertical()
                .max_height(120.0)
                .animated(false)
                .show(ui, |ui| {
                    show_editor(
                        ui,
                        &mut text,
                        &mut editing,
                        egui::vec2(300.0, 120.0),
                        &egui::FontId::monospace(15.0),
                        Language::Plain,
                        Theme::Dark,
                    );
                });
            assert!(scroll.state.clamped_offset().y > 0.0);
            assert_eq!(editing.cursor, start + 7);
        });
        output.drop_without_applying_deltas();
        assert_eq!(text, "Olá ArkhPad\n".repeat(200));
    }

    #[test]
    fn document_selection_survives_unfocused_frames() {
        let ctx = egui::Context::default();
        let mut text = String::from("Olá mundo");
        let mut editing = Editing::default();
        let id = document_actions::editor_id(editing.generation);
        let range =
            egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(3));
        let mut state = egui::widgets::text_edit::TextEditState::default();
        state.cursor.set_char_range(Some(range));
        state.store(&ctx, id);

        for _ in 0..2 {
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.memory_mut(|memory| memory.request_focus(egui::Id::unique("test_menu")));
                show_editor(
                    ui,
                    &mut text,
                    &mut editing,
                    egui::vec2(300.0, 100.0),
                    &egui::FontId::monospace(15.0),
                    Language::Plain,
                    Theme::Dark,
                );
                let saved = egui::TextEdit::load_state(ui.ctx(), id).unwrap();
                assert_eq!(saved.cursor.char_range(), Some(range));
                assert!(
                    document_actions::availability(ui.ctx(), editing.generation, &text).selection
                );
                assert!(!ui.memory(|memory| memory.has_focus(id)));
            });
            // This headless test has no renderer to consume texture updates.
            output.drop_without_applying_deltas();
        }
        assert_eq!(text, "Olá mundo");
    }
}
