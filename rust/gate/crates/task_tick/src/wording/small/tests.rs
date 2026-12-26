// A section that says small change hands in and ticks with no plan review while its code lines stay under the setting, and never past it.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::super::{hand_in_refusal, refusal};
use super::over;
use crate::tests::{held_repo, root_of};

const SECTION: &str =
    "## T01 x\n\n- **Approach**: a word.\n\n**Small change.** One bound is mended.\n";

// A repository whose setting is `most` code lines.
fn limited(tag: &str, most: &str) -> (l7r_os::tempdir::TempDir, PathBuf) {
    let dir = held_repo(tag);
    let root = root_of(&dir);
    limit(&root, most);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the setting"]);
    (dir, root)
}

fn limit(root: &Path, most: &str) {
    let row = json!({"small-change-lines": {"state": most}});
    put(root, "docs/settings/switches.json", &row.to_string());
}

fn handed_in(root: &Path) -> String {
    let d = root.join("specs/open/features/9001-x");
    hand_in_refusal(root, &d, "T01", Some(SECTION), &[]).unwrap()
}

fn fns(n: usize) -> String {
    (0..n).fold(String::new(), |t, i| t + &format!("fn f{i}() {{}}\n"))
}

// Would catch a hand-in that asks a review of a change under the setting, or takes one that reaches it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_hand_in_passes_one_line_under_the_setting_and_is_refused_at_it() {
    let (_dir, root) = limited("small-hand-in", "5");
    // a new file's comments, blank lines and unit tests, a file of tests and a document count nothing
    let tail = "\n// why\n#[cfg(test)]\nmod t {\n    fn a() {}\n}\n";
    put(&root, "rust/a.rs", &(fns(4) + tail));
    put(&root, "rust/tests/b.rs", &fns(9));
    put(&root, "docs/c.md", &fns(9));
    assert_eq!(handed_in(&root), "");
    put(&root, "rust/a.rs", &(fns(5) + tail));
    let said = handed_in(&root);
    let why = "changes 5 code lines and only one under 5";
    assert!(said.contains(why), "{said}");
    let why = "dispatch the plan review it prints, then run make builder-done again";
    assert!(said.ends_with(why), "{said}");
    // the same lines tracked, as a hand-in's applied work stands
    git(&root, &["add", "-A"]);
    assert_eq!(handed_in(&root), said);
}

// Would catch a setting of 0, or one that does not read, letting changes by unreviewed.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_setting_of_none_reviews_every_change_and_so_does_a_diff_git_does_not_give() {
    let (_dir, root) = limited("small-none", "0");
    assert!(handed_in(&root).contains("only one under 0 ("));
    limit(&root, "many");
    assert!(handed_in(&root).contains("only one under 0 ("));
    let said = over(&root, "T01", None, "then tick").unwrap();
    assert!(said.contains("git gave no diff"), "{said}");
}

// Would catch a builder that writes the line to get by a review that found a fault.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_blocked_verdict_is_not_passed_by_the_line() {
    let (_dir, root) = limited("small-blocked", "5");
    let d = root.join("specs/open/features/9001-x");
    let ruled = |verdict: &str| {
        let row = json!({"blocks": {"## T01 x": {"verdict": verdict, "sha256": "0"}}});
        l7r_records::features::testkit::review(&d, &row.to_string());
        handed_in(&root)
    };
    let said = ruled("BLOCKED");
    assert!(said.contains("its plan review ruled BLOCKED"), "{said}");
    assert_eq!(ruled("CLEAR"), "");
}

// Would catch a tick that lets by a commit past the setting, or that adds up a task's hand-ins.
// Asserts PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed.
#[test]
fn a_tick_counts_each_of_the_task_s_commits_by_itself() {
    let (_dir, root) = limited("small-tick", "5");
    let d = root.join("specs/open/features/9001-x");
    let ask = || refusal(&root, &d, "T01", Some(SECTION)).unwrap();
    let said = ask();
    let why = "section says small change, but it has no `make task-start`";
    assert!(said.contains(why), "{said}");
    let start = json!({"feature": "9001-x", "task": "T01", "utc": "2000-01-01T00:00:00Z"});
    std::fs::write(root.join(".git/task-starts.jsonl"), format!("{start}\n")).unwrap();
    // each a hand-in of the task's own, as the pool's log names it
    let mut log = String::new();
    let mut hand_in = |name: &str, lines: usize| {
        put(&root, &format!("rust/{name}.rs"), &fns(lines));
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", name]);
        let commit = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
        let row = json!({"event": "done", "tree": "/b", "detail": "9001 T01", "commit": commit, "handed_in": true});
        log += &format!("{row}\n");
        std::fs::write(root.join(".git/builder-pool.log"), &log).unwrap();
        ask()
    };
    assert_eq!(hand_in("a", 4), "");
    assert_eq!(hand_in("b", 4), "");
    let said = hand_in("c", 6);
    assert!(said.contains("changes 6 code lines"), "{said}");
    assert!(said.ends_with("then tick"), "{said}");
}
