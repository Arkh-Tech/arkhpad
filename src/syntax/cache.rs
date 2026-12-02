//! Per-tab asynchronous lexical analysis. The UI owns the current key;
//! workers own immutable snapshots and never touch the editor or its buffer.
use super::{
    Language, Span,
    highlighter::{MAX_BYTES, analyze},
};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

const DEBOUNCE_BYTES: usize = 16 * 1024;
const EDIT_DELAY: Duration = Duration::from_millis(100);
// A worker normally wakes the UI itself. This also handles a disconnected
// worker without forcing a continuous repaint loop.
const POLL_DELAY: Duration = Duration::from_millis(250);

#[derive(Clone, PartialEq, Eq)]
struct Key {
    language: Language,
    text: Arc<str>,
}

impl Key {
    fn matches(&self, language: Language, text: &str) -> bool {
        self.language == language && self.text.as_ref() == text
    }
}

type Job = (Key, mpsc::Receiver<Vec<Span>>);

#[derive(Default)]
pub(crate) struct Cache {
    key: Option<Key>,
    ready: Option<Vec<Span>>,
    deadline: Option<Instant>,
    running: Option<Job>,
}

impl Cache {
    fn set_key(&mut self, language: Language, text: &str, now: Instant) {
        if self
            .key
            .as_ref()
            .is_some_and(|key| key.matches(language, text))
        {
            return;
        }
        let delay = if text.len() >= DEBOUNCE_BYTES
            && self
                .key
                .as_ref()
                .is_some_and(|key| key.language == language)
        {
            EDIT_DELAY
        } else {
            Duration::ZERO
        };
        let snapshot = self
            .key
            .as_ref()
            .filter(|key| key.text.as_ref() == text)
            .map_or_else(|| Arc::from(text), |key| Arc::clone(&key.text));
        self.key = Some(Key {
            language,
            text: snapshot,
        });
        self.ready = None;
        self.deadline = Some(now + delay);
    }

    fn poll(&mut self) {
        let Some((key, receiver)) = &self.running else {
            return;
        };
        match receiver.try_recv() {
            Ok(spans) => {
                if self.key.as_ref() == Some(key) {
                    self.ready = Some(spans);
                }
                self.running = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                // Keep the current document editable without retrying a failed
                // analysis every frame. A change of key permits another try.
                if self.key.as_ref() == Some(key) {
                    self.ready = Some(Vec::new());
                }
                self.running = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    pub fn preview(
        &mut self,
        language: Language,
        text: &str,
        now: Instant,
        wake: impl FnOnce() + Send + 'static,
    ) -> (&[Span], Option<Duration>) {
        if language == Language::Plain || text.is_empty() || text.len() > MAX_BYTES {
            self.key = None;
            self.ready = None;
            self.deadline = None;
            self.poll();
            return (&[], None);
        }
        // Invalidate before polling: old byte offsets must never be used for
        // a changed UTF-8 buffer, even if the worker finished just now.
        self.set_key(language, text, now);
        self.poll();
        if self.ready.is_some() {
            return (self.ready.as_deref().unwrap_or_default(), None);
        }
        if let Some(delay) = self
            .deadline
            .and_then(|deadline| deadline.checked_duration_since(now))
            && !delay.is_zero()
        {
            return (&[], Some(delay));
        }
        if self.running.is_some() {
            return (&[], Some(POLL_DELAY));
        }
        let key = self.key.as_ref().expect("syntax key").clone();
        let work = key.clone();
        let (sender, receiver) = mpsc::channel();
        match std::thread::Builder::new()
            .name("arkhpad-syntax".into())
            .spawn(move || {
                let spans = analyze(work.language, &work.text);
                if sender.send(spans).is_ok() {
                    wake();
                }
            }) {
            Ok(_) => {
                self.running = Some((key, receiver));
                (&[], Some(POLL_DELAY))
            }
            Err(error) => {
                eprintln!("ArkhPad: não foi possível iniciar o realce auxiliar: {error}");
                self.ready = Some(Vec::new());
                (&[], None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::Kind;

    #[test]
    fn worker_returns_exact_tokens_and_reuses_cache() {
        let mut cache = Cache::default();
        let text = "let nome = \"Olá\";";
        let (sender, receiver) = mpsc::channel();
        let (spans, _) = cache.preview(Language::Rust, text, Instant::now(), move || {
            let _ = sender.send(());
        });
        assert!(spans.is_empty());
        receiver.recv_timeout(Duration::from_secs(10)).unwrap();
        let (spans, delay) = cache.preview(Language::Rust, text, Instant::now(), || {});
        assert_eq!(spans, analyze(Language::Rust, text));
        assert_eq!(spans[0].kind, Kind::Keyword);
        assert!(delay.is_none());
        let first = spans.as_ptr();
        let (spans, delay) = cache.preview(Language::Rust, text, Instant::now(), || {});
        assert_eq!(first, spans.as_ptr());
        assert!(delay.is_none());
        assert!(cache.running.is_none());
    }

    #[test]
    fn edits_debounce_and_discard_stale_offsets() {
        let mut cache = Cache::default();
        let now = Instant::now();
        let old = "let x = 1;\n".repeat(2_000);
        let new = "let ação = 2;\n".repeat(2_000);
        cache.set_key(Language::Rust, &old, now);
        let key = cache.key.as_ref().unwrap().clone();
        let (sender, receiver) = mpsc::channel();
        sender.send(analyze(Language::Rust, &old)).unwrap();
        cache.running = Some((key, receiver));
        let (spans, delay) = cache.preview(Language::Rust, &new, now, || {});
        assert!(spans.is_empty());
        assert_eq!(delay, Some(EDIT_DELAY));
        assert!(cache.running.is_none());
        assert!(cache.ready.is_none());
    }

    #[test]
    fn language_change_and_disabled_realce_never_reuse_old_spans() {
        let mut cache = Cache::default();
        let now = Instant::now();
        let text = "let";
        cache.set_key(Language::Rust, text, now);
        let key = cache.key.as_ref().unwrap().clone();
        let (sender, receiver) = mpsc::channel();
        cache.running = Some((key, receiver));
        let (spans, delay) = cache.preview(Language::Json, text, now, || {});
        assert!(spans.is_empty());
        assert_eq!(delay, Some(POLL_DELAY));
        sender.send(analyze(Language::Rust, text)).unwrap();
        let (spans, delay) = cache.preview(Language::Plain, text, now, || {});
        assert!(spans.is_empty());
        assert!(delay.is_none());
        assert!(cache.running.is_none());
        assert!(cache.key.is_none());
        assert!(cache.ready.is_none());
        let (spans, delay) = cache.preview(Language::Rust, &"x".repeat(MAX_BYTES + 1), now, || {});
        assert!(spans.is_empty());
        assert!(delay.is_none());
        assert!(cache.key.is_none());
    }

    #[test]
    fn disconnected_worker_does_not_retry_same_key() {
        let mut cache = Cache::default();
        let now = Instant::now();
        cache.set_key(Language::Rust, "let", now);
        let key = cache.key.as_ref().unwrap().clone();
        let (sender, receiver) = mpsc::channel();
        drop(sender);
        cache.running = Some((key, receiver));
        let (spans, delay) = cache.preview(Language::Rust, "let", now, || {});
        assert!(spans.is_empty());
        assert!(delay.is_none());
        assert!(cache.running.is_none());
    }
}
