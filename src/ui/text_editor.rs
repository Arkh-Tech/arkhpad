use eframe::egui;

pub fn show(ui: &mut egui::Ui, text: &mut String) {
    let fill = ui.visuals().extreme_bg_color;
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(fill).inner_margin(12))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_sized(
                        ui.available_size(),
                        egui::TextEdit::multiline(text)
                            .font(egui::FontId::monospace(15.0))
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .lock_focus(true),
                    );
                });
        });
}
