// THE DIRECT ROUTE TICKS NOTHING (486 T06, plan D3; spec US1 scenario 3, FR-003): a hand-in's commit holds its task's tick (486
// T05), so main takes the tick with the work - the route pushes `develop`'s tip, or a pick, and makes no tick commit of its own,
// owes the session no tick and leaves the done refs to the step that reads the hand-in landed. Before it the route ticked every
// hand-in it put on main (461 T233) in a commit of its own.

use std::cell::Cell;

use super::*;

// The hand-in's commit ticks its own box (486 T05's hand-in): main is `develop`'s tip itself, its box ticked by that commit, with no
// tick commit on it, no `ticked` on the line and no `owed` line; the done ref stands for the step to drop.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn the_direct_route_makes_no_tick_commit_and_main_holds_the_hand_in_s_own_tick() {
    let (w, origin) = world("direct-no-tick");
    let ticked_box = BLOCKING.replacen("- [ ]", "- [x]", 1);
    let s = handed_in(
        &w,
        "T01",
        &format!("{ticked_box}\n- [ ] T08 nobody's yet"),
        "",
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
    let boxes = git(&origin, &["show", "refs/heads/main:specs/77-x/tasks.md"]);
    assert!(boxes.contains("- [x] T01 [blocking]"), "{boxes}");
    assert!(boxes.contains("- [ ] T08 nobody's yet"), "{boxes}");
    assert_eq!(mirrored.get(), 1);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], true, "{l}");
    assert!(l["ticked"].is_null() && l["tick_why"].is_null(), "{l}");
    assert_eq!(owed_lines(&w), Vec::<Value>::new());
    assert_ne!(done_refs_left(&w), "");
}

// 464 T129: a repair spanning features (`77 T02,78:T01`, filed under 77 once 78's T01 was ejected, 464 T111) is read per
// feature on the direct route - its blocking task found in 78's tasks.md - and main takes it as it is, no box ticked by the route.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_hand_in_spanning_features_is_blocking_by_its_other_feature_s_box() {
    let (w, origin) = world("direct-spanning");
    // 78's tasks.md on main from the start, its T01 box blocking
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/78-y")).unwrap();
    std::fs::write(
        side.join("specs/78-y/tasks.md"),
        format!("{BLOCKING}\n- [ ] T08 left open\n"),
    )
    .unwrap();
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    std::fs::write(
        side.join("specs/77-x/tasks.md"),
        "- [ ] T02 [bugfix] its own feature's part\n- [ ] T08 left open\n",
    )
    .unwrap();
    // its own subject, as a real hand-in's: the carried rule reads a commit by its author time and subject
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "77 T02,78:T01 handed in"]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": "77 T02,78:T01",
        "commit": sha, "handed_in": true});
    std::fs::write(
        w.common.join(l7r_shared::names::POOL_LOG),
        format!("{line}\n"),
    )
    .unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(bare_main(&origin), sha, "{l}");
    assert_eq!(l["tasks"], serde_json::json!(["77 T02,78:T01"]));
    assert!(l["ticked"].is_null(), "{l}");
    let on77 = git(&origin, &["show", "refs/heads/main:specs/77-x/tasks.md"]);
    assert!(on77.contains("- [ ] T02 [bugfix]"), "{on77}");
    let on78 = git(&origin, &["show", "refs/heads/main:specs/78-y/tasks.md"]);
    assert!(on78.contains("- [ ] T01 [blocking]"), "{on78}");
}

// 461 T247: a hand-in whose commit's message cannot be read (no such object) keeps its done line's tasks, as before.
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

// 477 T198: a task the hand-in's message builds inside it (`Built here: T02`) is completed by it though its `Completes:` line names
// only T01; a task named by neither line (T03) is not.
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

// 477 T298: a task its message leaves open is completed once every rest it was filed as is closed at the tree's HEAD, and not
// while one is open there.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_task_left_open_to_closed_rests_alone_is_completed() {
    let (w, _origin) = world("direct-completed-rests");
    let tasks = "- [x] T01 done\n- [ ] T08 open\n- [x] T09 withdrawn\n";
    l7r_gate_core::ci::fixtures::put(&w.root, "specs/77-x/tasks.md", tasks);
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
