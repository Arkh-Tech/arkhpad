mod app;
mod editor;
mod services;
mod themes;
mod ui;

use app::ArkhPad;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("br.com.arkhtech.arkhpad")
            .with_icon(ui::branding::icon())
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ArkhPad",
        options,
        Box::new(|cc| {
            themes::Theme::default().apply(&cc.egui_ctx);
            Ok(Box::new(ArkhPad::default()))
        }),
    )
}
