// THE DEAD CHECK'S READING (moved out of `rustc.rs` at the 1,000-line bar, 497 T67): the `pub fn`s of a crate no Rust of its family calls.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{crates, family, kept, re, rust_text};

static PUB_FN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*pub(?:\([^)]*\))?\s+(?:const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"));

// Each `pub fn` of the crate nothing calls: rustc's `dead_code` sees only private items. A gate crate's function is called from the
// other gate crates too, so the calls are counted over its family's sources (`family`) and the families built on it
// ([`counted_dirs`]), the names read from its own.
pub(super) fn dead_public(root: &Path, manifest: &Path) -> Vec<String> {
    let own = rust_text(&manifest.parent().unwrap_or(Path::new(".")).join("src"));
    let counts: Vec<_> = counted_dirs(root, manifest, &crates(root, &[]))
        .iter()
        .map(|d| family_words(d))
        .collect();
    let names: BTreeSet<String> = PUB_FN
        .captures_iter(&own)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    names
        .into_iter()
        .filter(|n| {
            counts
                .iter()
                .filter_map(|c| c.get(n.as_str()))
                .sum::<usize>()
                <= 1
        })
        .collect()
}

// The directories a crate's `pub fn` uses are counted over: its own family and the family of every crate of `all` built on it, directly
// or through another (494 T55). Before it, the family alone: `rust/guard/shared`'s `lane_log::ref_name`, called at 6 places in the gate's
// `land` and `task` crates and nowhere in the guard's, was read as dead, batch lane-603's gate red until a test of its own named it.
//
// Each manifest is read once a call and the crates built on it found by walking the path dependencies backward; `kept::depended` asked
// of every crate read each manifest again for each: a whole-tree fresh dead run took 80.3 s (69.0 s user) over 59 crates that way, 50.7 s
// (20.1 s user) over 68 this way, on a loaded machine (`time l7r-gate.sh rust dead`, 2026-12-21).
pub(super) fn counted_dirs(root: &Path, manifest: &Path, all: &[PathBuf]) -> Vec<PathBuf> {
    let texts: Vec<String> = all
        .iter()
        .map(|m| std::fs::read_to_string(m).unwrap_or_default())
        .collect();
    let names = |i: usize, dep: &Path| {
        all[i].as_path() != dep
            && texts[i].contains(&format!(
                "\"{}\"",
                kept::relative(
                    dep.parent().unwrap_or(root),
                    all[i].parent().unwrap_or(root)
                )
            ))
    };
    let mut reached: Vec<PathBuf> = vec![manifest.to_path_buf()];
    let mut todo: Vec<PathBuf> = vec![manifest.to_path_buf()];
    while let Some(dep) = todo.pop() {
        for (i, m) in all.iter().enumerate() {
            if !reached.contains(m) && names(i, &dep) {
                reached.push(m.clone());
                todo.push(m.clone());
            }
        }
    }
    let mut dirs: Vec<PathBuf> = reached.iter().map(|m| family(m)).collect();
    dirs.sort();
    dirs.dedup();
    dirs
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
