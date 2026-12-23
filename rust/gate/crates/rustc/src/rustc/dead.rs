// The dead check: the `pub fn`s of a crate that nothing in Rust calls.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{crates, family, kept, re, rust_text};

static PUB_FN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\s*pub(?:\([^)]*\))?\s+(?:const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"));

// Each `pub fn` of the crate that nothing calls, which rustc's `dead_code` does not report, since it sees only private items. The
// names are read from the crate's own sources, and their uses counted over its family's and those of the families built on it
// ([`counted_dirs`]), since another crate may be the only caller. A name found once is its definition alone.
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

// The directories a crate's `pub fn` uses are counted over: its own family, and the family of every crate of `all` built on it,
// directly or through another. With the family alone, a function of `rust/guard/shared` that only the gate's crates call would be
// read as dead.
//
// Each manifest is read once a call, and the crates built on it are found by walking the path dependencies backward. Asking
// `kept::depended` of every crate reads each manifest again for each, which costs a run over the whole tree more than twice the
// processor time.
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

// Each word of a family's sources and how often it appears, a word being a run of letters, digits and `_`. The text is read through
// once for all its words: a search for each name took hours on a crate of thousands of names.
//
// The counts are kept for the process, by the family and a hash of its text. Any edit in a family makes the check run on all its
// crates, and counting its several megabytes again for each took seconds. A text that moved, as a test's fixture does between
// its steps, is counted afresh.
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
