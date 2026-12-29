// ONE ID TAKEN BY TWO WRITERS, met at the hand-in that brings the second.

use karo_gate_core::ci::fixtures::{git, put};

use super::{handed, World, SPEC, STAGING, WORK};

// T07's file as the pool tree files it, or another id's.
fn own(id: &str) -> String {
    format!("---\nid: F900.{id}\ntitle: a find of the work\ntype: Lane\n---\n\nWhy.\n")
}

// `staging` with `line` written by hand at the end of the feature's `tasks.md`: its new tip.
fn with_line(w: &World, line: &str) -> String {
    let lists = format!("{SPEC}/tasks.md");
    let text = git(&w.root, &["show", &format!("{STAGING}:{lists}")]);
    let line_at = w.root.parent().unwrap().join("line");
    let at = line_at.to_string_lossy().into_owned();
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &at, STAGING],
    );
    put(&line_at, &lists, &format!("{text}\n{line}"));
    git(&line_at, &["commit", "-qam", "900: a line written by hand"]);
    let tip = git(&line_at, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&w.root, &["update-ref", STAGING, &tip]);
    tip
}

// Two writers take one id, each where the other's is not to be seen: the pool tree files T07 as a file, and `staging` gains a finished
// T07 that is a line. The hand-in is refused with nothing committed and the work kept; the file given another id, it is taken.
// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn a_hand_in_whose_task_file_takes_the_id_of_a_finished_line_on_staging_is_refused() {
    let w = World::new("flow-hand-in-one-id-twice");
    put(&w.tree, &format!("{SPEC}/tasks/F900.T07.md"), &own("T07"));
    let tip = with_line(
        &w,
        "- [x] T07 [kind: docs/tooling] another task\n      research: rendering\n",
    );
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let says = "feature 900: task id T07 is on two task lines at ";
    assert!(said.stderr.contains(says), "{}", said.stderr);
    assert_eq!(w.tip(STAGING), tip);
    let file = w.tree.join(format!("{SPEC}/tasks/F900.T07.md"));
    assert!(file.is_file());
    assert!(w.tree.join(WORK).is_file());
    std::fs::remove_file(&file).unwrap();
    put(&w.tree, &format!("{SPEC}/tasks/F900.T08.md"), &own("T08"));
    handed(&w.hand_in());
    assert!(w.ticked_at(&w.tip(STAGING), "T01"));
}

// An open task's line on `staging` is no task, so its id is on one task alone and the move is not stopped: that file is T07.
// Asserts SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move.
#[test]
fn a_hand_in_beside_an_open_line_of_its_task_file_s_id_is_taken() {
    let w = World::new("flow-hand-in-open-line");
    put(&w.tree, &format!("{SPEC}/tasks/F900.T07.md"), &own("T07"));
    with_line(&w, "- [ ] T07 [kind: docs/tooling] another task\n");
    handed(&w.hand_in());
    let tasks = w.tasks_at(&w.tip(STAGING));
    assert!(tasks.contains("a find of the work"), "{tasks}");
    assert!(!tasks.contains("another task"), "{tasks}");
}
