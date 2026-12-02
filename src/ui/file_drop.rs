use crate::themes::Theme;
use eframe::egui;
use std::path::PathBuf;

#[derive(Default)]
pub struct FileDrops {
    pending: Vec<PathBuf>,
}

impl FileDrops {
    pub fn capture(&mut self, ctx: &egui::Context) {
        ctx.input_mut(|input| self.capture_raw(&mut input.raw));
    }

    fn capture_raw(&mut self, raw: &mut egui::RawInput) {
        // Consume the native file handles once; reuse the existing file reader.
        self.pending.extend(
            std::mem::take(&mut raw.dropped_files)
                .into_iter()
                .map(|file| file.path().to_path_buf()),
        );
    }

    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn take_ready(&mut self, blocked: bool) -> Vec<PathBuf> {
        if blocked {
            Vec::new()
        } else {
            std::mem::take(&mut self.pending)
        }
    }
}

pub fn show_hint(ctx: &egui::Context, theme: Theme) {
    if !ctx.input(|input| !input.raw.hovered_files.is_empty()) {
        return;
    }
    // Paint only: the overlay does not create widgets or steal editor focus.
    let rect = ctx.content_rect().shrink(4.0);
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("arkhpad_file_drop_hint"),
    ));
    let accent = theme.accent_color();
    let style = ctx.global_style();
    let visuals = &style.visuals;
    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(2.0, accent),
        egui::StrokeKind::Inside,
    );
    let card =
        egui::Rect::from_center_size(rect.center(), egui::vec2(300.0_f32.min(rect.width()), 76.0));
    painter.rect_filled(card, 8.0, visuals.panel_fill);
    painter.rect_stroke(
        card,
        8.0,
        egui::Stroke::new(1.0, accent),
        egui::StrokeKind::Inside,
    );
    painter.text(
        card.center() - egui::vec2(0.0, 10.0),
        egui::Align2::CENTER_CENTER,
        "Solte os arquivos aqui",
        egui::FontId::proportional(17.0),
        visuals.text_color(),
    );
    painter.text(
        card.center() + egui::vec2(0.0, 13.0),
        egui::Align2::CENTER_CENTER,
        "Abrir em abas do ArkhPad",
        egui::FontId::proportional(12.0),
        accent,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::Path, sync::Arc};

    #[derive(Debug)]
    struct TestFile(PathBuf);

    impl egui::DroppedFile for TestFile {
        fn path(&self) -> &Path {
            &self.0
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            panic!("A captura não deve ler o conteúdo do arquivo");
        }
    }

    #[test]
    fn captures_all_paths_once_without_reading_content() {
        let paths = [PathBuf::from("Olá mundo.txt"), PathBuf::from("notas.md")];
        let mut raw = egui::RawInput::default();
        for path in &paths {
            raw.dropped_files.push(Arc::new(TestFile(path.clone())));
        }
        let mut drops = FileDrops::default();
        drops.capture_raw(&mut raw);
        drops.capture_raw(&mut raw);
        assert!(raw.dropped_files.is_empty());
        assert_eq!(drops.take_ready(false), paths);
        assert!(!drops.is_pending());
    }

    #[test]
    fn keeps_multiple_drops_pending_until_modal_closes() {
        let mut raw = egui::RawInput::default();
        let mut drops = FileDrops::default();
        for name in ["primeiro.txt", "segundo.txt"] {
            raw.dropped_files.push(Arc::new(TestFile(name.into())));
            drops.capture_raw(&mut raw);
            assert!(drops.take_ready(true).is_empty());
        }
        assert!(drops.is_pending());
        assert_eq!(
            drops.take_ready(false),
            [PathBuf::from("primeiro.txt"), PathBuf::from("segundo.txt")]
        );
        assert!(drops.take_ready(false).is_empty());
    }
}
