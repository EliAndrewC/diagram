// The files of a feature that every clone appends rows to: `specs/open/features/*/rulings/<subject>.jsonl`, the rulings on no one task, and
// `specs/open/features/*/claims-carried.jsonl`, the claims carries. The tree's own `.gitattributes` gives both to git's union driver, so that a
// criss-cross of two filings, each side appending a row, merges clean and stops no merge of `staging` or `main`.

use std::path::Path;
use std::process::Command;

use karo_gate_core::ci::fixtures::{git, put};

use crate::held::repo;

// The tree's own `.gitattributes`, the rules by which every clone merges. They are what is tested, so the live file is read: over a
// copy the tests would hold git's union driver alone, and only a rule dropped or broken there turns them red.
fn attributes() -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../.gitattributes");
    std::fs::read_to_string(at).unwrap()
}

// Appends `row` to `path` and commits it on the branch checked out.
fn append(root: &Path, path: &str, row: &str) {
    let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
    put(root, path, &format!("{text}{row}\n"));
    git(root, &["commit", "-qam", row]);
}

// Whether `git merge` of `other` into the branch checked out ended clean.
fn merged(root: &Path, other: &str) -> bool {
    let done = karo_gate_core::spawn::output(Command::new("git").arg("-C").arg(root).args([
        "merge",
        "-q",
        "--no-edit",
        other,
    ]))
    .unwrap();
    done.status.success()
}

// A criss-cross of `path`: two branches each append a row, each merges the other's first row, each appends again, and one merges the
// other, which then has two merge bases. Returns every merge's outcome and the file's sorted rows.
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
    // main merges b's first row alone, since the tip of `b` holds a1 already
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

// Asserts LOG_ENTRY_IN_ITS_OWN_FILE.committed_log_merges_by_union.
#[test]
fn a_criss_cross_of_two_appended_rulings_merges_clean() {
    // with no `specs/**/rulings/*.jsonl merge=union` line the first merge stops on the file
    let (outcomes, rows) = criss_cross(
        "appended-rulings",
        "specs/open/features/485-x/rulings/red-gate.jsonl",
    );
    assert_eq!(outcomes, [true, true, true]);
    assert_eq!(rows, every_row_once());
}

// Asserts LOG_ENTRY_IN_ITS_OWN_FILE.committed_log_merges_by_union.
#[test]
fn a_criss_cross_of_two_appended_carries_merges_clean() {
    let (outcomes, rows) = criss_cross(
        "appended-carries",
        "specs/open/features/405-x/claims-carried.jsonl",
    );
    assert_eq!(outcomes, [true, true, true]);
    assert_eq!(rows, every_row_once());
}
