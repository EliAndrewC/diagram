// Each held tree's memory, a sample's `tree_pss`, so that a limit on what one builder may take can rest on measurements.
//
// It is the proportional set size in bytes (`Pss` of `/proc/<pid>/smaps_rollup`), which splits each shared page evenly among the
// processes mapping it, so that the trees' sums add to no more than what they hold together. It is summed over every process whose
// working directory is the tree or under it (its `make`, cargo, rustc and tests, and the builder's own `claude` where that is a
// process of its own) and keyed by the tree's holder ([`Tree::holder`], as `held` names it). A builder that is a subagent runs
// inside the coordinating session's process, which is in no tree, so its own memory is not counted.
//
// A process gone between its two reads, or one whose files cannot be read, is in no sum, and a tree with no process is left out.
// The same walk gives the processor time of each kind of tree ([`super::kinds`]).
// `make task-time-turns-and-tokens` reads the sums back per task (`usage_log/report/memory.rs`), and a tree past the
// memory one builder may take has its builder warned (`over.rs`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_text::builder_pool::Tree;

// PROCESS: BUILDER_MEMORY_WARNED.tree_sum_judged
// The PSS of each of `trees` (the held ones) under `proc`, by holder; nothing read where none is held.
#[must_use]
pub fn of(proc: &Path, trees: &[&Tree]) -> BTreeMap<String, u64> {
    by_holder(&working(proc, &paths(trees)), trees)
}

// The sums of `work`, whose first places are `trees`, by holder.
#[must_use]
pub fn by_holder(work: &[Working], trees: &[&Tree]) -> BTreeMap<String, u64> {
    let mut sums = BTreeMap::new();
    for w in work {
        if let Some(tree) = trees.get(w.at) {
            *sums.entry(tree.holder()).or_insert(0) += w.bytes;
        }
    }
    sums
}

#[must_use]
pub fn paths(trees: &[&Tree]) -> Vec<PathBuf> {
    trees.iter().map(|t| t.tree.clone()).collect()
}

// The largest of the processes working in `tree`: its directory in `proc` and its PSS.
#[must_use]
pub fn largest(proc: &Path, tree: &Tree) -> Option<(PathBuf, u64)> {
    let all = working(proc, &paths(&[tree])).into_iter();
    all.max_by_key(|w| w.bytes).map(|w| (w.dir, w.bytes))
}

// A process working in a tree: the tree's place in the list asked of, the process's directory and its PSS.
pub struct Working {
    pub at: usize,
    pub dir: PathBuf,
    pub bytes: u64,
}

// Every process under `proc` that works in one of `trees` and gives its PSS.
#[must_use]
pub fn working(proc: &Path, trees: &[PathBuf]) -> Vec<Working> {
    let mut out = Vec::new();
    if trees.is_empty() {
        return out;
    }
    for entry in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        let name = entry.file_name();
        if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let dir = entry.path();
        let Ok(cwd) = std::fs::read_link(dir.join("cwd")) else {
            continue;
        };
        let Some(at) = trees.iter().position(|t| cwd.starts_with(t)) else {
            continue;
        };
        if let Some(bytes) = pss(&dir) {
            out.push(Working { at, dir, bytes });
        }
    }
    out
}

// A process's `Pss:` line of its `smaps_rollup` in bytes (the file gives kB); none where it gives none (`SwapPss:` is another line).
fn pss(dir: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(dir.join("smaps_rollup")).ok()?;
    let kb = text.lines().find_map(|l| l.strip_prefix("Pss:"))?;
    let kb: u64 = kb.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kb * 1024)
}
