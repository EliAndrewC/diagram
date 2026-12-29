// A HAND-IN THAT CHANGES ANOTHER TASK'S FILE (S1548): the file is named beside the hand-in's line, and where `staging` closed that task
// meanwhile the change goes into its closed file.

use karo_gate_core::ci::fixtures::{git, put};

use super::standalone::{filed_beside, files, hand_in_as, CLOSED, LARGE, OPEN, OWN};
use super::{handed, World, STAGING, WORK};

// Would catch: an edit of another task's file taken in without a word, or left in the open copy of a task that `staging` closed meanwhile;
// and the hand-in's own files or a filing named beside it.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.others_files_said, UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id
#[test]
fn an_edit_of_another_task_s_file_is_said_and_goes_where_that_task_closed() {
    let w = World::new("flow-standalone-others");
    let other = OWN.replace("S2", "S3");
    let [open, closed] = [OPEN, CLOSED].map(|p| p.replace("S2", "S3"));
    filed_beside(&w, &[(&open, &other)]);
    let later = w.root.parent().unwrap().join("later");
    let at = later.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    std::fs::remove_file(later.join(&open)).unwrap();
    let done = other.replace("\nresearch:", "\nverify: DONE. seen\nresearch:");
    put(&later, &closed, &done);
    git(&later, &["add", "-A"]);
    git(&later, &["commit", "-qm", "S3: closed"]);
    git(
        &w.root,
        &["update-ref", STAGING, &git(&later, &["rev-parse", "HEAD"])],
    );
    put(&w.tree, &open, &format!("{other}\nMore.\n"));
    let new = OPEN.replace("S2", "S4");
    put(&w.tree, &new, &OWN.replace("S2", "S4"));
    put(&w.tree, WORK, LARGE);
    let said = hand_in_as(&w, "S2: the flow's work\n\nDecisions: none");
    handed(&said);
    let why = format!(
        "it changes 1 file(s) under specs/ that are not its own task's or feature's: {closed} - "
    );
    assert!(said.stdout.contains(&why), "{}", said.stdout);
    assert_eq!(
        files(&w, &w.tip(STAGING)),
        [CLOSED.to_owned(), closed.clone(), new]
    );
    let text = git(&w.root, &["show", &format!("{STAGING}:{closed}")]);
    assert_eq!(text, format!("{done}\nMore."));
}
