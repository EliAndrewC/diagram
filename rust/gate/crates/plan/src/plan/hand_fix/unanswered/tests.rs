// Which commits a kept row answers for, and where it goes when its commit is replayed.

use std::path::Path;

use karo_gate_core::plan::git_line;
use serde_json::json;

use super::super::super::rule_first::tests::world;
use super::super::super::tests::git;
use super::super::{all, kept_at, put, shapes_process};
use super::{follow, unanswered};

fn commit(root: &Path, path: &str, said: &str) -> String {
    let at = root.join(path);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, said).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", said]);
    git_line(root, &["rev-parse", "HEAD"])
}

fn keep(root: &Path, id: &str) {
    let of = |form: &str| git_line(root, &["show", "-s", form, id]);
    let row = json!({"commit": id, "subject": of("--format=%s"), "authored": of("--format=%at")});
    put(&kept_at(root, id), &row).unwrap();
}

// `id` picked onto a line of its own from `onto`: the commit it becomes.
fn picked(root: &Path, onto: &str, id: &str) -> String {
    git(root, &["checkout", "-q", "--detach", onto]);
    commit(root, "docs/other.md", "another's work");
    git(root, &["cherry-pick", id]);
    git_line(root, &["rev-parse", "HEAD"])
}

// Would catch a tool's commit or a hand-in asked for answers, a fix passed over, and answers lost to a pick.
// Asserts HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept.
#[test]
fn a_fix_is_unanswered_until_its_answers_or_those_of_its_pick_are_kept() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let base = git_line(&root, &["rev-parse", "HEAD"]);
    commit(&root, "specs/a.md", "a filing");
    commit(&root, "rust/a.rs", "eject: revert T1");
    let judged = "builder-steps: \"brief\" - adopt by its reader (r1)";
    commit(&root, "rust/gate/crates/checks/builder-steps.json", judged);
    let rolled =
        "land: CLAUDE.md rolled over by topic at the md-size bar (make file-staged, 477 T463)";
    commit(&root, "rust/gate/CLAUDE.md", rolled);
    commit(&root, "rust/b.rs", "a task\n\nLedger-rows: by the hand-in");
    let fix = commit(&root, "scripts/a.sh", "a fix by hand");
    let bare = |to: &str| {
        let which = format!("{base}..{to}");
        unanswered(&root, &common, &[&which], &shapes_process)
    };
    assert_eq!(bare(&fix), [(fix.clone(), "a fix by hand".to_owned())]);
    keep(&root, &fix);
    assert!(bare(&fix).is_empty());
    let new = picked(&root, &base, &fix);
    assert_ne!(new, fix);
    let left = bare(&new);
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].1, "another's work");
}

// Would catch the answers left with a commit that lands nowhere, and those of a landed fix taken from it by its own later copy.
// Asserts HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept.
#[test]
fn the_answers_follow_a_replayed_commit_and_stay_with_a_landed_one() {
    let (root, _dir) = world();
    let common = root.join(".git");
    let base = git_line(&root, &["rev-parse", "HEAD"]);
    let fix = commit(&root, "scripts/a.sh", "a fix by hand");
    keep(&root, &fix);
    let at = || all(&common)[0]["commit"].as_str().unwrap().to_owned();
    follow(&root, &common, &base, &fix);
    assert_eq!(at(), fix);
    let new = picked(&root, &base, &fix);
    follow(&root, &common, &base, &new);
    assert_eq!((at(), all(&common).len()), (new.clone(), 1));
    // reverted, then picked again on the same line
    git(&root, &["revert", "--no-edit", "HEAD"]);
    git(&root, &["cherry-pick", &new]);
    follow(&root, &common, &new, "HEAD");
    assert_eq!(at(), new);
    // nothing of this one was filed
    follow(&root, &common, "HEAD", "HEAD");
    assert_eq!(at(), new);
}
