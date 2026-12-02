use super::{
    document_actions::{self, DocumentAction},
    editing::Command,
};
use crate::{syntax::Language, themes::Theme};
use eframe::egui;

#[derive(Clone, Copy)]
pub enum Action {
    New,
    CloseTab,
    NextTab,
    PreviousTab,
    Open,
    Save,
    SaveAs,
    Exit,
    Settings,
    About,
    SetTheme(Theme),
    SetLanguage(Option<Language>),
    ToggleSyntax,
    Edit(Command),
    DocumentEdit(DocumentAction),
}

const MENU_WIDTH: f32 = 240.0;

// Group icon and label before the flexible shortcut column. Unlike left_text,
// this keeps the label next to the icon instead of centering it in the row.
fn menu_item<'a>(icon: &'a str, label: &'a str, shortcut: &'a str) -> egui::Button<'a> {
    use egui::AtomExt as _;
    let icon = icon.atom_size(egui::vec2(16.0, 16.0));
    egui::Button::new((icon, label))
        .gap(6.0)
        .shortcut_text(shortcut)
        .min_size(egui::vec2(MENU_WIDTH, 22.0))
        .frame(true)
        .frame_when_inactive(false)
        .stroke(egui::Stroke::NONE)
}

pub fn show(
    ui: &mut egui::Ui,
    theme: Theme,
    wrap: bool,
    line_numbers: bool,
    syntax_enabled: bool,
    text: &str,
    generation: u64,
) -> Option<Action> {
    let mut action = None;
    egui::Panel::top("menu").show(ui, |ui| {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Arquivo", |ui| {
                ui.set_min_width(MENU_WIDTH);
                for (icon, label, shortcut, item) in [
                    ("+", "Nova aba", "Ctrl+N", Action::New),
                    ("↗", "Abrir", "Ctrl+O", Action::Open),
                    ("▣", "Salvar", "Ctrl+S", Action::Save),
                    ("⇩", "Salvar como", "Ctrl+Shift+S", Action::SaveAs),
                    ("×", "Fechar aba", "Ctrl+W", Action::CloseTab),
                    ("⚙", "Configurações", "", Action::Settings),
                    ("×", "Sair", "", Action::Exit),
                ] {
                    if matches!(item, Action::Settings | Action::Exit) {
                        ui.separator();
                    }
                    if ui.add(menu_item(icon, label, shortcut)).clicked() {
                        action = Some(item);
                        ui.close();
                    }
                }
            });
            ui.menu_button("Editar", |ui| {
                let available = document_actions::availability(ui.ctx(), generation, text);
                ui.set_min_width(MENU_WIDTH);
                for (icon, label, shortcut, command, enabled, separator) in [
                    (
                        "↶",
                        "Desfazer",
                        "Ctrl+Z",
                        DocumentAction::Undo,
                        available.undo,
                        false,
                    ),
                    (
                        "↷",
                        "Refazer",
                        "Ctrl+Y",
                        DocumentAction::Redo,
                        available.redo,
                        false,
                    ),
                    (
                        "✂",
                        "Recortar",
                        "Ctrl+X",
                        DocumentAction::Cut,
                        available.selection,
                        true,
                    ),
                    (
                        "⎘",
                        "Copiar",
                        "Ctrl+C",
                        DocumentAction::Copy,
                        available.selection,
                        false,
                    ),
                    ("▣", "Colar", "Ctrl+V", DocumentAction::Paste, true, false),
                    (
                        "×",
                        "Excluir",
                        "Del",
                        DocumentAction::Delete,
                        available.delete,
                        false,
                    ),
                    (
                        "≡",
                        "Selecionar tudo",
                        "Ctrl+A",
                        DocumentAction::SelectAll,
                        available.select_all,
                        true,
                    ),
                ] {
                    if separator {
                        ui.separator();
                    }
                    let button = menu_item(icon, label, shortcut);
                    if ui.add_enabled(enabled, button).clicked() {
                        action = Some(Action::DocumentEdit(command));
                        ui.close();
                    }
                }
                ui.separator();
                for (icon, label, shortcut, command) in [
                    ("⌕", "Localizar", "Ctrl+F", Command::Find),
                    ("⇄", "Substituir", "Ctrl+H", Command::Replace),
                    ("→", "Ir para linha", "Ctrl+G", Command::Go),
                ] {
                    if ui.add(menu_item(icon, label, shortcut)).clicked() {
                        action = Some(Action::Edit(command));
                        ui.close();
                    }
                }
            });
            ui.menu_button("Exibir", |ui| {
                ui.set_min_width(MENU_WIDTH);
                for (icon, label, shortcut, command) in [
                    ("+", "Aumentar zoom", "Ctrl++", Command::ZoomIn),
                    ("−", "Diminuir zoom", "Ctrl+-", Command::ZoomOut),
                    ("↺", "Restaurar zoom", "Ctrl+0", Command::ZoomReset),
                ] {
                    if ui.add(menu_item(icon, label, shortcut)).clicked() {
                        action = Some(Action::Edit(command));
                        ui.close();
                    }
                }
                ui.separator();
                let button = menu_item(
                    "↵",
                    "Quebra automática de linha",
                    if wrap { "✓" } else { "" },
                )
                .selected(wrap)
                .frame_when_inactive(wrap);
                if ui
                    .add(button)
                    .on_hover_text("Ajusta o texto à largura da janela, sem modificar o arquivo.")
                    .clicked()
                {
                    action = Some(Action::Edit(Command::Wrap));
                    ui.close();
                }
                let button = menu_item(
                    "#",
                    "Numeração de linhas",
                    if line_numbers { "✓" } else { "" },
                )
                .selected(line_numbers)
                .frame_when_inactive(line_numbers);
                if ui.add(button).clicked() {
                    action = Some(Action::Edit(Command::LineNumbers));
                    ui.close();
                }
                let button = menu_item(
                    "<>",
                    "Realce de sintaxe",
                    if syntax_enabled { "✓" } else { "" },
                )
                .selected(syntax_enabled)
                .frame_when_inactive(syntax_enabled);
                if ui
                    .add(button)
                    .on_hover_text("Ativa ou desativa as cores na aba atual.")
                    .clicked()
                {
                    action = Some(Action::ToggleSyntax);
                    ui.close();
                }
                ui.separator();
                if let Some(item) = theme_choices(ui, theme) {
                    action = Some(Action::SetTheme(item));
                }
            });
            ui.menu_button("Ajuda", |ui| {
                ui.set_min_width(MENU_WIDTH);
                if ui.add(menu_item("ⓘ", "Sobre o ArkhPad", "")).clicked() {
                    action = Some(Action::About);
                    ui.close();
                }
            });
        });
    });
    action
}

// Both the View menu and the status bar use the same theme choices.
pub(super) fn theme_choices(ui: &mut egui::Ui, theme: Theme) -> Option<Theme> {
    ui.set_min_width(MENU_WIDTH);
    let mut choice = None;
    for item in Theme::ALL {
        if item == Theme::CharmLight {
            ui.separator();
        }
        let icon = match item {
            Theme::Light | Theme::CharmLight => "☼",
            Theme::Dark | Theme::CharmDark => "☾",
        };
        let selected = theme == item;
        // Reserve identical columns for the swatch and check in every row.
        let accent = item.accent_color();
        let swatch = egui::Atom::paint(egui::vec2(12.0, 16.0), move |ui, args| {
            ui.painter().circle_filled(args.rect.center(), 4.5, accent);
        });
        let check = egui::Atom::paint(egui::vec2(14.0, 16.0), move |ui, args| {
            if selected {
                let center = args.rect.center();
                let stroke = egui::Stroke::new(1.5, accent);
                let middle = center + egui::vec2(-1.0, 3.0);
                ui.painter()
                    .line_segment([center + egui::vec2(-4.0, 0.0), middle], stroke);
                ui.painter()
                    .line_segment([middle, center + egui::vec2(4.0, -3.0)], stroke);
            }
        });
        let button = menu_item(icon, item.label(), "")
            .right_text((swatch, check))
            .selected(selected)
            .frame_when_inactive(selected);
        if ui.add(button).clicked() {
            choice = Some(item);
            ui.close();
        }
    }
    choice
}

pub fn shortcut(ctx: &egui::Context) -> Option<Action> {
    use egui::{Key, Modifiers};
    ctx.input_mut(|i| {
        let ctrl = Modifiers::CTRL;
        let shift = Modifiers {
            ctrl: true,
            shift: true,
            ..Modifiers::NONE
        };
        if i.consume_key(shift, Key::Tab) {
            return Some(Action::PreviousTab);
        }
        if i.consume_key(ctrl, Key::Tab) {
            return Some(Action::NextTab);
        }
        if i.consume_key(shift, Key::S) {
            return Some(Action::SaveAs);
        }
        for (key, action) in [
            (Key::N, Action::New),
            (Key::T, Action::New),
            (Key::W, Action::CloseTab),
            (Key::O, Action::Open),
            (Key::S, Action::Save),
            (Key::F, Action::Edit(Command::Find)),
            (Key::H, Action::Edit(Command::Replace)),
            (Key::G, Action::Edit(Command::Go)),
            (Key::Minus, Action::Edit(Command::ZoomOut)),
            (Key::Num0, Action::Edit(Command::ZoomReset)),
            (Key::Plus, Action::Edit(Command::ZoomIn)),
        ] {
            if i.consume_key(ctrl, key) {
                return Some(action);
            }
        }
        wheel_zoom(&mut i.events).map(Action::Edit)
    })
}

// Use raw wheel events, not the smoothed zoom factor that persists across frames.
fn wheel_zoom(events: &mut Vec<egui::Event>) -> Option<Command> {
    let mut delta_y = 0.0;
    events.retain(|event| {
        if let egui::Event::MouseWheel {
            delta, modifiers, ..
        } = event
            && modifiers.ctrl
            && !modifiers.shift
            && !modifiers.alt
            && delta.y.is_finite()
            && delta.y != 0.0
        {
            delta_y += delta.y;
            false
        } else {
            true
        }
    });
    if delta_y > 0.0 {
        Some(Command::ZoomIn)
    } else if delta_y < 0.0 {
        Some(Command::ZoomOut)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel(x: f32, y: f32, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(x, y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers,
        }
    }

    #[test]
    fn ctrl_wheel_zooms_once_and_consumes_event() {
        let mut events = vec![wheel(0.0, 1.0, egui::Modifiers::CTRL)];
        assert!(matches!(wheel_zoom(&mut events), Some(Command::ZoomIn)));
        assert!(events.is_empty());
        assert!(wheel_zoom(&mut events).is_none());

        events.push(wheel(0.0, -1.0, egui::Modifiers::CTRL));
        assert!(matches!(wheel_zoom(&mut events), Some(Command::ZoomOut)));
        assert!(events.is_empty());
    }

    #[test]
    fn ordinary_and_horizontal_scroll_are_preserved() {
        let mut events = vec![
            wheel(0.0, 1.0, egui::Modifiers::NONE),
            wheel(1.0, 0.0, egui::Modifiers::CTRL),
            wheel(0.0, 0.0, egui::Modifiers::CTRL),
        ];
        assert!(wheel_zoom(&mut events).is_none());
        assert_eq!(events.len(), 3);
    }
}
