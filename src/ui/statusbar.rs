use super::menu::Action;
use crate::themes::Theme;
use crate::{editor::document::Document, syntax::Language};
use eframe::egui;

pub fn show(
    ui: &mut egui::Ui,
    doc: &Document,
    status: &str,
    theme: Theme,
    editing: &super::editing::Editing,
    loading: bool,
) -> Option<Action> {
    let mut choice = None;
    egui::Panel::bottom("status").show(ui, |ui| {
        let muted = match theme {
            Theme::Light => egui::Color32::from_rgb(115, 115, 115),
            Theme::Dark => egui::Color32::from_rgb(163, 163, 163),
            Theme::CharmLight => egui::Color32::from_rgb(116, 91, 107),
            Theme::CharmDark => egui::Color32::from_rgb(170, 150, 167),
        };
        // Reserve the right edge first, even in a narrow window.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            use egui::AtomExt as _;
            let accent = theme.accent_color();
            let dot = egui::Atom::paint(egui::vec2(12.0, 16.0), move |ui, args| {
                ui.painter().circle_filled(args.rect.center(), 4.5, accent);
            });
            let label = egui::RichText::new(theme.label())
                .color(accent)
                .size(12.0)
                .atom_size(egui::vec2(86.0, 16.0))
                .atom_align(egui::Align2::LEFT_CENTER);
            let arrow = egui::Atom::paint(egui::vec2(14.0, 16.0), move |ui, args| {
                let center = args.rect.center();
                let stroke = egui::Stroke::new(1.5, accent);
                let tip = center + egui::vec2(0.0, -2.5);
                ui.painter()
                    .line_segment([center + egui::vec2(-5.0, 2.5), tip], stroke);
                ui.painter()
                    .line_segment([tip, center + egui::vec2(5.0, 2.5)], stroke);
            });
            let button = egui::Button::new((dot, label, arrow))
                .gap(5.0)
                .min_size(egui::vec2(126.0, 22.0))
                .frame(true)
                .frame_when_inactive(false)
                .stroke(egui::Stroke::NONE);
            let response = ui.add(button).on_hover_text("Alterar tema");
            egui::Popup::menu(&response)
                .align(egui::RectAlign::TOP_END)
                .show(|ui| {
                    choice = super::menu::theme_choices(ui, theme).map(Action::SetTheme);
                });
            ui.separator();

            let detected = Language::detect(doc.path.as_deref());
            let language = editing.language(doc.path.as_deref());
            let label = if !editing.syntax_enabled {
                "Sem realce".to_owned()
            } else if editing.language_override.is_none() {
                format!("{} (auto)", language.label())
            } else {
                language.label().to_owned()
            };
            let language_color = if editing.syntax_enabled {
                accent
            } else {
                muted
            };
            let arrow = egui::Atom::paint(egui::vec2(14.0, 16.0), move |ui, args| {
                let center = args.rect.center();
                let stroke = egui::Stroke::new(1.5, language_color);
                let tip = center + egui::vec2(0.0, -2.5);
                ui.painter()
                    .line_segment([center + egui::vec2(-5.0, 2.5), tip], stroke);
                ui.painter()
                    .line_segment([tip, center + egui::vec2(5.0, 2.5)], stroke);
            });
            let button = egui::Button::new((
                egui::RichText::new(label).color(language_color).size(12.0),
                arrow,
            ))
            .gap(5.0)
            .min_size(egui::vec2(0.0, 22.0))
            .frame(true)
            .frame_when_inactive(false)
            .stroke(egui::Stroke::NONE);
            let response = ui.add(button).on_hover_text(format!(
                "Linguagem: {}. {}",
                language.label(),
                if editing.syntax_enabled {
                    "Alterar linguagem"
                } else {
                    "Realce desativado (Exibir > Realce de sintaxe)"
                },
            ));
            egui::Popup::menu(&response)
                .align(egui::RectAlign::TOP_END)
                .width(220.0)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    if let Some(action) = language_choices(ui, editing.language_override, detected)
                    {
                        choice = Some(action);
                    }
                });
            ui.separator();

            let (message, message_color) = match (loading, doc.is_dirty()) {
                (true, true) => (
                    "Abrindo arquivo... • Alterações não salvas",
                    ui.visuals().warn_fg_color,
                ),
                (true, false) => ("Abrindo arquivo...", accent),
                (false, true) => ("Alterações não salvas", ui.visuals().warn_fg_color),
                (false, false) => (status, muted),
            };
            if !message.is_empty() {
                let width = (ui.available_width() * 0.55).min(190.0);
                ui.add_sized(
                    [width, ui.spacing().interact_size.y],
                    egui::Label::new(egui::RichText::new(message).color(message_color))
                        .truncate()
                        .halign(egui::Align::Max),
                )
                .on_hover_text(message);
                ui.separator();
            }

            // Use the space left by the theme and document status for statistics.
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let (line, col) = doc.position(editing.cursor);
                let lines = doc.line_count();
                let fields = [
                    format!("Ln {line}, Col {col}"),
                    format!("{}%", editing.zoom),
                    format!("{} {}", lines, if lines == 1 { "linha" } else { "linhas" }),
                    format!("{} caracteres", doc.char_count()),
                    "UTF-8".to_owned(),
                ];
                // Omit statistics that do not fit rather than pushing the theme off-screen.
                for (index, field) in fields.iter().enumerate() {
                    let width = ui
                        .painter()
                        .layout_no_wrap(
                            field.clone(),
                            egui::TextStyle::Body.resolve(ui.style()),
                            muted,
                        )
                        .size()
                        .x;
                    let separator_space = if index == 0 {
                        0.0
                    } else {
                        2.0 * ui.spacing().item_spacing.x + 8.0
                    };
                    if ui.available_width() < width + separator_space {
                        break;
                    }
                    if index != 0 {
                        ui.separator();
                    }
                    ui.colored_label(muted, field.as_str());
                }
            });
        });
    });
    choice
}

fn language_choices(
    ui: &mut egui::Ui,
    selected: Option<Language>,
    detected: Language,
) -> Option<Action> {
    ui.set_width(220.0);
    let mut choice = None;
    if language_item(
        ui,
        &format!("Automático ({})", detected.label()),
        selected.is_none(),
    ) {
        choice = Some(Action::SetLanguage(None));
    }
    if language_item(
        ui,
        Language::Plain.label(),
        selected == Some(Language::Plain),
    ) {
        choice = Some(Action::SetLanguage(Some(Language::Plain)));
    }
    ui.separator();
    egui::ScrollArea::vertical()
        .id_salt("syntax_languages")
        .max_width(220.0)
        .max_height(200.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for language in Language::ALL
                .into_iter()
                .filter(|&language| language != Language::Plain)
            {
                if language_item(ui, language.label(), selected == Some(language)) {
                    choice = Some(Action::SetLanguage(Some(language)));
                }
            }
        });
    if choice.is_some() {
        ui.close();
    }
    choice
}

fn language_item(ui: &mut egui::Ui, label: &str, selected: bool) -> bool {
    ui.add(
        egui::Button::new(label)
            .shortcut_text(if selected { "✓" } else { "" })
            .min_size(egui::vec2(ui.available_width(), 22.0))
            .frame(true)
            .frame_when_inactive(selected)
            .selected(selected)
            .stroke(egui::Stroke::NONE),
    )
    .clicked()
}
