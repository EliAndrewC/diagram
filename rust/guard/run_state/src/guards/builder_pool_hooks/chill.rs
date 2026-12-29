// PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
//
// What an `rm` or `mv` operand takes from a pool tree's warmth: the tree or its build cache, named, globbed or held by a directory
// above, or what the cache holds. The cache's inside counts because `rm -rf <cache>/*` and `<cache>/debug` leave the next builder
// as cold as removing the cache itself. A single file of the cache passes, and so does a glob of some of its files: a builder heals
// a stale record that way (`rm -f <cache>/tool/karo-gate.build.json`).

use std::path::Path;

use karo_text::braces::spread;
use karo_tree_walk::tree::glob_is;

// Whether taking away `path`, a glob and a brace list in it read as bash reads them, leaves `tree` or its `cache` gone or cold.
pub(super) fn chills(path: &Path, tree: &Path, cache: &Path) -> bool {
    spread(&path.to_string_lossy()).iter().any(|word| {
        holds(word, tree).is_some_and(|inside| inside.is_empty())
            || holds(word, cache).is_some_and(|inside| inside.is_empty() || empties(cache, &inside))
    })
}

// What `word` names of `kept`: no parts where it is `kept` or a directory above it, else its parts past `kept`; None where it lies
// elsewhere.
fn holds<'a>(word: &'a str, kept: &Path) -> Option<Vec<&'a str>> {
    let kept = kept.to_string_lossy();
    let (word, kept) = (parts(word), parts(&kept));
    word.iter()
        .zip(&kept)
        .all(|(w, k)| is(w, k))
        .then(|| word.into_iter().skip(kept.len()).collect())
}

fn parts(path: &str) -> Vec<&str> {
    path.split('/').filter(|p| !p.is_empty()).collect()
}

// Whether a word's part names `name`: as written, or as a glob, which matches a hidden name only where it opens with a dot itself.
fn is(part: &str, name: &str) -> bool {
    part == name || ((part.starts_with('.') || !name.starts_with('.')) && glob_is(part, name))
}

// Whether what `inside` names under `at` is a directory, or every file of one by a glob.
fn empties(at: &Path, inside: &[&str]) -> bool {
    let Some((first, more)) = inside.split_first() else {
        return at.is_dir();
    };
    if !first.contains(['*', '?', '[']) {
        return empties(&at.join(first), more);
    }
    let names: Vec<String> = std::fs::read_dir(at)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let hit: Vec<&String> = names.iter().filter(|n| is(first, n)).collect();
    let shown = names.iter().filter(|n| !n.starts_with('.')).count();
    (more.is_empty() && !hit.is_empty() && hit.len() >= shown)
        || hit.iter().any(|n| empties(&at.join(n), more))
}
