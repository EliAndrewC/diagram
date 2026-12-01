//! 468 T36, RED FIRST: a filing keeps its in-flight mark in the tree's git directory while it runs, for a hand-in to leave its text
//! out; a title an open box already holds is refused; a filing kept on a quick already red says so last.

use l7r_gate_core::ci::fixtures::put;

use super::{quick_repo, words};
use crate::tests::env_of;

fn cli(root: &std::path::Path, title: &str) -> crate::Reply {
    super::super::cli_with(&words(&["9001"]), root, title, &env_of(&[]))
}

#[test]
fn a_filing_s_mark_names_its_text_while_it_runs_and_is_gone_at_its_end() {
    let (_dir, root) = quick_repo("in-flight-mark");
    put(
        &root,
        "early.sh",
        "cat .git/l7r-filing/*.json > seen 2>&1\nexit 0\n",
    );
    let said = cli(&root, "a find");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let seen: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("seen")).unwrap()).unwrap();
    assert_eq!(seen["spec"], "specs/9001-x");
    assert_eq!(seen["pid"], std::process::id());
    let tid = seen["tid"].as_str().unwrap();
    assert_eq!(
        seen["box"],
        format!("- [ ] {tid} a find\n      research: rendering\n")
    );
    assert!(seen["section"]
        .as_str()
        .unwrap()
        .starts_with(&format!("### {tid} ")));
    let left = std::fs::read_dir(root.join(".git/l7r-filing"))
        .unwrap()
        .count();
    assert_eq!(left, 0, "the mark outlived its filing");
}

#[test]
fn a_title_an_open_box_holds_word_for_word_is_refused_naming_it() {
    let (_dir, root) = quick_repo("in-flight-twice");
    assert_eq!(cli(&root, "the same find").code, 0);
    let before = std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap();
    let again = cli(&root, " the same find ");
    assert_eq!(again.code, 2, "{}", again.stdout);
    assert!(
        again
            .stderr
            .contains("already holds this title word for word in 9001-x/tasks.md"),
        "{}",
        again.stderr
    );
    assert_eq!(
        std::fs::read(root.join("specs/9001-x/tasks.md")).unwrap(),
        before
    );
}

#[test]
fn a_filing_kept_on_a_quick_already_red_says_so_last() {
    let (_dir, root) = quick_repo("in-flight-already");
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{}- [ ] GM review (FR-401)\n", crate::tests::TASKS),
    );
    let kept = cli(&root, "a clean line");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    let last = kept.stderr.lines().last().unwrap_or_default();
    assert!(last.contains("FILED and kept"), "{}", kept.stderr);
}
