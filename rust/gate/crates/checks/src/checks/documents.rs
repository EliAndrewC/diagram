// The scans of the documents and the agent files, each asked of the real tree by `l7r-gate check tree-scans` (`tree_scans.rs`).
//
// A scan is a function of the tree's root that returns its problems, each one naming its fix. Its unit tests seed the defects in a scratch
// tree, to prove that the messages fire, and read nothing of the real one. `item_labels` and `source_tags_file` only ask another crate.

pub(super) mod agent_models;
pub(super) mod agent_waves;
pub(super) mod citation_inventory;
pub(super) mod claude_md_quotes;
pub(super) mod constant_tiers;
pub(super) mod derived_quick;
pub(super) mod docs_mechanism;
pub(super) mod escape_records;
pub(super) mod item_labels;
pub(super) mod md_links;
pub(super) mod modal_split_pointer;
pub(super) mod one_root_claude_md;
pub(super) mod regex_scans;
pub(super) mod research_boxes;
pub(super) mod settlement_review_contract;
pub(super) mod source_tags_file;
pub(super) mod task_readers;
pub(super) mod typed_costs;

use std::path::{Path, PathBuf};

use fancy_regex::Regex;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap()
}

// A file's text with `\r\n` and `\r` read as `\n`, or "" where it cannot be read: a missing file fails the check that asked for its words.
fn read(path: &Path) -> String {
    l7r_records::features::read_text(path).unwrap_or_default()
}

// The Makefile of the tree at `root` with its pieces, "" where one cannot be read.
fn makefile(root: &Path) -> String {
    l7r_text::makefile::text(root).unwrap_or_default()
}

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

// Every directory under `dir`, itself first. A symlinked directory is not entered.
fn dirs_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![dir.to_path_buf()];
    let mut at = 0;
    while let Some(next) = out.get(at).cloned() {
        at += 1;
        let mut found: Vec<PathBuf> = std::fs::read_dir(&next)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect();
        found.sort();
        out.extend(found);
    }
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
