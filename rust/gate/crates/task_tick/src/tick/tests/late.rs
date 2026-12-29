// A tick keeps a late note open as a box of its own: one marked late at its filing, and one its task's last hand-in's commit does not hold,
// filed after it.

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::ci::fixtures::{put, task_files};

use super::super::cli_with;
use super::words;
use crate::tests::{env_of, held_repo, root_of, REASON};

// A file of the feature's `tasks/`.
fn read(root: &std::path::Path, name: &str) -> String {
    let tasks = root.join("specs/open/features/9001-x/tasks");
    std::fs::read_to_string(tasks.join(name)).unwrap()
}

// A tick of a task with a note folded in late (its builder in flight) keeps that note open as a box of its own, never archived with the
// task unbuilt; a plain note is archived with it.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_tick_keeps_a_late_note_open_as_a_box_of_its_own() {
    use karo_gate_plan::plan::folded::{FOLDED, LATE};
    let dir = held_repo("late");
    let root = root_of(&dir);
    let tasks = crate::tests::TASKS.replace(
        "- [ ] T02 the second\n",
        &format!("- [ ] T02 the second\n{FOLDED}a lint\n{FOLDED}a quote{LATE}b4 held T02]\n"),
    );
    task_files(&root.join("specs/open/features/9001-x"), &tasks);
    let env = crate::tests::env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("KARO_GATE_TREE", &root.to_string_lossy()),
    ]);
    let done = cli_with(&words(&["9001", "T02", "built"]), &root, &env);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains("tick: kept open T02a"),
        "{}",
        done.stdout
    );
    let kept = read(&root, "F9001.T02a.md");
    let title = "title: a quote (folded into T02 late, b4 held T02";
    assert!(kept.contains(title), "{kept}");
    // the note that is not late stays in the ticked task's file, and the late one stands there no more
    let rode = read(&root, "closed/F9001.T02.md");
    assert!(
        rode.matches(FOLDED).count() == 1 && rode.contains(&format!("{FOLDED}a lint\n")),
        "{rode}"
    );
}

// A note folded in under T02 after its hand-in's commit was made is not in that commit's file of T02, so its builder never saw it, and the
// tick keeps it open as a box of its own. Its filing wrote no late mark, because the carry had deleted the task's refs and it found no one
// in flight. A note the commit held rides with T02.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_note_the_hand_in_s_commit_does_not_hold_is_kept_open_at_the_tick() {
    use karo_gate_plan::plan::folded::FOLDED;
    let dir = held_repo("late-after-hand-in");
    let root = root_of(&dir);
    let held = crate::tests::TASKS.replace(
        "- [ ] T02 the second\n",
        &format!("- [ ] T02 the second\n{FOLDED}a lint\n"),
    );
    task_files(&root.join("specs/open/features/9001-x"), &held);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T02: built"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T01,T02\", \"commit\": \"{sha}\", \"handed_in\": true}}\n");
    let pool = root.join(".git").join(karo_text::names::POOL_LOG);
    std::fs::write(&pool, done).unwrap();
    let after = held.replace(
        &format!("{FOLDED}a lint\n"),
        &format!("{FOLDED}a lint\n{FOLDED}a slip\n"),
    );
    task_files(&root.join("specs/open/features/9001-x"), &after);
    let env = env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("KARO_GATE_TREE", &root.to_string_lossy()),
    ]);
    let ticked = cli_with(&words(&["9001", "T02", "built"]), &root, &env);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    let short: String = sha.chars().take(10).collect();
    let kept = read(&root, "F9001.T02a.md");
    let title = format!("title: a slip (folded into T02 late, filed after T02's hand-in {short}:");
    assert!(kept.contains(&title), "{kept}");
    let rode = read(&root, "closed/F9001.T02.md");
    assert!(
        rode.matches(FOLDED).count() == 1 && rode.contains(&format!("{FOLDED}a lint\n")),
        "{rode}"
    );
}

// Would catch a late note's own task that `make tick` cannot close, stopped for a tasks.md the standalone tasks do not have, as
// S1994a's was.
// Asserts SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open.
#[test]
fn a_late_note_s_lettered_task_is_ticked_as_any_standalone_one() {
    let dir = held_repo("tick-lettered");
    let root = root_of(&dir);
    std::fs::remove_file(root.join("docs/process/approach-checklist.md")).unwrap();
    let text = "---\nid: S7a\ntitle: seven\ntype: Lane\n---\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S7a.md", text);
    let env = env_of(&[("PLAN_REVIEW_OK", REASON)]);
    let said = cli_with(&words(&["standalone", "S7a", "seen to work"]), &root, &env);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let closed = root.join("specs/closed/standalone-tasks/S7a.md");
    assert!(closed.is_file() && !root.join("specs/open/standalone-tasks/S7a.md").exists());
}
