// The direct route ticks nothing: a hand-in's commit holds its task's tick, so main takes the tick with the work - the route pushes
// `develop`'s tip, or a pick, makes no tick commit of its own, owes the session no tick, and leaves the done refs to the step that
// reads the hand-in landed.

use std::cell::Cell;

use super::*;

// The files of the tasks folder of the feature `spec` as `origin`'s main holds them, those of its finished tasks under `closed/`.
fn held_by_main(origin: &Path, spec: &str) -> String {
    let at = format!("refs/heads/main:specs/open/features/{spec}/tasks");
    git(origin, &["ls-tree", "-r", "--name-only", &at])
}

// The hand-in's commit ticks its own box: main is `develop`'s tip itself, its box ticked by that commit, with no tick commit on it,
// no `ticked` on the line and no `owed` line; the done ref stands for the step to drop.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn the_direct_route_makes_no_tick_commit_and_main_holds_the_hand_in_s_own_tick() {
    let (w, origin) = world("direct-no-tick");
    let s = super::super::promoted::handed_in_saying(
        &w,
        "T01",
        "T08 nobody's yet",
        &[BLOCKING],
        "77 T01 handed in",
    );
    done_ref(&w, "T01", &s);
    let mirrored = Cell::new(0);
    let mirror = |_: &Path| {
        mirrored.set(mirrored.get() + 1);
        Ok(())
    };
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    // main took develop's tip, and nothing on it
    assert_eq!(bare_main(&origin), s);
    let files = held_by_main(&origin, "77-x");
    assert_eq!(files, "F77.T08.md\nclosed/F77.T01.md");
    assert_eq!(mirrored.get(), 1);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], true, "{l}");
    assert!(l["ticked"].is_null() && l["tick_why"].is_null(), "{l}");
    assert_eq!(owed_lines(&w), Vec::<Value>::new());
    assert_ne!(done_refs_left(&w), "");
}

// A repair spanning features (`77 T02,78:T01`, filed under 77 once 78's T01 was ejected) is read per feature on the direct route -
// its blocking task found among 78's tasks - and main takes it as it is, no box ticked by the route.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_hand_in_spanning_features_is_blocking_by_its_other_feature_s_box() {
    let (w, origin) = world("direct-spanning");
    // 78's tasks beside 77's, its T01 blocking
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    file_tasks(&side, "78-y", &format!("{BLOCKING}\nT08 left open"));
    file_tasks(
        &side,
        "77-x",
        "T02 [bugfix] its own feature's part\nT08 left open",
    );
    // its own subject, as a real hand-in's: the carried rule reads a commit by its author time and subject
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "77 T02,78:T01 handed in"]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": "77 T02,78:T01",
        "commit": sha, "handed_in": true});
    std::fs::write(
        w.common.join(karo_text::names::POOL_LOG),
        format!("{line}\n"),
    )
    .unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(bare_main(&origin), sha, "{l}");
    assert_eq!(l["tasks"], serde_json::json!(["77 T02,78:T01"]));
    assert!(l["ticked"].is_null(), "{l}");
    assert_eq!(held_by_main(&origin, "77-x"), "F77.T02.md\nF77.T08.md");
    assert_eq!(held_by_main(&origin, "78-y"), "F78.T01.md\nF78.T08.md");
}

// A hand-in whose commit's message cannot be read (no such object) keeps its done line's tasks.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_hand_in_whose_message_cannot_be_read_keeps_its_tasks() {
    let (w, _origin) = world("direct-completed-unread");
    let h = crate::log::HandIn {
        feature: "77".into(),
        tasks: vec!["T01".into(), "T02".into()],
        commit: "0".repeat(40),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    assert_eq!(direct::completed(&w.root, &h), h);
}

// A task the hand-in's message builds inside it (`Built here: T02`) is completed by it though its `Completes:` line names only T01;
// a task named by neither line (T03) is not.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_task_built_inside_the_hand_in_is_completed_by_it() {
    let (w, _origin) = world("direct-completed-built");
    let message = "77 T01: work\n\nCompletes: T01\nBuilt here: T02 - its piece\n\nDecisions: none";
    let commit = git(&w.root, &["commit-tree", "HEAD^{tree}", "-m", message]);
    let h = crate::log::HandIn {
        feature: "77".into(),
        tasks: vec!["T01".into(), "T02".into(), "T03".into()],
        commit,
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let done = direct::completed(&w.root, &h);
    assert_eq!(done.tasks, vec!["T01".to_owned(), "T02".to_owned()]);
}

// A task its message leaves open is completed once every rest it was filed as is closed at the tree's HEAD, and not while one is
// open there.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_task_left_open_to_closed_rests_alone_is_completed() {
    let (w, _origin) = world("direct-completed-rests");
    file_tasks(&w.root, "77-x", "T08 open");
    karo_gate_core::ci::fixtures::tasks_done(
        &w.root,
        "specs/open/features/77-x",
        &["T01 done", "T09 withdrawn"],
    );
    git(&w.root, &["add", "-A"]);
    let message = "77 T01: work\n\nCompletes: T01\nLeaves open: T02 -> T09\nLeaves open: T03 -> T08\n\nDecisions: none";
    git(&w.root, &["commit", "-qm", message]);
    let h = crate::log::HandIn {
        feature: "77".into(),
        tasks: vec!["T01".into(), "T02".into(), "T03".into()],
        commit: git(&w.root, &["rev-parse", "HEAD"]),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let done = direct::completed(&w.root, &h);
    assert_eq!(done.tasks, ["T01", "T02"]);
}
