// EACH HELD TREE'S MEMORY, a sample's `tree_pss` (501 T12; the GM, 2026-12-21, RN-226: "whether there should be some maximum amount
// of RAM that a single builder is allowed to take up ... I wouldn't want to have to reason at in advance and would prefer to make as
// a decision based on measurements"): the proportional set size in bytes (`Pss` of `/proc/<pid>/smaps_rollup`, each shared page split
// evenly among the processes mapping it, so the trees' sums add to no more than what they hold together) summed over every process
// whose working directory is the tree or under it - the builder's own `claude` where it runs as a process of its own (a key
// dispatch; a subagent of the coordinating session's process is in that process, in no tree), its `make`, cargo, rustc and tests -
// keyed by the tree's holder ([`Tree::holder`], as `held` names it). A process gone between its two reads, or one whose files
// cannot be read, is in no sum; a tree with no process is left out. `make task-time-turns-and-tokens` reads it back per task
// (`usage_log/report/memory.rs`).

use std::collections::BTreeMap;
use std::path::Path;

use l7r_base::builder_pool::Tree;

// The PSS of each of `trees` (the held ones) under `proc`, by holder; nothing read where none is held.
#[must_use]
pub fn of(proc: &Path, trees: &[&Tree]) -> BTreeMap<String, u64> {
    let mut sums = BTreeMap::new();
    if trees.is_empty() {
        return sums;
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
        let Some(tree) = trees.iter().find(|t| cwd.starts_with(&t.tree)) else {
            continue;
        };
        if let Some(bytes) = pss(&dir) {
            *sums.entry(tree.holder()).or_insert(0) += bytes;
        }
    }
    sums
}

// A process's `Pss:` line of its `smaps_rollup` in bytes (the file gives kB); none where it gives none (`SwapPss:` is another line).
fn pss(dir: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(dir.join("smaps_rollup")).ok()?;
    let kb = text.lines().find_map(|l| l.strip_prefix("Pss:"))?;
    let kb: u64 = kb.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kb * 1024)
}
