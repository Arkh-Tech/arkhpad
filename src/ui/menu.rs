use eframe::egui;

#[derive(Clone, Copy)]
pub enum Action { New, Open, Save, SaveAs, Exit, Light, Dark }

pub fn show(ui: &mut egui::Ui) -> Option<Action> {
    let mut action = None;
    egui::Panel::top("menu").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Arquivo", |ui| {
                for (label, item) in [("Novo", Action::New), ("Abrir", Action::Open), ("Salvar", Action::Save), ("Salvar como", Action::SaveAs), ("Sair", Action::Exit)] {
                    if ui.button(label).clicked() {
                        action = Some(item);
                        ui.close();
                    }
                }
            });
            ui.menu_button("Exibir", |ui| {
                for (label, item) in [("Tema claro", Action::Light), ("Tema escuro", Action::Dark)] {
                    if ui.button(label).clicked() {
                        action = Some(item);
                        ui.close();
                    }
                }
            });
        });
    });
    action
}
