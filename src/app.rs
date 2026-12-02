use crate::themes::Theme;
use crate::{
    editor::{document::Document, tabs::Tabs},
    services::{
        file_loader::{FileLoader, Loaded, OpenEvent},
        file_service,
        instance::Instance,
        preferences::Preferences,
    },
    ui::{
        about::About,
        document_actions::DocumentAction,
        editing::Command,
        file_drop::{self, FileDrops},
        menu::{self, Action},
        settings::{self, SettingsAction},
        statusbar,
        tabs::{self, TabAction},
        text_editor,
    },
};
use eframe::egui;
use std::path::PathBuf;

#[derive(Default)]
pub struct ArkhPad {
    tabs: Tabs,
    reveal_active: bool,
    allow_close: bool,
    theme: Theme,
    preferences: Preferences,
    preferences_path: Option<PathBuf>,
    settings_draft: Option<Preferences>,
    about: About,
    startup_files: Vec<PathBuf>,
    file_loader: FileLoader,
    file_drops: FileDrops,
    instance: Option<Instance>,
    external_pending: bool,
    pending_document_action: Option<(u64, DocumentAction)>,
}

impl ArkhPad {
    pub fn new(ctx: &egui::Context) -> Self {
        let preferences_path = crate::services::preferences::config_path();
        let preferences = preferences_path
            .as_deref()
            .map_or_else(Preferences::default, |path| match Preferences::load(path) {
                Ok(preferences) => preferences,
                Err(error) => {
                    eprintln!("ArkhPad: erro ao ler preferências: {error}");
                    Preferences::default()
                }
            });
        let mut app = Self {
            theme: preferences.theme,
            preferences,
            preferences_path,
            ..Self::default()
        };
        let editing = &mut app.tabs.active_mut().editing;
        editing.zoom = preferences.zoom;
        editing.wrap = preferences.wrap;
        editing.line_numbers = preferences.line_numbers;
        editing.syntax_enabled = preferences.syntax_enabled;
        app.theme.apply(ctx);
        app
    }

    pub fn attach_instance(&mut self, instance: Instance) {
        self.instance = Some(instance);
    }

    pub fn queue_startup_files(&mut self, paths: Vec<PathBuf>) {
        self.startup_files = paths;
    }

    fn accept_loaded(
        &mut self,
        path: &std::path::Path,
        result: std::io::Result<Loaded>,
        reuse_initial_tab: bool,
    ) -> std::io::Result<()> {
        // Another action (e.g. Save As) may have opened this path while the
        // worker was reading it. Never replace an existing document buffer.
        if let Some(index) = self.tabs.find_path(path) {
            self.tabs.activate(index);
            return Ok(());
        }
        let Loaded::Document(document) = result? else {
            return Err(std::io::Error::other("O arquivo não está mais aberto"));
        };
        let initial = self.tabs.active();
        let replace_initial = reuse_initial_tab
            && self.tabs.items().len() == 1
            && initial.editing.generation == 0
            && initial.document.path.is_none()
            && initial.document.text().is_empty()
            && !initial.document.is_dirty();
        self.tabs.push(document, "Arquivo aberto");
        if replace_initial {
            self.tabs.close(0);
        }
        Ok(())
    }

    fn open_startup_files(&mut self, ctx: &egui::Context) {
        let paths = std::mem::take(&mut self.startup_files);
        self.open_paths(paths, true, ctx);
    }

    fn open_paths(&mut self, paths: Vec<PathBuf>, reuse_initial_tab: bool, ctx: &egui::Context) {
        if !paths.is_empty() {
            self.file_loader.enqueue(paths, reuse_initial_tab, None);
            ctx.request_repaint();
        }
    }

    fn file_open_blocked(&self, ctx: &egui::Context) -> bool {
        self.allow_close
            || self.modal_open()
            || self.pending_document_action.is_some()
            || ctx.input(|i| i.viewport().close_requested())
    }

    fn poll_file_loader(&mut self, ctx: &egui::Context) {
        if self.file_open_blocked(ctx) {
            if self.file_loader.is_pending() && !self.allow_close && !self.modal_open() {
                ctx.request_repaint();
            }
            return;
        }
        if !self.file_loader.is_pending() {
            return;
        }
        let wake = ctx.clone();
        let tabs = &self.tabs;
        let event = self.file_loader.poll(
            |path| tabs.find_path(path).is_some(),
            move || wake.request_repaint(),
        );
        match event {
            Some(OpenEvent::File {
                path,
                result,
                reuse_initial_tab,
            }) => {
                match self.accept_loaded(&path, result, reuse_initial_tab) {
                    Ok(()) => self.focus_active(ctx),
                    Err(error) => self
                        .file_loader
                        .record_error(format!("{}: {error}", path.display())),
                }
                ctx.request_repaint();
            }
            Some(OpenEvent::BatchFinished { request, errors }) => {
                if let Some(request) = request {
                    self.acknowledge_request(&request);
                }
                if !errors.is_empty() {
                    self.tabs.active_mut().status = "Falha ao abrir arquivo(s)".into();
                    Self::show_error(&format!(
                        "Não foi possível abrir os seguintes arquivos:\n{}",
                        errors.join("\n")
                    ));
                }
                ctx.request_repaint();
            }
            None => {
                // Normally the worker wakes us immediately; this also handles
                // a disconnected channel if the worker terminates unexpectedly.
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            }
        }
    }

    fn acknowledge_request(&self, request: &std::path::Path) {
        if let Some(instance) = &self.instance
            && let Err(error) = instance.acknowledge(request)
        {
            eprintln!("ArkhPad: erro ao confirmar solicitação IPC: {error}");
        }
    }

    fn modal_open(&self) -> bool {
        self.settings_draft.is_some() || self.about.is_open()
    }

    fn open_dropped_files(&mut self, ctx: &egui::Context) {
        let blocked = self.file_open_blocked(ctx);
        let paths = self.file_drops.take_ready(blocked);
        // A canceled close or deferred edit needs another frame to drain the queue.
        if blocked && !self.allow_close && !self.modal_open() && self.file_drops.is_pending() {
            ctx.request_repaint();
        }
        self.open_paths(paths, false, ctx);
    }

    fn open_external_requests(&mut self, ctx: &egui::Context) {
        if !self.external_pending || self.file_loader.has_ipc() || self.file_open_blocked(ctx) {
            return;
        }
        self.external_pending = false;
        let Some(instance) = &self.instance else {
            return;
        };
        let requests = match instance.receive() {
            Ok(requests) => requests,
            Err(error) => {
                eprintln!("ArkhPad: erro ao receber arquivos externos: {error}");
                return;
            }
        };
        for (request, paths) in requests {
            if paths.is_empty() {
                self.acknowledge_request(&request);
            } else {
                // Keep the request on disk until all files have been handled.
                self.file_loader.enqueue(paths, false, Some(request));
                ctx.request_repaint();
            }
        }
    }

    fn write_preferences(&self, preferences: Preferences) -> std::io::Result<()> {
        self.preferences_path.as_deref().map_or_else(
            || {
                Err(std::io::Error::other(
                    "Diretório de configuração indisponível",
                ))
            },
            |path| preferences.save(path),
        )
    }

    fn persist_preferences(&mut self) {
        if let Err(error) = self.write_preferences(self.preferences) {
            eprintln!("ArkhPad: erro ao salvar preferências: {error}");
            self.tabs.active_mut().status = "Preferências não salvas".into();
        }
    }

    fn current_settings(&self) -> Preferences {
        let editing = &self.tabs.active().editing;
        Preferences {
            theme: self.theme,
            zoom: editing.zoom,
            wrap: editing.wrap,
            line_numbers: editing.line_numbers,
            syntax_enabled: editing.syntax_enabled,
            display_backend: self.preferences.display_backend,
        }
    }

    fn commit_settings(&mut self, preferences: Preferences) -> std::io::Result<()> {
        // A failed write must leave both the live settings and the draft intact.
        self.write_preferences(preferences)?;
        self.preferences = preferences;
        self.theme = preferences.theme;
        let editing = &mut self.tabs.active_mut().editing;
        editing.zoom = preferences.zoom;
        editing.wrap = preferences.wrap;
        editing.line_numbers = preferences.line_numbers;
        editing.syntax_enabled = preferences.syntax_enabled;
        Ok(())
    }

    fn show_settings(&mut self, ctx: &egui::Context) {
        let Some(draft) = &mut self.settings_draft else {
            return;
        };
        let action = settings::show(ctx, draft);
        let preferences = *draft;
        match action {
            SettingsAction::None => {}
            SettingsAction::Cancel => {
                self.settings_draft = None;
                ctx.request_repaint();
            }
            SettingsAction::Save => match self.commit_settings(preferences) {
                Ok(()) => {
                    self.settings_draft = None;
                    self.theme.apply(ctx);
                    ctx.request_repaint();
                }
                Err(error) => Self::show_error(&format!(
                    "Não foi possível salvar as configurações: {error}"
                )),
            },
        }
    }

    fn show_error(message: &str) {
        rfd::MessageDialog::new()
            .set_title("ArkhPad")
            .set_description(message)
            .set_level(rfd::MessageLevel::Error)
            .show();
    }

    fn save_tab(&mut self, index: usize, save_as: bool) -> bool {
        let doc = &self.tabs.items()[index].document;
        let path = if save_as || doc.path.is_none() {
            let name = if doc.path.is_none() {
                "documento.txt".into()
            } else {
                doc.file_name()
            };
            file_service::pick_save(&name)
        } else {
            doc.path.clone()
        };
        let Some(path) = path else {
            return false;
        };
        // Two independent buffers must never silently overwrite the same file.
        if self
            .tabs
            .find_path(&path)
            .is_some_and(|other| other != index)
        {
            Self::show_error("Este arquivo já está aberto em outra aba.");
            return false;
        }
        let tab = self.tabs.get_mut(index);
        match file_service::write(&path, tab.document.text()) {
            Ok(()) => {
                tab.document.mark_saved(path);
                tab.status = "Arquivo salvo".into();
                true
            }
            Err(error) => {
                tab.status = format!("Erro ao salvar: {error}");
                Self::show_error(&tab.status);
                false
            }
        }
    }

    fn confirm_discard(&mut self, index: usize) -> bool {
        let doc = &self.tabs.items()[index].document;
        if !doc.is_dirty() {
            return true;
        }
        match rfd::MessageDialog::new()
            .set_title("Alterações não salvas")
            .set_description(format!(
                "Deseja salvar as alterações em {} antes de continuar?",
                doc.file_name()
            ))
            .set_buttons(rfd::MessageButtons::YesNoCancel)
            .set_level(rfd::MessageLevel::Warning)
            .show()
        {
            rfd::MessageDialogResult::Yes => self.save_tab(index, false),
            rfd::MessageDialogResult::No => true,
            _ => false,
        }
    }

    fn focus_active(&mut self, ctx: &egui::Context) {
        self.reveal_active = true;
        let id = crate::ui::document_actions::editor_id(self.tabs.active().editing.generation);
        ctx.memory_mut(|memory| memory.request_focus(id));
        ctx.request_repaint();
    }

    fn activate(&mut self, index: usize, ctx: &egui::Context) {
        if index != self.tabs.active_index() {
            self.tabs.activate(index);
            self.focus_active(ctx);
        }
    }

    fn new_tab(&mut self, ctx: &egui::Context) {
        self.tabs.push(Document::default(), "Novo documento");
        self.focus_active(ctx);
    }

    fn close_tab(&mut self, index: usize, ctx: &egui::Context) {
        if self.confirm_discard(index) {
            let was_active = index == self.tabs.active_index();
            self.tabs.close(index);
            if was_active {
                self.focus_active(ctx);
            } else {
                ctx.request_repaint();
            }
        }
    }

    fn confirm_exit(&mut self, ctx: &egui::Context) -> bool {
        // Do not remove any tab until all confirmations succeed.
        for index in 0..self.tabs.items().len() {
            if !self.confirm_discard(index) {
                self.activate(index, ctx);
                return false;
            }
        }
        true
    }

    fn handle_action(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New => self.new_tab(ctx),
            Action::CloseTab => self.close_tab(self.tabs.active_index(), ctx),
            Action::NextTab => self.activate(self.tabs.adjacent(false), ctx),
            Action::PreviousTab => self.activate(self.tabs.adjacent(true), ctx),
            Action::Open => {
                if let Some(path) = file_service::pick_open() {
                    self.open_paths(vec![path], false, ctx);
                }
            }
            Action::Save => {
                self.save_tab(self.tabs.active_index(), false);
            }
            Action::SaveAs => {
                self.save_tab(self.tabs.active_index(), true);
            }
            Action::Exit => {
                if self.confirm_exit(ctx) {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Action::Edit(command) => {
                let editing = &mut self.tabs.active_mut().editing;
                editing.command(command, ctx);
                // Save only the preference explicitly changed by the user.
                // Switching tabs must not overwrite unrelated preferences.
                match command {
                    Command::ZoomIn | Command::ZoomOut | Command::ZoomReset => {
                        self.preferences.zoom = editing.zoom;
                    }
                    Command::Wrap => self.preferences.wrap = editing.wrap,
                    Command::LineNumbers => self.preferences.line_numbers = editing.line_numbers,
                    _ => return,
                }
                self.persist_preferences();
            }
            Action::DocumentEdit(command) => {
                self.pending_document_action =
                    Some((self.tabs.active().editing.generation, command));
                ctx.request_repaint();
            }
            Action::Settings => {
                self.settings_draft = Some(self.current_settings());
                ctx.memory_mut(|memory| memory.stop_text_input());
                ctx.request_repaint();
            }
            Action::About => {
                self.about.open();
                ctx.memory_mut(|memory| memory.stop_text_input());
                ctx.request_repaint();
            }
            Action::ToggleSyntax => {
                let editing = &mut self.tabs.active_mut().editing;
                editing.syntax_enabled = !editing.syntax_enabled;
                self.preferences.syntax_enabled = editing.syntax_enabled;
                self.persist_preferences();
                ctx.request_repaint();
            }
            Action::SetLanguage(language) => {
                self.tabs.active_mut().editing.language_override = language;
                ctx.request_repaint();
            }
            Action::SetTheme(theme) => {
                self.theme = theme;
                theme.apply(ctx);
                self.preferences.theme = theme;
                self.persist_preferences();
            }
        }
    }
}

impl eframe::App for ArkhPad {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.allow_close {
            return;
        }
        if !self.external_pending
            && !self.file_loader.has_ipc()
            && self.instance.as_ref().is_some_and(Instance::pending)
        {
            self.external_pending = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }
        if (self.external_pending || self.file_loader.is_pending()) && !self.modal_open() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.file_drops.capture(&ctx);
        self.open_startup_files(&ctx);
        // Execute menu actions on the next frame, after the popup has closed.
        let pending_document_action = self.pending_document_action.take();
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.confirm_exit(&ctx) {
                self.allow_close = true;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }
        if !self.modal_open()
            && let Some(action) = menu::shortcut(&ctx)
        {
            self.handle_action(action, &ctx);
        }
        if self.modal_open() {
            ui.disable();
        }
        let tab = self.tabs.active();
        if let Some(action) = menu::show(
            ui,
            self.theme,
            tab.editing.wrap,
            tab.editing.line_numbers,
            tab.editing.syntax_enabled,
            tab.document.text(),
            tab.editing.generation,
        ) {
            self.handle_action(action, &ctx);
        }
        // The menu may have opened the dialog in this same frame.
        if self.modal_open() && ui.is_enabled() {
            ui.disable();
        }
        let reveal_active = std::mem::take(&mut self.reveal_active);
        if let Some(action) = tabs::show(ui, &self.tabs, reveal_active) {
            match action {
                TabAction::New => self.new_tab(&ctx),
                TabAction::Activate(index) => self.activate(index, &ctx),
                TabAction::Close(index) => self.close_tab(index, &ctx),
            }
        }
        let tab = self.tabs.active_mut();
        tab.document.edit(|text| {
            let changed = tab.editing.toolbar(ui, text);
            ((), changed)
        });
        if let Some(action) = statusbar::show(
            ui,
            &tab.document,
            &tab.status,
            self.theme,
            &tab.editing,
            self.file_loader.is_pending(),
        ) {
            self.handle_action(action, &ctx);
        }
        let modal_open = self.modal_open();
        let tab = self.tabs.active_mut();
        if !modal_open
            && let Some((generation, command)) = pending_document_action
            && generation == tab.editing.generation
        {
            tab.editing.selection = None;
            command.dispatch(&ctx, generation);
        }
        let language = tab
            .editing
            .highlighting_language(tab.document.path.as_deref());
        text_editor::show(
            ui,
            &mut tab.document,
            &mut tab.editing,
            language,
            self.theme,
        );
        let dirty = if tab.document.is_dirty() { "*" } else { "" };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{dirty}{} - ArkhPad",
            tab.document.file_name()
        )));
        if !self.modal_open() && !self.allow_close {
            file_drop::show_hint(&ctx, self.theme);
        }
        self.show_settings(&ctx);
        self.about.show(&ctx, self.theme);
        // Process external files after editing this frame, without switching the
        // document underneath a pending edit or an open settings dialog.
        self.open_external_requests(&ctx);
        self.open_dropped_files(&ctx);
        self.poll_file_loader(&ctx);
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;

    fn load_path(app: &mut ArkhPad, path: PathBuf, reuse_initial: bool) -> std::io::Result<()> {
        use std::time::{Duration, Instant};
        app.file_loader.enqueue(vec![path], reuse_initial, None);
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut outcome = Ok(());
        while app.file_loader.is_pending() {
            assert!(
                Instant::now() < deadline,
                "Tempo limite da leitura assíncrona"
            );
            let tabs = &app.tabs;
            match app
                .file_loader
                .poll(|path| tabs.find_path(path).is_some(), || {})
            {
                Some(OpenEvent::File {
                    path,
                    result,
                    reuse_initial_tab,
                }) => {
                    outcome = app.accept_loaded(&path, result, reuse_initial_tab);
                }
                Some(OpenEvent::BatchFinished { .. }) => {}
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        }
        outcome
    }

    #[test]
    fn about_and_settings_block_external_opening() {
        let mut app = ArkhPad::default();
        assert!(!app.modal_open());
        app.about.open();
        assert!(app.modal_open());
        app.about.close();
        assert!(!app.modal_open());
        app.settings_draft = Some(app.current_settings());
        assert!(app.modal_open());
    }

    #[test]
    fn startup_files_preserve_preferences_and_do_not_duplicate_tabs() -> std::io::Result<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("arkhpad-startup-{}-{unique}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let result = (|| -> std::io::Result<()> {
            let first = dir.join("Olá mundo.txt");
            let second = dir.join("notas.md");
            let invalid = dir.join("invalid.txt");
            std::fs::write(&first, "Olá")?;
            std::fs::write(&second, "Outro")?;
            std::fs::write(&invalid, [0xff])?;
            let mut app = ArkhPad::default();
            app.tabs.active_mut().editing.zoom = 150;
            assert!(load_path(&mut app, dir.join("ausente.txt"), true).is_err());
            assert_eq!(app.tabs.items().len(), 1);
            load_path(&mut app, first.clone(), true)?;
            assert_eq!(app.tabs.items().len(), 1);
            assert_eq!(app.tabs.active().document.text(), "Olá");
            assert_eq!(app.tabs.active().editing.zoom, 150);
            load_path(&mut app, second, true)?;
            assert_eq!(app.tabs.items().len(), 2);
            assert!(load_path(&mut app, invalid, true).is_err());
            assert!(load_path(&mut app, dir.clone(), true).is_err());
            assert_eq!(app.tabs.items().len(), 2);
            load_path(&mut app, first, true)?;
            assert_eq!(app.tabs.items().len(), 2);
            assert_eq!(app.tabs.active().document.text(), "Olá");
            Ok(())
        })();
        let cleanup = std::fs::remove_dir_all(dir);
        result.and(cleanup)
    }

    #[test]
    fn external_paths_keep_unsaved_tabs_and_select_duplicates() -> std::io::Result<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("arkhpad-external-{}-{unique}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let result = (|| -> std::io::Result<()> {
            let path = dir.join("notas externas.txt");
            std::fs::write(&path, "Arquivo externo")?;
            let mut app = ArkhPad::default();
            app.tabs.active_mut().document.edit(|text| {
                *text = "Rascunho não salvo".into();
                ((), true)
            });
            load_path(&mut app, path.clone(), false)?;
            assert_eq!(app.tabs.items().len(), 2);
            assert_eq!(app.tabs.items()[0].document.text(), "Rascunho não salvo");
            assert!(app.tabs.items()[0].document.is_dirty());
            app.tabs.active_mut().document.edit(|text| {
                text.push_str(" alterado");
                ((), true)
            });
            app.tabs.activate(0);
            load_path(&mut app, path, false)?;
            assert_eq!(app.tabs.active_index(), 1);
            assert_eq!(app.tabs.items().len(), 2);
            assert_eq!(
                app.tabs.active().document.text(),
                "Arquivo externo alterado"
            );
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }

    #[test]
    fn loading_keeps_new_blank_or_edited_initial_tab_and_rechecks_duplicates() {
        let mut app = ArkhPad::default();
        let path = std::path::absolute("test.txt").expect("caminho absoluto");
        app.tabs.active_mut().document.edit(|text| {
            *text = "Rascunho durante leitura".into();
            ((), true)
        });
        let document = Document::from_file(path.clone(), "Conteúdo lido".into());
        app.accept_loaded(&path, Ok(Loaded::Document(document)), true)
            .expect("arquivo válido");
        assert_eq!(app.tabs.items().len(), 2);
        assert_eq!(
            app.tabs.items()[0].document.text(),
            "Rascunho durante leitura"
        );
        app.tabs.active_mut().document.edit(|text| {
            *text = "Alterado durante leitura".into();
            ((), true)
        });
        let duplicate = Document::from_file(path.clone(), "Conteúdo antigo".into());
        app.accept_loaded(&path, Ok(Loaded::Document(duplicate)), false)
            .expect("arquivo já aberto");
        assert_eq!(app.tabs.items().len(), 2);
        assert_eq!(
            app.tabs.active().document.text(),
            "Alterado durante leitura"
        );

        let mut app = ArkhPad::default();
        app.tabs.close(0);
        assert_ne!(app.tabs.active().editing.generation, 0);
        let document = Document::from_file(path.clone(), "Conteúdo lido".into());
        app.accept_loaded(&path, Ok(Loaded::Document(document)), true)
            .expect("arquivo válido");
        assert_eq!(app.tabs.items().len(), 2);
        assert!(app.tabs.items()[0].document.text().is_empty());
    }

    #[test]
    fn failed_settings_save_keeps_live_preferences_and_document() {
        let mut app = ArkhPad::default();
        app.tabs.active_mut().document.edit(|text| {
            *text = "Olá".into();
            ((), true)
        });
        let before = app.current_settings();
        let draft = Preferences {
            theme: Theme::CharmDark,
            zoom: 150,
            ..before
        };
        app.settings_draft = Some(draft);
        assert!(app.commit_settings(draft).is_err());
        assert_eq!(app.current_settings(), before);
        assert_eq!(app.preferences, Preferences::default());
        assert_eq!(app.settings_draft, Some(draft));
        assert_eq!(app.tabs.active().document.text(), "Olá");
    }

    #[test]
    fn saved_settings_update_only_active_tab_and_startup_defaults() -> std::io::Result<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("arkhpad-settings-{}-{unique}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let path = dir.join("preferences.conf");
        let mut app = ArkhPad {
            preferences_path: Some(path.clone()),
            ..ArkhPad::default()
        };
        app.tabs.active_mut().editing.zoom = 130;
        app.tabs.push(Document::default(), "Novo documento");
        app.tabs.active_mut().document.edit(|text| {
            *text = "Outro documento".into();
            ((), true)
        });
        let draft = Preferences {
            theme: Theme::CharmLight,
            zoom: 180,
            wrap: false,
            line_numbers: true,
            syntax_enabled: false,
            display_backend: crate::services::display_backend::DisplayBackend::Wayland,
        };
        let result = (|| -> std::io::Result<()> {
            app.commit_settings(draft)?;
            assert_eq!(app.current_settings(), draft);
            assert_eq!(Preferences::load(&path)?, draft);
            assert_eq!(app.tabs.items()[0].editing.zoom, 130);
            assert!(app.tabs.items()[0].editing.syntax_enabled);
            assert!(!app.tabs.active().editing.syntax_enabled);
            assert_eq!(app.tabs.active().document.text(), "Outro documento");
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }
}
