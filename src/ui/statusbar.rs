use eframe::egui;
use crate::editor::document::Document;

pub fn show(ui: &mut egui::Ui, doc: &Document, status: &str) {
    egui::Panel::bottom("status").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{} linhas", doc.line_count()));
            ui.separator();
            ui.label(format!("{} caracteres", doc.char_count()));
            ui.separator();
            ui.label("UTF-8");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(if doc.is_dirty() { "Alterações não salvas" } else { status });
            });
        });
    });
}
