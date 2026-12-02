use crate::editor::document::Document;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn pick_open() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            "Arquivos de texto",
            &["txt", "log", "md", "json", "ini", "conf"],
        )
        .pick_file()
}

pub fn pick_save(name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new().set_file_name(name).save_file()
}

pub fn read(path: PathBuf) -> io::Result<Document> {
    if !fs::metadata(&path)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "O caminho não é um arquivo regular",
        ));
    }
    let text = fs::read_to_string(&path)?;
    Ok(Document::from_file(path, text))
}

pub fn write(path: &Path, text: &str) -> io::Result<()> {
    fs::write(path, text)
}
