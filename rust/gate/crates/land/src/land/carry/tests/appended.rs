//! The append-only rows of a feature that every clone writes (477 T565): `specs/*/arbiter.jsonl` (the round arbiter's rulings) and
//! `specs/*/claims-carried.jsonl` (the claims carries) merge by git's union driver under the tree's own `.gitattributes`, so a
//! criss-cross of two filings, each side appending a row, merges clean - on 2026-12-15 an `arbiter.jsonl` stopped three such merges
//! (the coordinator's sync-in and file-staged, and the runner's handout for 485 T53).

use std::path::Path;
use std::process::Command;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::unfinished::tests::repo;

/// The tree's own `.gitattributes`, the rules every clone merges by.
fn attributes() -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.gitattributes");
    std::fs::read_to_string(at).unwrap()
}

/// `path` with `row` appended, committed on the branch checked out.
fn append(root: &Path, path: &str, row: &str) {
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    put(root, path, &format!("{text}{row}\n"));
    git(root, &["commit", "-qam", row]);
}

/// Whether `git merge` of `other` into the branch checked out ended clean.
fn merged(root: &Path, other: &str) -> bool {
    let done = l7r_gate_core::spawn::output(Command::new("git").arg("-C").arg(root).args([
        "merge",
        "-q",
        "--no-edit",
        other,
    ]))
    .unwrap();
    done.status.success()
}

/// A criss-cross of `path`: two branches each append a row, each merges the other's first row, each appends again, and the one
/// merges the other - two merge bases. Every merge's outcome, then the file's sorted rows.
fn criss_cross(tag: &str, path: &str) -> (Vec<bool>, Vec<String>) {
    let (_dir, root) = repo(tag);
    put(&root, ".gitattributes", &attributes());
    put(&root, path, "{\"row\":0}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the rows"]);
    git(&root, &["branch", "b"]);
    append(&root, path, "{\"row\":\"a1\"}");
    git(&root, &["branch", "a1"]);
    git(&root, &["checkout", "-q", "b"]);
    append(&root, path, "{\"row\":\"b1\"}");
    let mut outcomes = vec![merged(&root, "a1")];
    append(&root, path, "{\"row\":\"b2\"}");
    git(&root, &["checkout", "-q", "main"]);
    // main's merge of b's first row, b1 alone: `b` past it holds a1 already
    let b1 = git(&root, &["rev-parse", "b~2"]);
    outcomes.push(merged(&root, &b1));
    append(&root, path, "{\"row\":\"a2\"}");
    outcomes.push(merged(&root, "b"));
    let text = std::fs::read_to_string(root.join(path)).unwrap();
    let mut rows: Vec<String> = text.lines().map(str::to_owned).collect();
    rows.sort();
    (outcomes, rows)
}

fn every_row_once() -> Vec<String> {
    let mut rows: Vec<String> = ["0", "\"a1\"", "\"a2\"", "\"b1\"", "\"b2\""]
        .iter()
        .map(|r| format!("{{\"row\":{r}}}"))
        .collect();
    rows.sort();
    rows
}

#[test]
fn a_criss_cross_of_two_appended_rulings_merges_clean() {
    // RED FIRST (477 T565): with no `specs/*/arbiter.jsonl merge=union` line the first merge stopped on the file
    let (outcomes, rows) = criss_cross("appended-arbiter", "specs/485-x/arbiter.jsonl");
    assert_eq!(outcomes, [true, true, true]);
    assert_eq!(rows, every_row_once());
}

#[test]
fn a_criss_cross_of_two_appended_carries_merges_clean() {
    let (outcomes, rows) = criss_cross("appended-carries", "specs/405-x/claims-carried.jsonl");
    assert_eq!(outcomes, [true, true, true]);
    assert_eq!(rows, every_row_once());
}
