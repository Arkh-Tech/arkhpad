use std::path::PathBuf;

#[derive(Default)]
pub struct Document {
    pub text: String,
    pub path: Option<PathBuf>,
    saved_text: String,
}

impl Document {
    pub fn from_file(path: PathBuf, text: String) -> Self {
        Self {
            saved_text: text.clone(),
            text,
            path: Some(path),
        }
    }

    pub fn mark_saved(&mut self, path: PathBuf) {
        self.path = Some(path);
        self.saved_text.clone_from(&self.text);
    }

    pub fn is_dirty(&self) -> bool {
        self.text != self.saved_text
    }

    pub fn file_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Sem título".into())
    }

    pub fn line_count(&self) -> usize {
        self.text.bytes().filter(|&b| b == b'\n').count() + 1
    }

    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_and_revert() {
        let mut doc = Document::default();
        assert!(!doc.is_dirty());
        doc.text.push_str("Olá");
        assert!(doc.is_dirty());
        doc.mark_saved("test.txt".into());
        assert!(!doc.is_dirty());
        doc.text.push('!');
        assert!(doc.is_dirty());
        doc.text.pop();
        assert!(!doc.is_dirty());
    }
    #[test]
    fn counts_include_trailing_empty_line() {
        let mut doc = Document::default();
        doc.text = "Olá\n".into();
        assert_eq!(doc.line_count(), 2);
        assert_eq!(doc.char_count(), 4);
    }
}
