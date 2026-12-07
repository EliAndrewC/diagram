//! 477 T37 and T42: a tick keeps a late note open as a box of its own - one marked late at its filing (T37), and one its task's
//! last hand-in's commit does not hold, filed after it (T42).

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::cli_with;
use super::words;
use crate::tests::{env_of, repo, root_of, REASON};

/// 477 T37, RED FIRST: a tick of a task with a note folded in late (its builder in flight) keeps that note open as a box of its own,
/// never archived with the task unbuilt; a plain note is archived with it.
#[test]
fn a_tick_keeps_a_late_note_open_as_a_box_of_its_own() {
    use l7r_gate_plan::plan::folded::{FOLDED, LATE};
    let dir = repo("late");
    let root = root_of(&dir);
    let tasks = crate::tests::TASKS.replace(
        "- [ ] T02 the second\n",
        &format!("- [ ] T02 the second\n{FOLDED}a lint\n{FOLDED}a quote{LATE}b4 held T02]\n"),
    );
    put(&root, "specs/9001-x/tasks.md", &tasks);
    let env = crate::tests::env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("L7R_GATE_TREE", &root.to_string_lossy()),
    ]);
    let done = cli_with(&words(&["9001", "T02", "built"]), &root, &env);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains("tick: kept open T02a"),
        "{}",
        done.stdout
    );
    let open = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    let kept = open.contains("- [ ] T02a a quote (folded into T02 late, b4 held T02");
    assert!(kept, "{open}");
    let archived = std::fs::read_to_string(root.join("specs/9001-x/tasks-done.md")).unwrap();
    let rode = archived.contains(&format!("{FOLDED}a lint\n")) && !archived.contains("a quote");
    assert!(rode, "{archived}");
}

/// 477 T42, RED FIRST: a note folded in under T02 after its hand-in's commit was made - in the window where the carry has deleted
/// the task's refs and its landing has not yet ticked it, so its filing read no one in flight and wrote no late mark - is not in that
/// commit's tasks.md, so its builder never saw it: the tick keeps it open as a box of its own; a note the commit held rides with T02.
#[test]
fn a_note_the_hand_in_s_commit_does_not_hold_is_kept_open_at_the_tick() {
    use l7r_gate_plan::plan::folded::FOLDED;
    let dir = repo("late-after-hand-in");
    let root = root_of(&dir);
    let held = crate::tests::TASKS.replace(
        "- [ ] T02 the second\n",
        &format!("- [ ] T02 the second\n{FOLDED}a lint\n"),
    );
    put(&root, "specs/9001-x/tasks.md", &held);
    git(&root, &["commit", "-qam", "9001 T02: built"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T01,T02\", \"commit\": \"{sha}\", \"handed_in\": true}}\n");
    let pool = root.join(".git").join(l7r_shared::builder_queue::LOG);
    std::fs::write(&pool, done).unwrap();
    let after = held.replace(
        &format!("{FOLDED}a lint\n"),
        &format!("{FOLDED}a lint\n{FOLDED}a slip\n"),
    );
    put(&root, "specs/9001-x/tasks.md", &after);
    let env = env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("L7R_GATE_TREE", &root.to_string_lossy()),
    ]);
    let ticked = cli_with(&words(&["9001", "T02", "built"]), &root, &env);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    let short: String = sha.chars().take(10).collect();
    let open = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    let kept =
        format!("- [ ] T02a a slip (folded into T02 late, filed after T02's hand-in {short}:");
    assert!(open.contains(&kept), "{open}");
    let archived = std::fs::read_to_string(root.join("specs/9001-x/tasks-done.md")).unwrap();
    let rode = archived.contains(&format!("{FOLDED}a lint\n")) && !archived.contains("a slip");
    assert!(rode, "{archived}");
}
