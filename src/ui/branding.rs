use eframe::egui;

pub fn icon() -> egui::IconData {
    egui::IconData {
        rgba: include_bytes!("../../assets/icon.rgba").to_vec(),
        width: 128,
        height: 128,
    }
}
