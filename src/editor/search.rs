use std::{
    rc::Rc,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

pub(crate) type Match = (usize, usize);
pub(crate) type Matches = Rc<Vec<Match>>;

// Bound retained memory per tab; searches beyond these limits are still exact.
const MAX_CACHE_BYTES: usize = 1024 * 1024;
const MAX_CACHE_MATCHES: usize = 65_536;

struct CachedMatches {
    text: String,
    query: String,
    case_sensitive: bool,
    matches: Matches,
}

#[derive(Default)]
pub(crate) struct MatchCache {
    cached: Option<CachedMatches>,
}

impl MatchCache {
    pub fn clear(&mut self) {
        self.cached = None;
    }

    pub fn matches(&mut self, text: &str, query: &str, case_sensitive: bool) -> Matches {
        if let Some(cached) = &self.cached
            && cached.case_sensitive == case_sensitive
            && cached.query == query
            && cached.text == text
        {
            return Rc::clone(&cached.matches);
        }
        self.clear();
        let matches = Rc::new(occurrences(text, query, case_sensitive));
        if text.len().saturating_add(query.len()) <= MAX_CACHE_BYTES
            && matches.len() <= MAX_CACHE_MATCHES
        {
            self.cached = Some(CachedMatches {
                text: text.to_owned(),
                query: query.to_owned(),
                case_sensitive,
                matches: Rc::clone(&matches),
            });
        }
        matches
    }
}

// Larger documents are searched outside the UI thread. Only one job per tab
// can be in flight; edits replace the pending key rather than queueing jobs.
pub(crate) const ASYNC_SEARCH_BYTES: usize = 16 * 1024;
const SEARCH_DELAY: Duration = Duration::from_millis(180);
const MAX_PAINT_BYTES: usize = 512 * 1024;
const MAX_PAINT_MATCHES: usize = 2_048;

#[derive(Clone, PartialEq, Eq)]
struct SearchKey {
    text: Arc<str>,
    query: String,
    case_sensitive: bool,
}

impl SearchKey {
    fn matches(&self, text: &str, query: &str, case_sensitive: bool) -> bool {
        self.case_sensitive == case_sensitive && self.query == query && &*self.text == text
    }
}

type SearchJob = (SearchKey, mpsc::Receiver<Vec<Match>>);

#[derive(Default)]
pub(crate) struct PreviewSearch {
    key: Option<SearchKey>,
    ready: Option<Matches>,
    deadline: Option<Instant>,
    running: Option<SearchJob>,
}

impl PreviewSearch {
    fn set_key(&mut self, text: &str, query: &str, case_sensitive: bool, now: Instant) {
        if self
            .key
            .as_ref()
            .is_some_and(|key| key.matches(text, query, case_sensitive))
        {
            return;
        }
        let snapshot = self
            .key
            .as_ref()
            .filter(|key| &*key.text == text)
            .map_or_else(|| Arc::from(text), |key| Arc::clone(&key.text));
        self.key = Some(SearchKey {
            text: snapshot,
            query: query.to_owned(),
            case_sensitive,
        });
        self.ready = None;
        self.deadline = Some(now + SEARCH_DELAY);
    }

    fn poll(&mut self) {
        let Some((key, receiver)) = &self.running else {
            return;
        };
        match receiver.try_recv() {
            Ok(matches) => {
                if self.key.as_ref() == Some(key) && self.ready.is_none() {
                    self.ready = Some(Rc::new(matches));
                }
                self.running = None;
            }
            Err(mpsc::TryRecvError::Disconnected) => self.running = None,
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }

    pub fn clear(&mut self) {
        self.key = None;
        self.ready = None;
        self.deadline = None;
        self.poll();
    }

    pub fn ready_for(&mut self, text: &str, query: &str, case_sensitive: bool) -> Option<Matches> {
        self.poll();
        if self
            .key
            .as_ref()
            .is_some_and(|key| key.matches(text, query, case_sensitive))
        {
            self.ready.clone()
        } else {
            None
        }
    }

    // Explicit navigation/replacement must always use exact, current ranges.
    // If requested before the preview is ready, calculate once and retain it.
    pub fn exact(&mut self, text: &str, query: &str, case_sensitive: bool) -> Matches {
        if let Some(matches) = self.ready_for(text, query, case_sensitive) {
            return matches;
        }
        self.set_key(text, query, case_sensitive, Instant::now());
        let matches = Rc::new(occurrences(text, query, case_sensitive));
        self.ready = Some(Rc::clone(&matches));
        matches
    }

    pub fn preview(
        &mut self,
        text: &str,
        query: &str,
        case_sensitive: bool,
        now: Instant,
        wake: impl FnOnce() + Send + 'static,
    ) -> (Option<Matches>, Option<Duration>) {
        self.set_key(text, query, case_sensitive, now);
        self.poll();
        if let Some(matches) = &self.ready {
            return (Some(Rc::clone(matches)), None);
        }
        if let Some(delay) = self
            .deadline
            .and_then(|deadline| deadline.checked_duration_since(now))
            && !delay.is_zero()
        {
            return (None, Some(delay));
        }
        if self.running.is_some() {
            // The worker wakes the UI when it finishes, even for stale results.
            return (None, None);
        }
        let key = self.key.as_ref().expect("search key").clone();
        let work = key.clone();
        let (sender, receiver) = mpsc::channel();
        match std::thread::Builder::new()
            .name("arkhpad-search".into())
            .spawn(move || {
                let result = occurrences(&work.text, &work.query, work.case_sensitive);
                let _ = sender.send(result);
                wake();
            }) {
            Ok(_) => {
                self.running = Some((key, receiver));
                (None, None)
            }
            Err(error) => {
                eprintln!("ArkhPad: não foi possível iniciar a busca auxiliar: {error}");
                (Some(self.exact(text, query, case_sensitive)), None)
            }
        }
    }
}

pub(crate) fn reduced_highlights(text: &str, count: usize) -> bool {
    text.len() > MAX_PAINT_BYTES || count > MAX_PAINT_MATCHES
}

#[derive(Default)]
pub(crate) struct Highlights {
    pub matches: Option<Matches>,
    pub active: Option<Match>,
    pub viewport_only: bool,
}

impl Highlights {
    pub fn for_search(text: &str, matches: Matches, active: Option<Match>) -> Self {
        let active = active.filter(|range| matches.binary_search(range).is_ok());
        Self {
            viewport_only: reduced_highlights(text, matches.len()),
            matches: Some(matches),
            active,
        }
    }

    /// Only ranges embedded into the text layout. Dense searches are painted
    /// separately, using the already laid-out visible rows.
    pub fn ranges(&self) -> &[Match] {
        if self.viewport_only {
            return &[];
        }
        self.matches.as_deref().map_or(&[], Vec::as_slice)
    }

    pub fn viewport_ranges(&self) -> &[Match] {
        if !self.viewport_only {
            return &[];
        }
        self.matches.as_deref().map_or(&[], Vec::as_slice)
    }

    /// The matches are sorted and non-overlapping. Include matches crossing
    /// either edge of the visible byte interval, but not touching its edge.
    pub fn overlapping(&self, start: usize, end: usize) -> &[Match] {
        if start >= end {
            return &[];
        }
        let ranges = self.viewport_ranges();
        let first = ranges.partition_point(|&(_, b)| b <= start);
        let last = ranges.partition_point(|&(a, _)| a < end);
        &ranges[first..last]
    }
}

/// Non-overlapping byte ranges, always on original UTF-8 character boundaries.
pub(crate) fn occurrences(text: &str, query: &str, case_sensitive: bool) -> Vec<Match> {
    if query.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        return text
            .match_indices(query)
            .map(|(a, m)| (a, a + m.len()))
            .collect();
    }
    if text.is_ascii() && query.is_ascii() {
        let needle = query.to_ascii_lowercase();
        return text
            .to_ascii_lowercase()
            .match_indices(&needle)
            .map(|(a, m)| (a, a + m.len()))
            .collect();
    }

    let needle = query.to_lowercase();
    let mut folded = String::with_capacity(text.len());
    for c in text.chars() {
        folded.extend(c.to_lowercase());
    }

    // Matches and boundaries are ordered. Map only as far as needed instead
    // of allocating one (folded, original) offset pair per character.
    let mut offset = 0;
    let mut boundaries = text
        .char_indices()
        .map(|(original, c)| {
            let boundary = (offset, original);
            offset += c.to_lowercase().map(char::len_utf8).sum::<usize>();
            boundary
        })
        .chain(std::iter::once((folded.len(), text.len())))
        .peekable();
    let mut original_offset = |target| {
        while let Some(&(offset, original)) = boundaries.peek() {
            if offset >= target {
                return (offset == target).then_some(original);
            }
            let _ = boundaries.next();
        }
        None
    };
    folded
        .match_indices(&needle)
        .filter_map(|(a, m)| {
            let start = original_offset(a)?;
            let end = original_offset(a + m.len())?;
            Some((start, end))
        })
        .collect()
}

/// Build the result in one forward pass over the original, validated ranges.
/// Replacement text is not searched again; an empty match list changes nothing.
pub(crate) fn replace_all(text: &mut String, matches: &[Match], replacement: &str) {
    if matches.is_empty() {
        return;
    }
    let mut result = String::with_capacity(text.len());
    let mut cursor = 0;
    for &(start, end) in matches {
        result.push_str(&text[cursor..start]);
        result.push_str(replacement);
        cursor = end;
    }
    result.push_str(&text[cursor..]);
    *text = result;
}

#[cfg(test)]
mod tests {
    use super::*;

    // Reference algorithm from the previous stage, used only for regression tests.
    fn reference(text: &str, query: &str) -> Vec<Match> {
        if query.is_empty() {
            return Vec::new();
        }
        let needle = query.to_lowercase();
        let mut folded = String::new();
        let mut boundaries = Vec::new();
        for (offset, c) in text.char_indices() {
            boundaries.push((folded.len(), offset));
            folded.extend(c.to_lowercase());
        }
        boundaries.push((folded.len(), text.len()));
        folded
            .match_indices(&needle)
            .filter_map(|(a, m)| {
                let b = a + m.len();
                let start = boundaries.binary_search_by_key(&a, |&(i, _)| i).ok()?;
                let end = boundaries.binary_search_by_key(&b, |&(i, _)| i).ok()?;
                Some((boundaries[start].1, boundaries[end].1))
            })
            .collect()
    }

    #[test]
    fn folded_search_matches_previous_algorithm() {
        for text in [
            "",
            "AaAa\nAA",
            "Olá OLÁ olá",
            "İiİi\u{307}",
            "Σσς ΟΣ",
            "KKk",
            "😊Çç😊",
            "ȺȺa",
        ] {
            for query in [
                "", "a", "aa", "Olá", "i", "i\u{307}", "İ", "σ", "ΟΣ", "k", "K", "😊", "ç", "ⱥ",
            ] {
                assert_eq!(
                    occurrences(text, query, false),
                    reference(text, query),
                    "{text:?}, {query:?}"
                );
            }
        }
    }

    #[test]
    fn cache_reuses_and_invalidates_exact_results() {
        let mut cache = MatchCache::default();
        let first = cache.matches("AaAa", "a", false);
        assert!(Rc::ptr_eq(&first, &cache.matches("AaAa", "a", false)));
        let edited = cache.matches("BaAa", "a", false);
        assert!(!Rc::ptr_eq(&first, &edited));
        assert_eq!(&edited[..], &[(1, 2), (2, 3), (3, 4)]);
        let sensitive = cache.matches("BaAa", "a", true);
        assert_eq!(&sensitive[..], &[(1, 2), (3, 4)]);
        assert_eq!(&cache.matches("BaAa", "B", true)[..], &[(0, 1)]);
        cache.clear();
        assert!(cache.cached.is_none());
    }

    #[test]
    fn large_search_is_not_truncated_or_retained() {
        let mut cache = MatchCache::default();
        let text = "a".repeat(MAX_CACHE_MATCHES + 1);
        let matches = cache.matches(&text, "A", false);
        assert_eq!(matches.len(), MAX_CACHE_MATCHES + 1);
        assert!(cache.cached.is_none());
        let text = format!("{}fim", "x".repeat(MAX_CACHE_BYTES));
        let matches = cache.matches(&text, "fim", true);
        assert_eq!(&matches[..], &[(MAX_CACHE_BYTES, MAX_CACHE_BYTES + 3)]);
        assert!(cache.cached.is_none());
    }

    #[test]
    fn replace_all_matches_reverse_replacement() {
        for (source, query, case_sensitive) in [
            ("Olá OLÁ olá", "Olá", false),
            ("AAAAA", "AA", true),
            ("İi\u{307} fim", "i\u{307}", false),
            ("a😊a😊", "😊", true),
            ("abc", "z", false),
            ("abc", "", false),
        ] {
            let matches = occurrences(source, query, case_sensitive);
            for replacement in ["", "x", "ArkhPad 😊", query] {
                let mut expected = source.to_owned();
                for &(a, b) in matches.iter().rev() {
                    expected.replace_range(a..b, replacement);
                }
                let mut actual = source.to_owned();
                replace_all(&mut actual, &matches, replacement);
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn preview_debounces_and_discards_stale_results() {
        let mut preview = PreviewSearch::default();
        let now = Instant::now();
        let (ready, delay) = preview.preview("aaa", "a", true, now, || {});
        assert!(ready.is_none());
        assert_eq!(delay, Some(SEARCH_DELAY));
        assert!(preview.running.is_none());
        // Inject a finished older request without relying on thread timing.
        let old = preview.key.as_ref().unwrap().clone();
        let (sender, receiver) = mpsc::channel();
        sender.send(vec![(0, 1), (1, 2), (2, 3)]).unwrap();
        preview.running = Some((old, receiver));
        let later = now + Duration::from_millis(100);
        let (ready, delay) = preview.preview("aaa", "aa", true, later, || {});
        assert!(ready.is_none());
        assert_eq!(delay, Some(SEARCH_DELAY));
        assert!(preview.running.is_none());
        let exact = preview.exact("aaa", "aa", true);
        assert_eq!(&exact[..], &[(0, 2)]);
        assert!(Rc::ptr_eq(&exact, &preview.exact("aaa", "aa", true)));
        assert!(preview.ready_for("aba", "aa", true).is_none());
        preview.clear();
        assert!(preview.ready_for("aaa", "aa", true).is_none());
    }

    #[test]
    fn preview_worker_returns_complete_unicode_results() {
        let mut preview = PreviewSearch::default();
        let now = Instant::now();
        let text = "Olá OLÁ ".repeat(20_000);
        let _ = preview.preview(&text, "olá", false, now, || {});
        let (wake, done) = mpsc::channel();
        let _ = preview.preview(&text, "olá", false, now + SEARCH_DELAY, move || {
            let _ = wake.send(());
        });
        done.recv_timeout(Duration::from_secs(10)).unwrap();
        let matches = preview.ready_for(&text, "olá", false).unwrap();
        assert_eq!(&matches[..], occurrences(&text, "olá", false).as_slice());
    }

    #[test]
    fn viewport_paint_never_truncates_search_results() {
        let text = "a".repeat(MAX_PAINT_MATCHES + 1);
        let matches = Rc::new(occurrences(&text, "a", true));
        let active = (MAX_PAINT_MATCHES, MAX_PAINT_MATCHES + 1);
        let highlights = Highlights::for_search(&text, Rc::clone(&matches), Some(active));
        assert!(highlights.ranges().is_empty());
        assert_eq!(highlights.active, Some(active));
        assert_eq!(highlights.viewport_ranges(), matches.as_slice());
        assert_eq!(
            highlights.overlapping(10, 13),
            &[(10, 11), (11, 12), (12, 13)]
        );
        let preview = Highlights::for_search(&text, matches, None);
        assert_eq!(
            preview.overlapping(MAX_PAINT_MATCHES, text.len()),
            &[active]
        );
        assert!(preview.active.is_none());
    }

    #[test]
    fn viewport_includes_crossing_matches_and_excludes_touching_edges() {
        let matches = Rc::new(vec![(0, 4), (4, 8), (10, 16), (20, 24)]);
        let highlights = Highlights {
            matches: Some(matches),
            viewport_only: true,
            ..Default::default()
        };
        assert_eq!(highlights.overlapping(3, 12), &[(0, 4), (4, 8), (10, 16)]);
        assert_eq!(highlights.overlapping(4, 10), &[(4, 8)]);
        assert!(highlights.overlapping(8, 10).is_empty());
        assert!(highlights.overlapping(12, 12).is_empty());
        assert!(highlights.overlapping(24, 30).is_empty());
    }

    #[test]
    fn many_replacements_preserve_all_occurrences() {
        let mut text = "let x = 1; // Olá\n".repeat(20_000);
        let matches = occurrences(&text, "Olá", true);
        assert_eq!(matches.len(), 20_000);
        replace_all(&mut text, &matches, "Arkh-Tech 😊");
        assert_eq!(text, "let x = 1; // Arkh-Tech 😊\n".repeat(20_000));
    }
}
