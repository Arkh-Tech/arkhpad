mod app;
mod editor;
mod services;
mod syntax;
mod themes;
mod ui;

use app::ArkhPad;
use eframe::egui;
use services::instance::{Instance, Launch};
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    #[cfg(target_os = "linux")]
    if let Err(error) = services::display_backend::prepare() {
        eprintln!("ArkhPad: não foi possível selecionar X11/XWayland: {error}");
    }
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let (mut instance, paths) = match Instance::launch(paths) {
        Ok(Launch::Primary(instance, paths)) => (instance, paths),
        Ok(Launch::Forwarded) => return Ok(()),
        Err(error) => {
            let message = format!("Não foi possível iniciar ou comunicar com o ArkhPad: {error}");
            eprintln!("{message}");
            rfd::MessageDialog::new()
                .set_title("ArkhPad")
                .set_description(&message)
                .set_level(rfd::MessageLevel::Error)
                .show();
            std::process::exit(1);
        }
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("br.com.arkhtech.arkhpad")
            .with_icon(ui::branding::icon())
            .with_drag_and_drop(true)
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ArkhPad",
        options,
        Box::new(move |cc| {
            let ctx = cc.egui_ctx.clone();
            instance.watch(move || ctx.request_repaint())?;
            let mut app = ArkhPad::new(&cc.egui_ctx);
            app.attach_instance(instance);
            app.queue_startup_files(paths);
            Ok(Box::new(app))
        }),
    )
}
