use crate::themes::Theme;
use eframe::egui;

use super::branding;

#[derive(Default)]
pub struct About {
    open: bool,
    icon: Option<egui::TextureHandle>,
}

impl About {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn show(&mut self, ctx: &egui::Context, theme: Theme) {
        if !self.open {
            return;
        }
        // Reuse the original window icon and upload it only once.
        let icon = self.icon.get_or_insert_with(|| {
            let icon = branding::icon();
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            );
            ctx.load_texture("arkhpad_about_icon", image, egui::TextureOptions::LINEAR)
        });
        let icon_id = icon.id();
        let accent = theme.accent_color();
        let modal = egui::Modal::new(egui::Id::unique("arkhpad_about")).show(ctx, |ui| {
            ui.set_width(336.0);
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            ui.heading("Sobre o ArkhPad");
            ui.add_space(2.0);
            ui.separator();
            ui.add_space(10.0);
            ui.vertical_centered(|ui| {
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(egui::Stroke::new(1.0, accent))
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(10, 10))
                    .show(ui, |ui| {
                        ui.image((icon_id, egui::vec2(72.0, 72.0)));
                    });
                ui.add_space(4.0);
                ui.label(egui::RichText::new("ArkhPad").size(26.0).strong());
                ui.weak(concat!("Versão ", env!("CARGO_PKG_VERSION")));
                ui.add_space(4.0);
                ui.add_sized(
                    [264.0, 0.0],
                    egui::Label::new(
                        egui::RichText::new("Seu texto. Sem distrações.")
                            .size(14.5)
                            .strong(),
                    )
                    .wrap(),
                );
                ui.add_sized(
                    [280.0, 0.0],
                    egui::Label::new(
                        "Um editor de texto leve, moderno e multiplataforma, desenvolvido em Rust.",
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(8.0);
                ui.weak("Powered by");
                ui.label(
                    egui::RichText::new("Arkh-Tech")
                        .size(22.0)
                        .strong()
                        .color(accent),
                );
                ui.add_sized(
                    [280.0, 0.0],
                    egui::Label::new("Tecnologia e desenvolvimento de software").wrap(),
                );
                ui.hyperlink_to("arkhtech.com.br", "https://arkhtech.com.br");
                ui.small("© 2026 Arkh-Tech");
                ui.add_space(6.0);
            });
            ui.separator();
            ui.add_sized(
                [ui.available_width(), 26.0],
                egui::Button::new("Fechar").frame(true).selected(true),
            )
            .clicked()
        });
        if modal.inner || modal.should_close() {
            self.close();
            ctx.request_repaint();
        }
    }
}
