// THE DEAD CHECK'S READING (moved out of `rustc.rs` at the 1,000-line bar, 497 T67): the `pub fn`s of a crate no Rust of its family calls.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{family, re, rust_text};

static PUB_FN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*pub(?:\([^)]*\))?\s+(?:const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"));

// Each `pub fn` of the crate nothing calls: rustc's `dead_code` sees only private items. A gate crate's function is called from the
// other gate crates too, so the calls are counted over its family's sources (`family`), the names read from its own.
pub(super) fn dead_public(manifest: &Path) -> Vec<String> {
    let own = rust_text(&manifest.parent().unwrap_or(Path::new(".")).join("src"));
    let uses = family_words(&family(manifest));
    let names: BTreeSet<String> = PUB_FN
        .captures_iter(&own)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    names
        .into_iter()
        .filter(|n| uses.get(n.as_str()) <= Some(&1))
        .collect()
}

// Each word of a family's sources and how often it appears. One pass over the text's words, counted once: a Unicode `\b` search per
// name took hours on the guard crate's thousands of names, where the Python's took seconds. A word is a maximal run of `\w`, as
// Python's `\b` bounds one.
//
// COUNTED ONCE A RUN (feature 449 T160): the dead check's key is its whole family (T100), so any gate edit re-ran it on all 27 of the
// gate's crates, and each counted the family's 6.5 MB again - 5.1-5.8 s of `make static` after a one-crate edit (observed 2026-11-17).
// The counts are kept for the process by the family and a hash of its text, so the 26 crates after the first read the text and find
// them, and a text that moved (a test's fixture between its steps) is counted afresh.
pub(super) fn family_words(dir: &Path) -> std::sync::Arc<BTreeMap<String, usize>> {
    use std::hash::{Hash as _, Hasher as _};
    type Counted = BTreeMap<(PathBuf, u64), std::sync::Arc<BTreeMap<String, usize>>>;
    static COUNTED: std::sync::Mutex<Counted> = std::sync::Mutex::new(BTreeMap::new());
    let rust = rust_text(dir);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    rust.hash(&mut hasher);
    let at = (dir.to_path_buf(), hasher.finish());
    let mut counted = COUNTED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    counted
        .entry(at)
        .or_insert_with(|| {
            let mut uses: BTreeMap<String, usize> = BTreeMap::new();
            for word in rust.split(|c: char| !c.is_alphanumeric() && c != '_') {
                *uses.entry(word.to_owned()).or_default() += 1;
            }
            std::sync::Arc::new(uses)
        })
        .clone()
}
