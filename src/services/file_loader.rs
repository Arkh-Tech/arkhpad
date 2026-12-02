//! FIFO document loading. Only the UI thread owns tabs; the worker owns a path
//! and returns a document (including its saved snapshot) through a channel.
use super::file_service;
use crate::editor::document::Document;
use std::{
    collections::VecDeque,
    io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

pub enum Loaded {
    AlreadyOpen,
    Document(Document),
}

pub enum OpenEvent {
    File {
        path: PathBuf,
        result: io::Result<Loaded>,
        reuse_initial_tab: bool,
    },
    BatchFinished {
        request: Option<PathBuf>,
        errors: Vec<String>,
    },
}

struct Batch {
    paths: VecDeque<PathBuf>,
    reuse_initial_tab: bool,
    request: Option<PathBuf>,
    errors: Vec<String>,
}

struct Reading {
    path: PathBuf,
    result: mpsc::Receiver<io::Result<Document>>,
}

#[derive(Default)]
pub struct FileLoader {
    batches: VecDeque<Batch>,
    reading: Option<Reading>,
}

impl FileLoader {
    pub fn enqueue(
        &mut self,
        paths: Vec<PathBuf>,
        reuse_initial_tab: bool,
        request: Option<PathBuf>,
    ) {
        if paths.is_empty() && request.is_none() {
            return;
        }
        self.batches.push_back(Batch {
            paths: paths.into(),
            reuse_initial_tab,
            request,
            errors: Vec::new(),
        });
    }

    pub fn is_pending(&self) -> bool {
        !self.batches.is_empty()
    }

    pub fn has_ipc(&self) -> bool {
        self.batches.iter().any(|batch| batch.request.is_some())
    }

    pub fn record_error(&mut self, message: String) {
        if let Some(batch) = self.batches.front_mut() {
            batch.errors.push(message);
        }
    }

    // At most one completed file is handed to the UI per call. Never wait for
    // a worker or join it on the UI thread, including on application exit.
    pub fn poll(
        &mut self,
        is_open: impl FnOnce(&Path) -> bool,
        wake: impl FnOnce() + Send + 'static,
    ) -> Option<OpenEvent> {
        let batch = self.batches.front_mut()?;
        let reuse_initial_tab = batch.reuse_initial_tab;
        if let Some(reading) = &self.reading {
            let result = match reading.result.try_recv() {
                Ok(result) => result.map(Loaded::Document),
                Err(mpsc::TryRecvError::Empty) => return None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Err(io::Error::other("A tarefa de leitura foi interrompida"))
                }
            };
            let reading = self.reading.take()?;
            return Some(OpenEvent::File {
                path: reading.path,
                result,
                reuse_initial_tab,
            });
        }
        let Some(path) = batch.paths.pop_front() else {
            let batch = self.batches.pop_front()?;
            return Some(OpenEvent::BatchFinished {
                request: batch.request,
                errors: batch.errors,
            });
        };
        let path = match std::path::absolute(&path) {
            Ok(absolute) => absolute,
            Err(error) => {
                return Some(OpenEvent::File {
                    path,
                    result: Err(error),
                    reuse_initial_tab,
                });
            }
        };
        // Skip reading existing buffers; they may contain unsaved changes or
        // refer to a file that no longer exists on disk.
        if is_open(&path) {
            return Some(OpenEvent::File {
                path,
                result: Ok(Loaded::AlreadyOpen),
                reuse_initial_tab,
            });
        }
        let (sender, result) = mpsc::channel();
        let worker_path = path.clone();
        match thread::Builder::new()
            .name("arkhpad-file-read".into())
            .spawn(move || {
                let _ = sender.send(file_service::read(worker_path));
                wake();
            }) {
            Ok(_worker) => {
                self.reading = Some(Reading { path, result });
                None
            }
            Err(error) => Some(OpenEvent::File {
                path,
                result: Err(error),
                reuse_initial_tab,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn reads_in_order_and_reports_invalid_utf8_without_stopping_batch() -> io::Result<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("arkhpad-loader-{}-{unique}", std::process::id()));
        std::fs::create_dir(&dir)?;
        let result = (|| -> io::Result<()> {
            let first = dir.join("Olá.txt");
            let invalid = dir.join("invalid.txt");
            let last = dir.join("last.txt");
            std::fs::write(&first, "Olá")?;
            std::fs::write(&invalid, [0xff])?;
            std::fs::write(&last, "Último")?;
            let request = dir.join("request.ipc");
            let mut loader = FileLoader::default();
            loader.enqueue(
                vec![first.clone(), invalid.clone(), last.clone()],
                true,
                Some(request.clone()),
            );
            assert!(loader.has_ipc());
            let (wake, notifications) = mpsc::channel();
            let mut files = Vec::new();
            let deadline = Instant::now() + Duration::from_secs(5);
            while loader.is_pending() {
                assert!(
                    Instant::now() < deadline,
                    "Tempo limite do teste de leitura"
                );
                let wake = wake.clone();
                match loader.poll(
                    |_| false,
                    move || {
                        let _ = wake.send(());
                    },
                ) {
                    Some(OpenEvent::File {
                        path,
                        result,
                        reuse_initial_tab,
                    }) => {
                        assert!(reuse_initial_tab);
                        match result {
                            Ok(Loaded::Document(doc)) => {
                                assert!(!doc.is_dirty());
                                files.push((path, doc.text().to_owned()));
                            }
                            Ok(Loaded::AlreadyOpen) => panic!("Arquivo inesperadamente aberto"),
                            Err(error) => {
                                assert_eq!(path, invalid);
                                assert_eq!(error.kind(), io::ErrorKind::InvalidData);
                                loader.record_error(error.to_string());
                            }
                        }
                        assert!(loader.has_ipc());
                    }
                    Some(OpenEvent::BatchFinished {
                        request: received,
                        errors,
                    }) => {
                        assert_eq!(received, Some(request.clone()));
                        assert_eq!(errors.len(), 1);
                    }
                    None => {
                        notifications
                            .recv_timeout(Duration::from_secs(2))
                            .map_err(io::Error::other)?;
                    }
                }
            }
            assert_eq!(
                files,
                [(first, String::from("Olá")), (last, String::from("Último"))]
            );
            assert!(!loader.has_ipc());
            Ok(())
        })();
        result.and(std::fs::remove_dir_all(dir))
    }

    #[test]
    fn duplicate_does_not_start_a_read_and_keeps_batch_order() {
        let mut loader = FileLoader::default();
        let path = std::path::absolute("existing.txt").expect("caminho absoluto");
        loader.enqueue(vec![path.clone()], false, None);
        let event = loader.poll(
            |candidate| candidate == path.as_path(),
            || {
                panic!("Não deve iniciar leitura para arquivo aberto");
            },
        );
        assert!(matches!(
            event,
            Some(OpenEvent::File {
                path: received,
                result: Ok(Loaded::AlreadyOpen),
                reuse_initial_tab: false,
            }) if received == path
        ));
        assert!(matches!(
            loader.poll(|_| false, || {}),
            Some(OpenEvent::BatchFinished { .. })
        ));
        assert!(!loader.is_pending());
    }
}
