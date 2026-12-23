// The checks of the documents and the agent files, run as tests over the real tree. They live in the `checks` crate because its tests
// declare the whole tree as what they read (`reads = ["."]` in its `Cargo.toml`), so `make rust-test` runs them again whenever a file they
// read changes.
//
// Most checks are a function that returns its problems, each one naming its fix, and a real-tree test that asserts the list is empty, so a
// failure prints every problem with its fix. A second test seeds the defects, to prove that the messages fire. `item_labels` and
// `source_tags_file` only run a check of another crate over the real tree.

pub(super) mod agent_models;
mod agent_waves;
mod citation_inventory;
mod claude_md_quotes;
mod derived_quick;
mod docs_mechanism;
mod item_labels;
mod md_links;
mod modal_split_pointer;
mod one_root_claude_md;
mod regex_scans;
mod research_boxes;
mod settlement_review_contract;
mod source_tags_file;

use std::path::{Path, PathBuf};

use fancy_regex::Regex;

// The repository the tests check. It is read from the environment at run time, which `cargo test` and the coverage run both set, and not
// baked in by `env!`, so that a built test binary can be pointed at another copy of the tree.
fn root() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../../..")
}

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap()
}

// A file's text with `\r\n` and `\r` read as `\n`, or "" where it cannot be read: a missing file fails the check that asked for its words.
fn read(path: &Path) -> String {
    l7r_records::features::read_text(path).unwrap_or_default()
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
fn files_under(dir: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = dirs_under(dir)
        .iter()
        .flat_map(|d| files_in(d, suffix))
        .collect();
    out.sort();
    out
}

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
