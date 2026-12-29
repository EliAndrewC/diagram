// The extended patterns of `grep -E`. This crate names none of ours but `karo_git_seam`, so it cannot build one through `karo_text::regex` and lifts the
// engine's step limit itself.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use fancy_regex::{Regex, RegexBuilder};

// Each pattern built, by its text: a log asks its own of every commit, and building one takes longer than all its matches.
static BUILT: Mutex<Option<HashMap<String, Regex>>> = Mutex::new(None);

pub(super) fn built(pattern: &str) -> Regex {
    let mut held = BUILT.lock().unwrap_or_else(PoisonError::into_inner);
    let held = held.get_or_insert_default();
    let new = || {
        let mut b = RegexBuilder::new(pattern);
        b.backtrack_limit(usize::MAX);
        b.build().unwrap()
    };
    held.entry(pattern.to_owned()).or_insert_with(new).clone()
}
