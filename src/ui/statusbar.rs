use crate::editor::document::Document;
use crate::themes::Theme;
use eframe::egui;

pub fn show(ui: &mut egui::Ui, doc: &Document, status: &str, theme: Theme) {
    egui::Panel::bottom("status").show(ui, |ui| {
        ui.horizontal(|ui| {
            let muted = match theme {
                Theme::Light => egui::Color32::from_rgb(115, 115, 115),
                Theme::Dark => egui::Color32::from_rgb(163, 163, 163),
                Theme::Dracula => egui::Color32::from_rgb(176, 180, 200),
            };
            let lines = doc.line_count();
            ui.colored_label(
                muted,
                format!("{} {}", lines, if lines == 1 { "linha" } else { "linhas" }),
            );
            ui.separator();
            ui.colored_label(muted, format!("{} caracteres", doc.char_count()));
            ui.separator();
            ui.colored_label(muted, "UTF-8");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if doc.is_dirty() {
                    ui.colored_label(ui.visuals().warn_fg_color, "Alterações não salvas");
                } else {
                    ui.colored_label(muted, status);
                }
            });
        });
    });
}
