// A crate's test files as the crates built on it see them: [`test_only`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::super::unwired::{plain, strayed};
use super::{declared_reads, rel_dir, under, Reads};

// Take out of a key's `keyed` inputs each of `tests` another crate holds - the crate's own test files stay, and a file its tests
// declare they read.
pub(super) fn drop_theirs(
    keyed: &mut Vec<(&str, &str)>,
    (root, manifest, reads): (&Path, &Path, Reads),
    all: &[PathBuf],
    tests: &BTreeSet<String>,
) {
    let own = rel_dir(manifest, root);
    let dirs: Vec<String> = all
        .iter()
        .map(|m| rel_dir(m, root))
        .chain(std::iter::once(own.clone()))
        .collect();
    let declared = if reads == Reads::Tests {
        declared_reads(manifest)
    } else {
        Vec::new()
    };
    keyed.retain(|(p, _)| {
        !tests.contains(*p)
            || owner_of(p, &dirs) == Some(own.as_str())
            || declared.iter().any(|d| under(p, d))
    });
}

// The crate directory of `dirs` that holds `path` most nearly: the gate's `crates/*` sit inside the binary's.
fn owner_of<'a>(path: &str, dirs: &'a [String]) -> Option<&'a str> {
    dirs.iter()
        .filter(|d| path.starts_with(d.as_str()))
        .max_by_key(|d| d.len())
        .map(String::as_str)
}

// THE FILES ONLY THEIR OWN CRATE'S TESTS COMPILE: each file a `#[cfg(test)] mod` declaration loads (the views' `t:` and `T:` tags,
// `code::modules`), and every module such a file declares in turn, but a file any other file declares plainly (`m:`, `M:`) - so a file
// two declarations name is a test file only where both are tests' - and a file the tree does not hold. A crate built on another
// never compiles these: `cfg(test)` is set only for the crate under test. So a dependency's test file moves no lint, test or
// coverage key of a crate built on it (`kept::key_inputs`), and an edit of a shared crate's test does not build and run every crate
// above it again; it still moves its own crate's, a dependent's that declares it reads it, and one's whose own source compiles it by a
// `#[path]` ([`compiled_from_another`]). The modules of a `#[path]` file are not
// followed (where rustc looks for them is not read here), so they stay in every key.
pub(in crate::rustc) fn test_only(
    modules: &BTreeMap<String, Vec<String>>,
    ids: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    let held = |p: &str| ids.get(p).is_some_and(|i| !i.is_empty());
    let mut out: BTreeSet<String> = BTreeSet::new();
    loop {
        // the plain declarations of the files not yet taken for test files
        let plain: BTreeSet<&str> = modules
            .iter()
            .filter(|(f, _)| !out.contains(*f))
            .flat_map(|(_, m)| m.iter())
            .filter_map(|e| e.strip_prefix("m:").or_else(|| e.strip_prefix("M:")))
            .collect();
        let mut todo: Vec<(&str, bool)> = modules
            .values()
            .flatten()
            .filter_map(|e| {
                e.strip_prefix("t:")
                    .map(|p| (p, true))
                    .or_else(|| e.strip_prefix("T:").map(|p| (p, false)))
            })
            .collect();
        let mut now: BTreeSet<String> = BTreeSet::new();
        while let Some((p, follow)) = todo.pop() {
            if plain.contains(p) && !out.contains(p) || !held(p) || !now.insert(p.to_owned()) {
                continue;
            }
            for e in modules.get(p).filter(|_| follow).into_iter().flatten() {
                let (tag, path) = e.split_at(2);
                todo.push((path, matches!(tag, "t:" | "m:")));
            }
        }
        if now == out {
            return out;
        }
        out = now;
    }
}

// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests
// THE FILES OF ANOTHER CRATE THAT A SOURCE COMPILES AS ITS MODULES: `lane_batch`'s `#[path] mod whole_run` loads `lane_snapshot`'s test
// files, so an edit of one changes what `lane_batch`'s tests run, though no other crate built on `lane_snapshot` compiles it. Each source
// of `modules` (`code::modules`) that declares a file outside its own folder of sources (a crate can stand inside another's directory) is
// walked on from there, and the files met outside it are read as what it compiles in (`Includes`), which the keys, the pick and the
// builds' telling all read. Only such a source is opened, from the tree `root`: a file's views are kept by its own content, and this
// reads others'.
pub(super) fn compiled_from_another(
    root: &Path,
    modules: &BTreeMap<String, Vec<String>>,
) -> Vec<(String, Vec<String>)> {
    let root = plain(root);
    let mut found = Vec::new();
    for (path, tags) in modules {
        let own = ["src/", "tests/", "benches/", "examples/"]
            .iter()
            .find_map(|d| Some(path.find(&format!("/{d}"))? + 1 + d.len()))
            .map_or("", |end| &path[..end]);
        if tags.iter().all(|t| t[2..].starts_with(own)) {
            continue;
        }
        let at = root.join(path);
        let text = std::fs::read_to_string(&at).unwrap_or_default();
        let theirs: BTreeSet<String> = strayed(&at, &text, "")
            .iter()
            .filter_map(|(f, _)| Some(f.strip_prefix(&root).ok()?.to_string_lossy().into_owned()))
            .filter(|f| !f.starts_with(own))
            .collect();
        found.push((path.clone(), theirs.into_iter().collect()));
    }
    found
}
