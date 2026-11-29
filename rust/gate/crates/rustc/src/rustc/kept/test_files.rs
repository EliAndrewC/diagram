//! A crate's test files as the crates built on it see them (feature 464 T65): [`test_only`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{declared_reads, rel_dir, under, Reads};

/// Take out of a key's `keyed` inputs each of `tests` another crate holds - the crate's own test files stay, and a file its tests
/// declare they read.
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

/// The crate directory of `dirs` that holds `path` most nearly: the gate's `crates/*` sit inside the binary's (feature 449 T92).
fn owner_of<'a>(path: &str, dirs: &'a [String]) -> Option<&'a str> {
    dirs.iter()
        .filter(|d| path.starts_with(d.as_str()))
        .max_by_key(|d| d.len())
        .map(String::as_str)
}

/// THE FILES ONLY THEIR OWN CRATE'S TESTS COMPILE (feature 464 T65; the GM 2026-11-29: "if there is 1 red test, then we re-run all 10
/// minutes of tests? Is that necessary?"): each file a `#[cfg(test)] mod` declaration loads (the views' `t:` and `T:` tags,
/// `code::modules`), and every module such a file declares in turn, but a file any other file declares plainly (`m:`, `M:`) - so a file
/// two declarations name is a test file only where both are tests' - and a file the tree does not hold. A crate built on another
/// never compiles these: `cfg(test)` is set only for the crate under test. So a dependency's test file moves no lint, test or
/// coverage key of a crate built on it (`kept::key_inputs`); it still moves its own crate's, and a dependent's that declares it reads it.
/// The modules of a `#[path]` file are not followed (where rustc looks for them is not read here), so they stay in every key. WHY:
/// lane-20's fix-up (2026-11-29, `223e5eb10a`) edited two test files of `rust/guard/shared`, and its second gate attempt built the
/// instrumented binaries of all 35 crates (273 s of cover builds) and the counting test builds (139 s) to find 27 of them unchanged.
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
