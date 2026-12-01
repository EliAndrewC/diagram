//! 468 T36, RED FIRST: a `make task-add` still running in the builder's tree when `make builder-done` ran had its box and section
//! swept into the task's hand-in (463 T90's 4f5877ceb4 carried a duplicate T103, 2026-12-01). The filing's own mark in the tree's git
//! directory (`l7r_gate_task::task_add::in_flight`) names its text: the hand-in commits the task's work without it, says so, and puts
//! it back in the tree uncommitted; a mark whose writer is gone is stale, its text carried as a filing that ended.

use super::{done, handed, landed, pool};
use l7r_gate_core::ci::fixtures::{git, put};

const BOX: &str = "- [ ] T50 a find filed while the hand-in ran\n      research: rendering\n";
const SECTION: &str = "### T50 (<why: a stub>)\n\n";

/// The tree's tasks.md and plan.md with the filing's text in, and its mark written for `pid`.
fn filing(tree: &std::path::Path, pid: u32) {
    let tasks = std::fs::read_to_string(tree.join("specs/451-x/tasks.md")).unwrap();
    put(tree, "specs/451-x/tasks.md", &format!("{tasks}{BOX}"));
    put(tree, "specs/451-x/plan.md", SECTION);
    let dir = std::path::PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"]))
        .join("l7r-filing");
    let mark = serde_json::json!({"pid": pid, "spec": "specs/451-x", "tid": "T50", "box": BOX, "section": SECTION});
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("451-x-T50.json"), mark.to_string()).unwrap();
}

#[test]
fn a_filing_still_running_is_left_out_of_the_hand_in_named_and_put_back() {
    let (_dir, root, tree) = pool("hand-in-stray");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    filing(&tree, std::process::id());
    let said = super::handed(&tree, "clone", &super::clear);
    landed(&said);
    assert_eq!(done(&root).1, "rust/held.rs", "{}", said.stdout);
    assert!(
        said.stdout.contains("left out of the hand-in: 451-x T50's box in specs/451-x/tasks.md and its section in specs/451-x/plan.md")
            && said.stdout.contains("a make task-add still running in this tree"),
        "{}",
        said.stdout
    );
    // the running filing's text is in the tree again, for its own end to keep or take out
    let tasks = std::fs::read_to_string(tree.join("specs/451-x/tasks.md")).unwrap();
    assert!(tasks.ends_with(BOX), "{tasks}");
    assert_eq!(
        std::fs::read_to_string(tree.join("specs/451-x/plan.md")).unwrap(),
        SECTION
    );
}

#[test]
fn a_filing_whose_writer_is_gone_is_carried_as_one_that_ended() {
    let (_dir, root, tree) = pool("hand-in-stray-stale");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    filing(&tree, u32::MAX);
    let said = handed(&tree, "clone", &super::clear);
    landed(&said);
    assert!(!said.stdout.contains("left out"), "{}", said.stdout);
    assert_eq!(
        done(&root).1,
        "rust/held.rs\nspecs/451-x/plan.md\nspecs/451-x/tasks.md"
    );
}

#[test]
fn a_hand_in_whose_only_change_is_a_running_filing_has_nothing_to_commit() {
    let (_dir, root, tree) = pool("hand-in-stray-only");
    filing(&tree, std::process::id());
    let said = handed(&tree, "clone", &super::clear);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr.contains("left out of the hand-in"),
        "{}",
        said.stderr
    );
    assert!(!super::holds(&root, super::DONE));
    assert!(std::fs::read_to_string(tree.join("specs/451-x/tasks.md"))
        .unwrap()
        .ends_with(BOX));
}

/// The filings' lock that cannot be taken (a directory stands at its path): the hand-in refuses and does nothing.
#[test]
fn a_filing_lock_that_cannot_be_taken_refuses_the_hand_in() {
    let (_dir, root, tree) = pool("hand-in-stray-lock");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let gitdir = std::path::PathBuf::from(git(&tree, &["rev-parse", "--absolute-git-dir"]));
    std::fs::create_dir_all(gitdir.join("l7r-filing.lock")).unwrap();
    let said = handed(&tree, "clone", &super::clear);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr.contains("hand-in: refused - nothing done"),
        "{}",
        said.stderr
    );
    assert!(!super::holds(&root, super::DONE));
}
