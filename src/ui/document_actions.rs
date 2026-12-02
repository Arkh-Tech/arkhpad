use eframe::egui;

#[derive(Clone, Copy)]
pub enum DocumentAction {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
}

pub fn editor_id(generation: u64) -> egui::Id {
    egui::Id::unique(("arkhpad_document", generation))
}

#[derive(Default)]
pub struct Availability {
    pub undo: bool,
    pub redo: bool,
    pub selection: bool,
    pub delete: bool,
    pub select_all: bool,
}

// Only inspect (and clone) the history while the Edit menu is open.
pub fn availability(ctx: &egui::Context, generation: u64, text: &str) -> Availability {
    let mut result = Availability {
        select_all: !text.is_empty(),
        ..Default::default()
    };
    if let Some(state) = egui::widgets::text_edit::TextEditState::load(ctx, editor_id(generation))
        && let Some(range) = state.cursor.char_range()
    {
        let cursor: usize = range.primary.index.into();
        result.selection = !text.is_empty() && !range.is_empty();
        result.delete = result.selection || cursor < text.chars().count();
        let current = (range, text.to_owned());
        let undoer = state.undoer();
        result.undo = undoer.has_undo(&current);
        result.redo = undoer.has_redo(&current);
    }
    result
}

impl DocumentAction {
    fn event(self) -> Option<egui::Event> {
        use egui::{Event, Key, Modifiers};
        let (key, modifiers) = match self {
            Self::Undo => (Key::Z, Modifiers::COMMAND),
            Self::Redo => (Key::Y, Modifiers::COMMAND),
            Self::Delete => (Key::Delete, Modifiers::NONE),
            Self::SelectAll => (Key::A, Modifiers::COMMAND),
            Self::Copy => return Some(Event::Copy),
            Self::Cut => return Some(Event::Cut),
            Self::Paste => return None,
        };
        Some(Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        })
    }

    // Dispatch after the toolbar, before the document TextEdit is rendered.
    // Native TextEdit events preserve its selection and undo/redo history.
    pub fn dispatch(self, ctx: &egui::Context, generation: u64) {
        let id = editor_id(generation);
        ctx.memory_mut(|memory| memory.request_focus(id));
        if let Some(event) = self.event() {
            ctx.input_mut(|input| input.events.push(event));
        } else {
            // The backend reads the OS clipboard and emits a native Paste event.
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_actions_use_native_events() {
        assert!(matches!(
            DocumentAction::Copy.event(),
            Some(egui::Event::Copy)
        ));
        assert!(matches!(
            DocumentAction::Cut.event(),
            Some(egui::Event::Cut)
        ));
        assert!(DocumentAction::Paste.event().is_none());
    }

    #[test]
    fn select_all_and_delete_use_editor_keys() {
        assert!(matches!(
            DocumentAction::SelectAll.event(),
            Some(egui::Event::Key {
                key: egui::Key::A,
                pressed: true,
                ..
            })
        ));
        assert!(matches!(
            DocumentAction::Delete.event(),
            Some(egui::Event::Key {
                key: egui::Key::Delete,
                pressed: true,
                ..
            })
        ));
    }
}
