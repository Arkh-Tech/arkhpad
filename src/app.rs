use crate::themes::Theme;
use crate::{
    editor::document::Document,
    services::file_service,
    ui::{
        menu::{self, Action},
        statusbar, text_editor,
    },
};
use eframe::egui;

#[derive(Default)]
pub struct ArkhPad {
    document: Document,
    status: String,
    allow_close: bool,
    theme: Theme,
}

impl ArkhPad {
    fn save(&mut self, save_as: bool) -> bool {
        let path = if save_as || self.document.path.is_none() {
            let name = if self.document.path.is_none() {
                "documento.txt".into()
            } else {
                self.document.file_name()
            };
            file_service::pick_save(&name)
        } else {
            self.document.path.clone()
        };
        let Some(path) = path else {
            return false;
        };
        match file_service::write(&path, &self.document.text) {
            Ok(()) => {
                self.document.mark_saved(path);
                self.status = "Arquivo salvo".into();
                true
            }
            Err(error) => {
                self.status = format!("Erro ao salvar: {error}");
                rfd::MessageDialog::new()
                    .set_title("ArkhPad")
                    .set_description(&self.status)
                    .set_level(rfd::MessageLevel::Error)
                    .show();
                false
            }
        }
    }

    fn confirm_discard(&mut self) -> bool {
        if !self.document.is_dirty() {
            return true;
        }
        match rfd::MessageDialog::new()
            .set_title("Alterações não salvas")
            .set_description("Deseja salvar o documento antes de continuar?")
            .set_buttons(rfd::MessageButtons::YesNoCancel)
            .set_level(rfd::MessageLevel::Warning)
            .show()
        {
            rfd::MessageDialogResult::Yes => self.save(false),
            rfd::MessageDialogResult::No => true,
            _ => false,
        }
    }

    fn handle_action(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New => {
                if self.confirm_discard() {
                    self.document = Document::default();
                    self.status = "Novo documento".into();
                }
            }
            Action::Open => {
                if let Some(path) = file_service::pick_open() {
                    if self.confirm_discard() {
                        match file_service::read(path) {
                            Ok(doc) => {
                                self.document = doc;
                                self.status = "Arquivo aberto".into();
                            }
                            Err(error) => {
                                self.status = format!("Erro ao abrir: {error}");
                                rfd::MessageDialog::new()
                                    .set_title("ArkhPad")
                                    .set_description(&self.status)
                                    .set_level(rfd::MessageLevel::Error)
                                    .show();
                            }
                        }
                    }
                }
            }
            Action::Save => {
                self.save(false);
            }
            Action::SaveAs => {
                self.save(true);
            }
            Action::Exit => {
                if self.confirm_discard() {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Action::SetTheme(theme) => {
                self.theme = theme;
                theme.apply(ctx);
            }
        }
    }
}

impl eframe::App for ArkhPad {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.confirm_discard() {
                self.allow_close = true;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }
        if let Some(action) = menu::show(ui, self.theme) {
            self.handle_action(action, &ctx);
        }
        statusbar::show(ui, &self.document, &self.status, self.theme);
        text_editor::show(ui, &mut self.document.text);
        let dirty = if self.document.is_dirty() { "*" } else { "" };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{dirty}{} - ArkhPad",
            self.document.file_name()
        )));
    }
}
