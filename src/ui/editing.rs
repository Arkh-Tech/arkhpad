use crate::{
    editor::search::{self, Highlights, MatchCache, Matches, PreviewSearch},
    syntax::Language,
};
use eframe::egui;
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Command {
    Find,
    Replace,
    Go,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Wrap,
    LineNumbers,
}

pub struct Editing {
    pub zoom: u32,
    pub wrap: bool,
    pub line_numbers: bool,
    pub syntax_enabled: bool,
    pub language_override: Option<Language>,
    pub cursor: usize,
    pub generation: u64,
    pub selection: Option<(usize, usize)>,
    pub(crate) syntax_cache: std::cell::RefCell<crate::syntax::Cache>,
    search_cache: std::cell::RefCell<MatchCache>,
    preview_search: std::cell::RefCell<PreviewSearch>,
    pub(crate) gutter_cache: super::row_index::GutterCache,
    pub(crate) visible_search: std::cell::RefCell<super::search_paint::IndexCache>,
    mode: Option<Command>,
    query: String,
    replacement: String,
    line: String,
    focus: bool,
    message: String,
    active: Option<(usize, usize)>,
    case_sensitive: bool,
}
impl Default for Editing {
    fn default() -> Self {
        Self {
            zoom: 100,
            wrap: true,
            line_numbers: false,
            syntax_enabled: true,
            language_override: None,
            cursor: 0,
            generation: 0,
            selection: None,
            syntax_cache: Default::default(),
            search_cache: Default::default(),
            preview_search: Default::default(),
            gutter_cache: Default::default(),
            visible_search: Default::default(),
            mode: None,
            query: String::new(),
            replacement: String::new(),
            line: String::new(),
            focus: false,
            message: String::new(),
            active: None,
            case_sensitive: true,
        }
    }
}
impl Editing {
    pub fn for_document(&self, generation: u64) -> Self {
        Self {
            generation,
            zoom: self.zoom,
            wrap: self.wrap,
            line_numbers: self.line_numbers,
            syntax_enabled: self.syntax_enabled,
            case_sensitive: self.case_sensitive,
            ..Default::default()
        }
    }
    pub fn language(&self, path: Option<&Path>) -> Language {
        self.language_override
            .unwrap_or_else(|| Language::detect(path))
    }

    pub fn highlighting_language(&self, path: Option<&Path>) -> Language {
        if self.syntax_enabled {
            self.language(path)
        } else {
            Language::Plain
        }
    }

    pub fn command(&mut self, command: Command, ctx: &egui::Context) {
        match command {
            Command::ZoomIn => self.zoom = (self.zoom + 10).min(300),
            Command::ZoomOut => self.zoom = self.zoom.saturating_sub(10).max(50),
            Command::ZoomReset => self.zoom = 100,
            Command::Wrap => self.wrap = !self.wrap,
            Command::LineNumbers => self.line_numbers = !self.line_numbers,
            _ => {
                self.mode = Some(command);
                self.focus = true;
                self.active = None;
                self.message.clear();
            }
        }
        ctx.request_repaint();
    }
    fn matches(&self, text: &str) -> Matches {
        if text.len() >= search::ASYNC_SEARCH_BYTES {
            return self
                .preview_search
                .borrow_mut()
                .exact(text, &self.query, self.case_sensitive);
        }
        self.search_cache
            .borrow_mut()
            .matches(text, &self.query, self.case_sensitive)
    }

    fn find(&mut self, text: &str, backwards: bool) {
        let matches = self.matches(text);
        if matches.is_empty() {
            self.active = None;
            self.message = if self.query.is_empty() {
                "Digite um texto".into()
            } else {
                "Não encontrado".into()
            };
            return;
        }
        let current = self
            .active
            .and_then(|range| matches.binary_search(&range).ok());
        let index = match (current, backwards) {
            (Some(0) | None, true) => matches.len() - 1,
            (Some(i), true) => i - 1,
            (Some(i), false) => (i + 1) % matches.len(),
            (None, false) => 0,
        };
        let (a, b) = matches[index];
        self.active = Some((a, b));
        self.selection = Some((text[..a].chars().count(), text[..b].chars().count()));
        self.message = format!("{} de {}", index + 1, matches.len());
    }

    fn replace_one(&mut self, text: &mut String) -> bool {
        let matches = self.matches(text);
        let Some((a, b)) = self
            .active
            .filter(|range| matches.binary_search(range).is_ok())
        else {
            self.find(text, false);
            return false;
        };
        text.replace_range(a..b, &self.replacement);
        let end = a + self.replacement.len();
        let pos = text[..end].chars().count();
        self.selection = Some((pos, pos));
        self.active = None;
        self.message = "1 substituição".into();
        true
    }

    fn replace_all(&mut self, text: &mut String) -> bool {
        let matches = self.matches(text);
        search::replace_all(text, &matches, &self.replacement);
        if !matches.is_empty() {
            self.selection = Some((0, 0));
        }
        self.active = None;
        self.message = format!("{} substituição(ões)", matches.len());
        !matches.is_empty()
    }

    fn search_controls(&mut self, ui: &mut egui::Ui, text: &str, enter: bool) {
        if ui
            .checkbox(&mut self.case_sensitive, "CamelCase")
            .on_hover_text("Diferenciar maiúsculas de minúsculas")
            .changed()
        {
            self.active = None;
            self.message.clear();
        }
        if icon_button(ui, "↑", "Ocorrência anterior").clicked() {
            self.find(text, true);
        }
        if icon_button(ui, "↓", "Próxima ocorrência").clicked() || enter {
            self.find(text, false);
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        } else if !self.query.is_empty() {
            let ready = if text.len() >= search::ASYNC_SEARCH_BYTES {
                self.preview_search
                    .borrow_mut()
                    .ready_for(text, &self.query, self.case_sensitive)
            } else {
                Some(self.matches(text))
            };
            if let Some(matches) = ready {
                if search::reduced_highlights(text, matches.len()) {
                    ui.label(format!("{} ocorrências", matches.len()))
                        .on_hover_text("Todas as ocorrências visíveis são realçadas. A busca e a substituição consideram o documento inteiro.");
                }
            } else {
                ui.label("Buscando…");
            }
        }
    }

    pub(crate) fn search_highlights(&self, text: &str, ctx: &egui::Context) -> Highlights {
        let searching = matches!(self.mode, Some(Command::Find | Command::Replace));
        if !searching || self.query.is_empty() {
            self.search_cache.borrow_mut().clear();
            self.preview_search.borrow_mut().clear();
            self.visible_search.borrow_mut().clear();
            return Highlights::default();
        }
        let matches = if text.len() >= search::ASYNC_SEARCH_BYTES {
            self.search_cache.borrow_mut().clear();
            let wake = ctx.clone();
            let (matches, delay) = self.preview_search.borrow_mut().preview(
                text,
                &self.query,
                self.case_sensitive,
                std::time::Instant::now(),
                move || wake.request_repaint_of(egui::ViewportId::ROOT),
            );
            if let Some(delay) = delay {
                ctx.request_repaint_after(delay);
            }
            matches
        } else {
            self.preview_search.borrow_mut().clear();
            Some(self.matches(text))
        };
        matches.map_or_else(Highlights::default, |matches| {
            Highlights::for_search(text, matches, self.active)
        })
    }

    pub fn toolbar(&mut self, ui: &mut egui::Ui, text: &mut String) -> bool {
        let Some(mode) = self.mode else {
            return false;
        };
        let mut changed = false;
        // Keep all controls on one row when possible, without wrapped panel content.
        let wide = ui.available_width() >= 760.0;
        let rows: f32 = match mode {
            Command::Go => 1.0,
            Command::Replace if wide => 2.0,
            Command::Replace => 3.0,
            _ if wide => 1.0,
            _ => 2.0,
        };
        let spacing = ui.spacing();
        let height = rows * spacing.interact_size.y + (rows - 1.0) * spacing.item_spacing.y + 12.0;
        egui::Panel::top(("editing_tools", self.generation))
            .exact_size(height)
            .resizable(false)
            .show(ui, |ui| {
                if matches!(mode, Command::Go) {
                    ui.horizontal(|ui| {
                        ui.label("Linha:");
                        let r =
                            ui.add(egui::TextEdit::singleline(&mut self.line).desired_width(70.0));
                        if ui.is_enabled() && self.focus {
                            r.request_focus();
                            self.focus = false;
                        }
                        if ui.button("Ir").clicked()
                            || (ui.is_enabled()
                                && r.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            if let Ok(n) = self.line.trim().parse::<usize>() {
                                if n > 0 && n <= text.bytes().filter(|&b| b == b'\n').count() + 1 {
                                    let pos = text
                                        .split('\n')
                                        .take(n - 1)
                                        .map(|s| s.chars().count() + 1)
                                        .sum();
                                    self.selection = Some((pos, pos));
                                    self.mode = None;
                                    self.message.clear();
                                } else {
                                    self.message = "Linha inexistente".into();
                                }
                            } else {
                                self.message = "Informe um número".into();
                            }
                        }
                        if ui.button("Fechar").clicked() {
                            self.mode = None;
                        }
                        ui.label(&self.message);
                    });
                } else {
                    let enter = ui
                        .horizontal(|ui| {
                            ui.label("Localizar:");
                            let reserve = if wide { 510.0 } else { 160.0 };
                            let width = (ui.available_width() - reserve).clamp(64.0, 300.0);
                            let r = ui.add(
                                egui::TextEdit::singleline(&mut self.query).desired_width(width),
                            );
                            if ui.is_enabled() && self.focus {
                                r.request_focus();
                                self.focus = false;
                            }
                            if r.changed() {
                                self.active = None;
                                self.message.clear();
                            }
                            let enter = ui.is_enabled()
                                && r.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let expanded = matches!(mode, Command::Replace);
                            let hint = if expanded {
                                "Recolher a linha de substituição"
                            } else {
                                "Mostrar a linha de substituição (Ctrl+H)"
                            };
                            if replacement_toggle(ui, expanded, hint).clicked() {
                                // Keep the query, replacement and active match when toggling.
                                self.mode = Some(if expanded {
                                    Command::Find
                                } else {
                                    Command::Replace
                                });
                                ui.ctx().request_repaint();
                            }
                            if wide {
                                self.search_controls(ui, text, enter);
                            }
                            if icon_button(ui, "✕", "Fechar a barra de pesquisa").clicked() {
                                self.mode = None;
                            }
                            enter
                        })
                        .inner;
                    if !wide {
                        ui.horizontal(|ui| {
                            self.search_controls(ui, text, enter);
                        });
                    }
                    if matches!(mode, Command::Replace) {
                        ui.horizontal(|ui| {
                            ui.label("Substituir:");
                            let width = (ui.available_width() - 170.0).clamp(64.0, 300.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut self.replacement)
                                    .desired_width(width),
                            );
                            if icon_button(ui, "↺", "Substituir ocorrência atual").clicked() {
                                changed |= self.replace_one(text);
                            }
                            if ui
                                .button("Todas")
                                .on_hover_text("Substituir todas as ocorrências")
                                .clicked()
                            {
                                changed |= self.replace_all(text);
                            }
                        });
                    }
                }
                if ui.is_enabled() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.mode = None;
                }
            });
        changed
    }
}

fn replacement_toggle(ui: &mut egui::Ui, expanded: bool, hint: &str) -> egui::Response {
    let response = icon_button(ui, " ", hint);
    // Draw a chevron at the geometric center, independent of the font baseline.
    let center = response.rect.center();
    let dy = if expanded { 2.0 } else { -2.0 };
    let left = center + egui::vec2(-4.0, dy);
    let tip = center + egui::vec2(0.0, -dy);
    let right = center + egui::vec2(4.0, dy);
    let stroke = egui::Stroke::new(1.5, ui.visuals().text_color());
    ui.painter().line_segment([left, tip], stroke);
    ui.painter().line_segment([tip, right], stroke);
    response
}

fn icon_button(ui: &mut egui::Ui, icon: &str, hint: &str) -> egui::Response {
    ui.add(
        egui::Button::new(icon)
            .frame(true)
            .min_size(egui::vec2(24.0, ui.spacing().interact_size.y - 2.0)),
    )
    .on_hover_text(hint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::search::{occurrences, replace_all};
    use std::rc::Rc;

    #[test]
    fn search_cache_is_per_tab_and_cleared_when_toolbar_closes() {
        let mut editing = Editing {
            mode: Some(Command::Find),
            query: "Olá".into(),
            ..Default::default()
        };
        let ctx = egui::Context::default();
        let first = editing.search_highlights("Olá Olá", &ctx).matches.unwrap();
        editing.find("Olá Olá", false);
        let next = editing.search_highlights("Olá Olá", &ctx);
        assert_eq!(next.active, Some((0, 4)));
        assert!(Rc::ptr_eq(&first, &next.matches.unwrap()));
        let new_tab = editing.for_document(1);
        assert!(
            new_tab
                .search_highlights("Olá Olá", &ctx)
                .ranges()
                .is_empty()
        );
        editing.mode = None;
        assert!(
            editing
                .search_highlights("Olá Olá", &ctx)
                .ranges()
                .is_empty()
        );
        editing.mode = Some(Command::Find);
        let reopened = editing.search_highlights("Olá Olá", &ctx).matches.unwrap();
        assert!(!Rc::ptr_eq(&first, &reopened));
    }

    #[test]
    fn search_respects_case_and_utf8() {
        let text = "Olá OLÁ olá";
        assert_eq!(occurrences(text, "Olá", true), vec![(0, 4)]);
        assert_eq!(
            occurrences(text, "Olá", false),
            vec![(0, 4), (5, 9), (10, 14)]
        );
    }

    #[test]
    fn search_handles_empty_and_expanding_lowercase() {
        assert!(occurrences("abc", "", false).is_empty());
        assert!(occurrences("İ", "i", false).is_empty());
        assert_eq!(occurrences("İ", "i\u{307}", false), vec![(0, 2)]);
    }

    #[test]
    fn replacement_reports_changes_to_document_statistics() {
        use crate::editor::document::Document;

        let mut doc = Document::from_file("test.txt".into(), "é é".into());
        let mut editing = Editing {
            query: "é".into(),
            replacement: "a\nb".into(),
            ..Default::default()
        };
        assert_eq!(doc.line_count(), 1);
        // Without an active match, the first invocation only selects it.
        doc.edit(|text| ((), editing.replace_one(text)));
        assert_eq!(doc.char_count(), 3);
        assert_eq!(doc.text(), "é é");
        doc.edit(|text| ((), editing.replace_one(text)));
        assert_eq!(doc.text(), "a\nb é");
        assert_eq!(doc.line_count(), 2);
        assert_eq!(doc.char_count(), 5);
        doc.edit(|text| ((), editing.replace_all(text)));
        assert_eq!(doc.text(), "a\nb a\nb");
        assert_eq!(doc.line_count(), 3);
        assert_eq!(doc.char_count(), 7);
        assert_eq!(doc.position(7), (3, 2));
        doc.edit(|text| ((), editing.replace_all(text)));
        assert_eq!(doc.char_count(), 7);
    }

    #[test]
    fn replacement_ranges_are_non_overlapping() {
        let mut text = String::from("Áá áÁ");
        let matches = occurrences(&text, "áá", false);
        replace_all(&mut text, &matches, "x");
        assert_eq!(text, "x x");
    }
}

#[cfg(test)]
mod syntax_tests {
    use super::*;

    #[test]
    fn language_mode_and_highlighting_are_independent_per_document() {
        let mut editing = Editing::default();
        assert_eq!(editing.highlighting_language(None), Language::Plain);
        assert_eq!(editing.language(Some(Path::new("main.rs"))), Language::Rust);
        editing.language_override = Some(Language::Json);
        assert_eq!(
            editing.highlighting_language(Some(Path::new("main.rs"))),
            Language::Json
        );
        editing.syntax_enabled = false;
        assert_eq!(editing.highlighting_language(None), Language::Plain);
        let new = editing.for_document(1);
        assert!(!new.syntax_enabled);
        assert_eq!(new.language_override, None);
        assert_eq!(new.language(Some(Path::new("index.php"))), Language::Php);
        editing.syntax_enabled = true;
        assert_eq!(editing.highlighting_language(None), Language::Json);
        editing.language_override = Some(Language::Plain);
        assert_eq!(
            editing.highlighting_language(Some(Path::new("main.rs"))),
            Language::Plain
        );
        editing.language_override = None;
        assert_eq!(
            editing.highlighting_language(Some(Path::new("main.rs"))),
            Language::Rust
        );
        assert_eq!(
            editing.highlighting_language(Some(Path::new("main.py"))),
            Language::Python
        );
    }
}
