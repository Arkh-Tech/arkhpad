use eframe::egui;

pub fn show(ui: &mut egui::Ui, text: &mut String) {
    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_sized(ui.available_size(), egui::TextEdit::multiline(text)
                .font(egui::TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .lock_focus(true));
        });
    });
}
