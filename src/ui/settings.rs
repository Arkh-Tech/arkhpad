use crate::{services::preferences::Preferences, themes::Theme};
use eframe::egui;

#[derive(Clone, Copy)]
pub enum SettingsAction {
    None,
    Cancel,
    Save,
}

fn button(label: &str) -> egui::Button<'_> {
    egui::Button::new(label)
        .frame(true)
        .min_size(egui::vec2(26.0, 22.0))
}

pub fn show(ctx: &egui::Context, draft: &mut Preferences) -> SettingsAction {
    let modal = egui::Modal::new(egui::Id::unique("arkhpad_settings")).show(ctx, |ui| {
        ui.set_width(324.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.heading("Configurações");
        ui.weak("Personalize a aparência e o editor.");
        ui.separator();
        ui.strong("Aparência");
        for pair in Theme::ALL.chunks(2) {
            ui.horizontal(|ui| {
                for &theme in pair {
                    let swatch = egui::Atom::paint(egui::vec2(12.0, 16.0), move |ui, args| {
                        ui.painter()
                            .circle_filled(args.rect.center(), 4.5, theme.accent_color());
                    });
                    let selected = draft.theme == theme;
                    let choice = egui::Button::new((swatch, theme.label()))
                        .gap(6.0)
                        .min_size(egui::vec2(148.0, 22.0))
                        .selected(selected)
                        .frame(true)
                        .frame_when_inactive(selected);
                    if ui.add(choice).clicked() {
                        draft.theme = theme;
                    }
                }
            });
        }
        ui.separator();
        ui.strong("Editor");
        ui.horizontal(|ui| {
            ui.label("Zoom do texto");
            if ui.add_enabled(draft.zoom > 50, button("−")).clicked() {
                draft.zoom = (draft.zoom - 10).max(50);
            }
            ui.label(format!("{}%", draft.zoom));
            if ui.add_enabled(draft.zoom < 300, button("+")).clicked() {
                draft.zoom = (draft.zoom + 10).min(300);
            }
        });
        ui.checkbox(&mut draft.wrap, "Quebra automática de linha")
            .on_hover_text("Ajusta o texto à largura da janela, sem modificar o arquivo.");
        ui.checkbox(&mut draft.line_numbers, "Numeração de linhas");
        ui.checkbox(&mut draft.syntax_enabled, "Realce de sintaxe")
            .on_hover_text("Aplica cores conforme a linguagem selecionada na barra de status.");
        ui.small("Tema global; opções do editor na aba atual e na próxima inicialização.");
        #[cfg(target_os = "linux")]
        {
            use crate::services::display_backend::DisplayBackend;
            ui.separator();
            ui.strong("Compatibilidade gráfica");
            ui.horizontal(|ui| {
                for (backend, label, hint) in [
                    (DisplayBackend::Auto, "Automático", "Prioriza XWayland quando anunciado pelo ambiente."),
                    (DisplayBackend::Wayland, "Wayland", "Mantém o ambiente nativo; arraste de arquivos indisponível no Wayland atual."),
                    (DisplayBackend::X11, "X11 / XWayland", "Prioriza X11 quando DISPLAY está disponível."),
                ] {
                    if ui.add(egui::Button::new(label).selected(draft.display_backend == backend))
                        .on_hover_text(hint).clicked()
                    {
                        draft.display_backend = backend;
                    }
                }
            });
            ui.small("Reinicie o ArkhPad após salvar. Sem X11 disponível, mantém o ambiente nativo.");
        }
        ui.separator();
        let mut action = SettingsAction::None;
        ui.horizontal(|ui| {
            if ui.add(button("Restaurar padrões")).clicked() {
                *draft = Preferences::default();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let save = egui::Button::new("Salvar")
                    .frame(true)
                    .selected(true)
                    .min_size(egui::vec2(62.0, 22.0));
                if ui.add(save).clicked() {
                    action = SettingsAction::Save;
                }
                if ui.add(button("Cancelar")).clicked() {
                    action = SettingsAction::Cancel;
                }
            });
        });
        action
    });
    match modal.inner {
        SettingsAction::None if modal.should_close() => SettingsAction::Cancel,
        action => action,
    }
}
