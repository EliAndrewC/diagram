// Where the memory sampler keeps its samples, for every report that reads them.

use std::path::{Path, PathBuf};

// The samples' folder, under the git common directory.
pub const DIR: &str = "karo-events/samples";
// The samples being written.
pub const FILE: &str = "mem-samples.jsonl";

// The samples files under `dir`, oldest first: the rotated `mem-samples.<n>.jsonl` from the highest `n` down, then [`FILE`].
#[must_use]
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = rotated(dir).into_iter().rev().map(|(_, p)| p).collect();
    out.push(dir.join(FILE));
    out
}

// The rotated files under `dir` with their numbers, lowest first (the sampler's `KEPT` the `1`).
#[must_use]
pub fn rotated(dir: &Path) -> Vec<(u32, PathBuf)> {
    let mut out: Vec<(u32, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name();
            let n = name
                .to_str()?
                .strip_prefix("mem-samples.")?
                .strip_suffix(".jsonl")?
                .parse()
                .ok()?;
            Some((n, e.path()))
        })
        .collect();
    out.sort_by_key(|(n, _)| *n);
    out
}
