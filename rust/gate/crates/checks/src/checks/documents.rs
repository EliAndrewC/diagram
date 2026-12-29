// The scans of the documents and the agent files, each asked of the real tree by `karo-gate check tree-scans` (`tree_scans.rs`).
//
// A scan is a function of the tree's root that returns its problems, each one naming its fix. Its unit tests seed the defects in a scratch
// tree, to prove that the messages fire, and read nothing of the real one. Those of the
// project's own work stand in the program it lists.

pub(super) mod agent_models;
pub(super) mod agent_waves;
pub(super) mod claude_md_quotes;
pub(super) mod constant_tiers;
pub(super) mod derived_quick;
pub(super) mod docs_mechanism;
pub(super) mod escape_records;
pub(super) mod md_links;
pub(super) mod one_root_claude_md;
pub(super) mod regex_scans;
pub(super) mod task_readers;
pub(super) mod typed_costs;

use std::path::{Path, PathBuf};

use karo_gate_tree::scans::{dirs_under, makefile, re, read};

// `path` relative to `root`, or whole where it does not stand under it.
fn rel(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

// The files directly in `dir` whose names end in `suffix`, sorted; `""` takes every file.
fn files_in(dir: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.to_string_lossy().ends_with(suffix))
        .collect();
    out.sort();
    out
}

// Every file at any depth under `dir` whose name ends in `suffix`, sorted.
pub(super) fn files_under(dir: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = dirs_under(dir)
        .iter()
        .flat_map(|d| files_in(d, suffix))
        .collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_walks_find_files_at_every_depth_and_skip_a_linked_directory() {
        let dir = crate::checks::scratch("documents-walk");
        crate::checks::tests::put(&dir, "a.sh", "");
        crate::checks::tests::put(&dir, "x/b.sh", "");
        crate::checks::tests::put(&dir, "x/c.py", "");
        std::os::unix::fs::symlink(dir.join("x"), dir.join("linked")).unwrap();
        let found: Vec<String> = files_under(&dir, ".sh")
            .iter()
            .map(|p| rel(p, &dir))
            .collect();
        assert_eq!(found, ["a.sh", "x/b.sh"]);
        assert_eq!(rel(Path::new("/elsewhere/f"), &dir), "/elsewhere/f");
        assert_eq!(read(&dir.join("absent")), "");
    }
}
