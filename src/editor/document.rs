use std::{
    cell::{Cell, OnceCell},
    path::PathBuf,
};

#[derive(Default)]
pub struct Document {
    text: String,
    statistics: OnceCell<Statistics>,
    dirty: Cell<Option<bool>>,
    pub path: Option<PathBuf>,
    saved_text: String,
}

impl Document {
    pub fn from_file(path: PathBuf, text: String) -> Self {
        Self {
            saved_text: text.clone(),
            text,
            path: Some(path),
            statistics: OnceCell::new(),
            dirty: Cell::new(Some(false)),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    // The editing operation reports whether the text changed. Native TextEdit
    // supplies Response::changed(); search replacement reports its own edits.
    // Merely borrowing the text for a frame must not invalidate statistics.
    pub fn edit<R>(&mut self, operation: impl FnOnce(&mut String) -> (R, bool)) -> R {
        let (result, changed) = operation(&mut self.text);
        if changed {
            self.statistics = OnceCell::new();
            self.dirty.set(None);
        }
        result
    }

    pub fn mark_saved(&mut self, path: PathBuf) {
        self.path = Some(path);
        self.saved_text.clone_from(&self.text);
        self.dirty.set(Some(false));
    }

    pub fn is_dirty(&self) -> bool {
        // Compare actual contents after edits, not just lengths or revisions:
        // undoing an edit back to the saved text must clear the dirty marker.
        if let Some(dirty) = self.dirty.get() {
            return dirty;
        }
        let dirty = self.text != self.saved_text;
        self.dirty.set(Some(dirty));
        dirty
    }

    pub fn file_name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Sem título".into())
    }

    pub fn line_count(&self) -> usize {
        self.statistics().lines
    }

    pub fn char_count(&self) -> usize {
        self.statistics().characters
    }

    pub fn position(&self, cursor: usize) -> (usize, usize) {
        self.statistics().position(&self.text, cursor)
    }

    fn statistics(&self) -> &Statistics {
        self.statistics.get_or_init(|| Statistics::new(&self.text))
    }
}

// Checkpoints are independent of font, wrapping and the rendered layout.
// Even a single extremely long line has bounded cursor lookup work.
const CHECKPOINT_CHARS: usize = 1024;

#[derive(Clone, Copy)]
struct Checkpoint {
    byte: usize,
    line: usize,
    column: usize,
}

struct Statistics {
    characters: usize,
    lines: usize,
    checkpoints: Vec<Checkpoint>,
    last_position: Cell<Option<(usize, (usize, usize))>>,
}

fn advance(line: &mut usize, column: &mut usize, character: char) {
    if character == '\n' {
        *line += 1;
        *column = 1;
    } else {
        *column += 1;
    }
}

impl Statistics {
    fn new(text: &str) -> Self {
        let mut line = 1;
        let mut column = 1;
        let mut checkpoints = vec![Checkpoint {
            byte: 0,
            line,
            column,
        }];
        let mut characters = 0_usize;
        for (index, (byte, character)) in text.char_indices().enumerate() {
            advance(&mut line, &mut column, character);
            characters = index + 1;
            if characters.is_multiple_of(CHECKPOINT_CHARS) {
                checkpoints.push(Checkpoint {
                    byte: byte + character.len_utf8(),
                    line,
                    column,
                });
            }
        }
        Self {
            characters,
            lines: line,
            checkpoints,
            last_position: Cell::new(None),
        }
    }

    fn position(&self, text: &str, cursor: usize) -> (usize, usize) {
        let cursor = cursor.min(self.characters);
        if let Some((previous, position)) = self.last_position.get()
            && previous == cursor
        {
            return position;
        }
        let checkpoint = self.checkpoints[cursor / CHECKPOINT_CHARS];
        let mut line = checkpoint.line;
        let mut column = checkpoint.column;
        for character in text[checkpoint.byte..]
            .chars()
            .take(cursor % CHECKPOINT_CHARS)
        {
            advance(&mut line, &mut column, character);
        }
        let position = (line, column);
        self.last_position.set(Some((cursor, position)));
        position
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_and_revert() {
        let mut doc = Document::default();
        assert!(!doc.is_dirty());
        doc.edit(|text| {
            text.push_str("Olá");
            ((), true)
        });
        assert!(doc.is_dirty());
        doc.mark_saved("test.txt".into());
        assert!(!doc.is_dirty());
        doc.edit(|text| {
            text.push('!');
            ((), true)
        });
        assert!(doc.is_dirty());
        assert_eq!(doc.edit(|text| (text.pop(), true)), Some('!'));
        assert!(!doc.is_dirty());
    }
    #[test]
    fn dirty_cache_tracks_same_size_edits_reverts_and_save() {
        let mut doc = Document::from_file("test.txt".into(), "Olá 😊".into());
        assert_eq!(doc.dirty.get(), Some(false));
        doc.edit(|text| {
            text.replace_range(0..1, "o");
            ((), true)
        });
        assert_eq!(doc.dirty.get(), None);
        assert!(doc.is_dirty());
        doc.edit(|_| ((), false));
        assert_eq!(doc.dirty.get(), Some(true));
        doc.edit(|text| {
            text.replace_range(0..1, "O");
            ((), true)
        });
        assert_eq!(doc.dirty.get(), None);
        assert!(!doc.is_dirty());
        doc.edit(|text| {
            text.push('!');
            ((), true)
        });
        doc.mark_saved("other.txt".into());
        assert_eq!(doc.dirty.get(), Some(false));
        assert!(!doc.is_dirty());
    }

    #[test]
    #[ignore = "diagnóstico local de desempenho, sem limite de tempo obrigatório"]
    fn dirty_cache_diagnostics() {
        use std::{hint::black_box, time::Instant};

        let doc = Document::from_file("test.txt".into(), "Olá 😊 ArkhPad\n".repeat(20_000));
        assert!(!doc.is_dirty());
        let start = Instant::now();
        for _ in 0..200 {
            assert!(black_box(doc.text()) == black_box(doc.saved_text.as_str()));
        }
        let sequential = start.elapsed();
        let start = Instant::now();
        for _ in 0..200 {
            assert!(!black_box(&doc).is_dirty());
        }
        let cached = start.elapsed();
        println!(
            "bytes={}, 200 dirty checks: sequential={sequential:?}, cached={cached:?}",
            doc.text().len()
        );
    }

    #[test]
    fn counts_include_trailing_empty_line() {
        let doc = Document {
            text: "Olá\n".into(),
            ..Default::default()
        };
        assert_eq!(doc.line_count(), 2);
        assert_eq!(doc.char_count(), 4);
    }

    fn reference_position(text: &str, cursor: usize) -> (usize, usize) {
        let mut line = 1;
        let mut column = 1;
        for character in text.chars().take(cursor) {
            if character == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        (line, column)
    }

    #[test]
    fn sparse_statistics_match_unicode_and_logical_lines() {
        let samples = [
            String::new(),
            "\r\nOlá 😊 e\u{301}\n".repeat(400),
            format!("{}\n", "é".repeat(CHECKPOINT_CHARS - 1)),
            "😊".repeat(CHECKPOINT_CHARS * 3),
        ];
        for text in samples {
            let doc = Document::from_file("test.txt".into(), text);
            let characters = doc.text().chars().count();
            assert_eq!(doc.char_count(), characters);
            assert_eq!(doc.line_count(), doc.text().split('\n').count());
            assert_eq!(
                doc.statistics().checkpoints.len(),
                characters / CHECKPOINT_CHARS + 1
            );
            for cursor in [
                0,
                1,
                CHECKPOINT_CHARS - 1,
                CHECKPOINT_CHARS,
                CHECKPOINT_CHARS + 1,
                CHECKPOINT_CHARS * 2,
                characters / 2,
                characters,
                usize::MAX,
            ] {
                let expected = reference_position(doc.text(), cursor);
                assert_eq!(doc.position(cursor), expected);
                assert_eq!(doc.position(cursor), expected);
            }
        }
    }

    #[test]
    fn statistics_survive_unchanged_frames_and_invalidate_same_size_edits() {
        let mut doc = Document::from_file("test.txt".into(), "a\né".into());
        assert_eq!(doc.position(3), (2, 2));
        assert_eq!(doc.char_count(), 3);
        assert_eq!(doc.line_count(), 2);
        doc.edit(|_| ((), false));
        assert!(doc.statistics.get().is_some());
        doc.mark_saved("new.txt".into());
        assert!(doc.statistics.get().is_some());
        assert_eq!(doc.statistics().last_position.get(), Some((3, (2, 2))));

        // Same byte length and character count, different logical lines.
        doc.edit(|text| {
            text.replace_range(1..2, "b");
            ((), true)
        });
        assert!(doc.statistics.get().is_none());
        assert_eq!(doc.position(3), (1, 4));
        assert_eq!(doc.line_count(), 1);
        assert_eq!(doc.char_count(), 3);
        // Same byte length, different Unicode character count.
        doc.edit(|text| {
            text.replace_range(2..4, "cd");
            ((), true)
        });
        assert_eq!(doc.char_count(), 4);
        assert_eq!(doc.position(usize::MAX), (1, 5));
        doc.edit(|text| {
            text.clear();
            ((), true)
        });
        assert_eq!(doc.char_count(), 0);
        assert_eq!(doc.line_count(), 1);
        assert_eq!(doc.position(usize::MAX), (1, 1));
    }

    #[test]
    #[ignore = "diagnóstico local de desempenho, sem limite de tempo obrigatório"]
    fn document_statistics_diagnostics() {
        use std::{hint::black_box, time::Instant};

        let doc = Document::from_file("test.txt".into(), "Olá 😊 ArkhPad\n".repeat(20_000));
        let characters = doc.text().chars().count();
        let start = Instant::now();
        assert_eq!(doc.char_count(), characters);
        let build = start.elapsed();
        let mut reference = Vec::new();
        let start = Instant::now();
        for offset in 0..200 {
            let text = black_box(doc.text());
            let cursor = black_box(characters - offset);
            reference.push(black_box((
                text.chars().count(),
                text.bytes().filter(|&b| b == b'\n').count() + 1,
                reference_position(text, cursor),
            )));
        }
        let sequential = start.elapsed();
        let mut cached = Vec::new();
        let start = Instant::now();
        for offset in 0..200 {
            let doc = black_box(&doc);
            let cursor = black_box(characters - offset);
            cached.push(black_box((
                doc.char_count(),
                doc.line_count(),
                doc.position(cursor),
            )));
        }
        let indexed = start.elapsed();
        assert_eq!(reference, cached);
        let payload = doc.statistics().checkpoints.len() * std::mem::size_of::<Checkpoint>();
        println!("bytes={}, characters={characters}", doc.text().len());
        println!("statistics_build={build:?}, checkpoint_payload={payload} B");
        println!("200 statistics lookups: sequential={sequential:?}, cached={indexed:?}");
    }
}
