use super::document::Document;
use crate::ui::editing::Editing;
use std::path::Path;

pub struct Tab {
    pub document: Document,
    pub editing: Editing,
    pub status: String,
}

pub struct Tabs {
    items: Vec<Tab>,
    active: usize,
    next_id: u64,
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            items: vec![Tab {
                document: Document::default(),
                editing: Editing::default(),
                status: String::new(),
            }],
            active: 0,
            next_id: 1,
        }
    }
}

impl Tabs {
    pub fn items(&self) -> &[Tab] {
        &self.items
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn active(&self) -> &Tab {
        &self.items[self.active]
    }

    pub fn active_mut(&mut self) -> &mut Tab {
        &mut self.items[self.active]
    }

    pub fn get_mut(&mut self, index: usize) -> &mut Tab {
        &mut self.items[index]
    }

    pub fn activate(&mut self, index: usize) {
        if index < self.items.len() {
            self.active = index;
        }
    }

    pub fn push(&mut self, document: Document, status: &str) {
        let editing = self.active().editing.for_document(self.next_id);
        self.next_id += 1;
        self.items.push(Tab {
            document,
            editing,
            status: status.into(),
        });
        self.active = self.items.len() - 1;
    }

    pub fn close(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        // Always keep an editor available, even after closing the last tab.
        if self.items.len() == 1 {
            self.push(Document::default(), "Novo documento");
        }
        self.items.remove(index);
        if index < self.active {
            self.active -= 1;
        } else if self.active >= self.items.len() {
            self.active = self.items.len() - 1;
        }
    }

    pub fn adjacent(&self, backwards: bool) -> usize {
        let len = self.items.len();
        if backwards {
            (self.active + len - 1) % len
        } else {
            (self.active + 1) % len
        }
    }

    pub fn find_path(&self, path: &Path) -> Option<usize> {
        let canonical = path.canonicalize().ok();
        self.items.iter().position(|tab| {
            tab.document.path.as_deref().is_some_and(|other| {
                other == path
                    || canonical.as_ref().is_some_and(|resolved| {
                        other.canonicalize().ok().as_ref() == Some(resolved)
                    })
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_keep_independent_text_and_editor_ids() {
        let mut tabs = Tabs::default();
        tabs.active_mut().document.edit(|text| {
            text.push_str("Olá");
            ((), true)
        });
        tabs.active_mut().editing.zoom = 150;
        tabs.active_mut().editing.cursor = 2;
        assert_eq!(tabs.active().document.char_count(), 3);
        assert_eq!(tabs.active().document.position(2), (1, 3));
        tabs.push(Document::default(), "Novo documento");
        assert!(tabs.active().document.text().is_empty());
        assert_eq!(tabs.active().document.char_count(), 0);
        assert_eq!(tabs.active().document.position(2), (1, 1));
        assert_eq!(tabs.active().editing.zoom, 150);
        assert_eq!(tabs.active().editing.cursor, 0);
        assert_ne!(
            tabs.items()[0].editing.generation,
            tabs.active().editing.generation
        );
        tabs.active_mut().editing.zoom = 90;
        tabs.activate(0);
        assert_eq!(tabs.active().document.text(), "Olá");
        assert_eq!(tabs.active().document.char_count(), 3);
        assert_eq!(tabs.active().document.position(2), (1, 3));
        assert!(tabs.active().document.is_dirty());
        assert_eq!(tabs.active().editing.zoom, 150);
        assert_eq!(tabs.active().editing.cursor, 2);
    }

    #[test]
    fn closing_tabs_preserves_active_and_never_reuses_ids() {
        let mut tabs = Tabs::default();
        tabs.push(Document::default(), "");
        tabs.push(Document::default(), "");
        let id = tabs.active().editing.generation;
        tabs.close(0);
        assert_eq!(tabs.active().editing.generation, id);
        tabs.close(1);
        assert_eq!(tabs.active_index(), 0);
        tabs.close(0);
        assert_eq!(tabs.items().len(), 1);
        assert!(tabs.active().editing.generation > id);
    }

    #[test]
    fn cycle_and_duplicate_path() {
        let mut tabs = Tabs::default();
        tabs.push(Document::from_file("test.txt".into(), "text".into()), "");
        assert_eq!(tabs.find_path(Path::new("test.txt")), Some(1));
        assert_eq!(tabs.adjacent(false), 0);
        tabs.activate(0);
        assert_eq!(tabs.adjacent(true), 1);
    }
}
