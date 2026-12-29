// A landing of two features, one hand-in naming an open task beside two its feature already ticked: the ticked ones are dropped,
// and the hand-in's change lands rather than being ejected whole.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::{groups, ticked::drop_ticked, Group};
use super::{fx, has, tasks, Fx, NOTE, PLAN, PLAN_SHA};

// 450-y beside the fixture's 449-x, its T1 open and its T3 and T4 ticked already, on origin/main.
fn lane_43(tag: &str) -> Fx {
    let fx = fx(tag);
    put(&fx.root, "specs/open/features/450-y/plan.md", PLAN);
    let review =
        format!("{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n");
    karo_records::features::testkit::review(&fx.root.join("specs/open/features/450-y"), &review);
    karo_gate_core::ci::fixtures::tasks(
        &fx.root,
        "specs/open/features/450-y",
        &["T1 one", "T2 two"],
    );
    karo_gate_core::ci::fixtures::tasks_done(&fx.root, "specs/open/features/450-y", &["T3 three"]);
    put(
        &fx.root,
        "specs/open/features/450-y/tasks-done.md",
        "- [x] T4 four\n      verify: DONE. the auto-tick\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "450 beside"]);
    git(&fx.root, &["push", "-q", "origin", "main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    fx
}

fn of(fx: &Fx, pairs: &[(&str, &[&str])]) -> Vec<Group> {
    let found = pairs
        .iter()
        .map(|(f, t)| {
            (
                (*f).to_owned(),
                tasks(t),
                karo_gate_task_base::place::spec_dir(&fx.root, f).unwrap(),
            )
        })
        .collect();
    groups::of(found)
}

// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn an_already_ticked_task_is_dropped_from_the_tick_with_a_note_and_the_change_lands() {
    let fx = lane_43("ticked-dropped");
    let both = of(&fx, &[("449", &["T1"]), ("450", &["T1", "T3", "T4"])]);
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("already ticked"), "{err}");
    has(&out, "land: 450:T3 is already ticked - dropped from this landing's tick, its change landed with the rest (461 T254)\n");
    has(&out, "land: 450:T4 is already ticked - dropped");
    has(&out, "land: 449:T1 450:T1 landed, nothing ticked\n");
    let done =
        std::fs::read_to_string(fx.root.join("specs/open/features/450-y/tasks-done.md")).unwrap();
    // T1 not ticked by this landing, T4's earlier tick left as it was and not ticked again
    assert!(!done.contains("T1 one"), "{done}");
    assert_eq!(done.matches("T4 four").count(), 1, "{done}");
    assert_eq!(*fx.land.landing_tasks.borrow(), tasks(&["T1", "450:T1"]));
}

// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_feature_whose_every_task_is_ticked_leaves_the_landing_and_the_rest_lands() {
    let fx = lane_43("ticked-group");
    let both = of(&fx, &[("449", &["T1"]), ("450", &["T3"])]);
    let (kept, notes) = drop_ticked(&both, None);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].tasks, tasks(&["T1"]));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(fx.land.land_groups(&both, NOTE), Ok(0), "{:?}", fx.said());
}

// A hand landing whose every task is ticked lands tickless as a lane batch does: a hand-in ticks its own box, so every landing of
// handed-in work finds its boxes ticked.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_hand_landing_whose_every_task_is_ticked_lands_tickless() {
    let fx = lane_43("ticked-all");
    let one = of(&fx, &[("450", &["T3", "T4"])]);
    let (kept, notes) = drop_ticked(&one, None);
    assert!(kept[0].tasks.is_empty(), "{kept:?}");
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert_eq!(fx.land.land_groups(&one, NOTE), Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("already ticked"), "{err}");
    assert!(
        out.ends_with("land: the work landed - no task ticked\n"),
        "{out}"
    );
}

// A lane batch whose every task was ticked on `develop`, the candidate carrying those tick commits, drops them all and lands
// tickless, none of them said to be owed a tick.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_whose_every_task_was_ticked_at_its_promotion_lands_tickless() {
    let mut fx = lane_43("ticked-all-lane");
    fx.land.root = karo_text::env::Rooted::with(fx.root.clone(), &[("KARO_LANE_BATCH", "450-1")]);
    let one = of(&fx, &[("450", &["T3", "T4"])]);
    let (kept, notes) = drop_ticked(&one, None);
    assert_eq!(kept.len(), 1);
    assert!(kept[0].tasks.is_empty(), "{kept:?}");
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert_eq!(fx.land.land_groups(&one, NOTE), Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("already ticked"), "{err}");
    has(
        &out,
        "T3 is already ticked - dropped from this landing's tick",
    );
    has(&out, "T4 is already ticked - dropped");
    assert!(fx.land.landing_tasks.borrow().is_empty());
    assert!(!fx.subjects().contains("ticked (make land)"));
}

// A lane batch whose boxes stand ticked only in an archive part (`archive/tasks-done/<n>.md`, no root tasks-done.md): the tick's
// reader sees them, so `drop_ticked` must too, or the landing would say each is owed its tick; dropped, the batch lands tickless.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_whose_boxes_are_ticked_in_an_archive_part_lands_tickless() {
    let mut fx = fx("ticked-archive-part");
    put(&fx.root, "specs/open/features/450-y/plan.md", PLAN);
    let review =
        format!("{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n");
    karo_records::features::testkit::review(&fx.root.join("specs/open/features/450-y"), &review);
    karo_gate_core::ci::fixtures::tasks(&fx.root, "specs/open/features/450-y", &["T1 one"]);
    put(
        &fx.root,
        "specs/open/features/450-y/archive/index.json",
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T3-T4.md\"]}}\n",
    );
    put(
        &fx.root,
        "specs/open/features/450-y/archive/tasks-done/001-T3-T4.md",
        "- [x] T3 three\n      verify: DONE. at its promotion\n- [x] T4 four\n      verify: DONE. at its promotion\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "450 archived"]);
    git(&fx.root, &["push", "-q", "origin", "main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    assert!(!fx
        .root
        .join("specs/open/features/450-y/tasks-done.md")
        .exists());
    fx.land.root = karo_text::env::Rooted::with(fx.root.clone(), &[("KARO_LANE_BATCH", "450-1")]);
    let one = of(&fx, &[("450", &["T3", "T4"])]);
    let (kept, notes) = drop_ticked(&one, None);
    assert!(kept[0].tasks.is_empty(), "{kept:?}");
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert_eq!(fx.land.land_groups(&one, NOTE), Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("already ticked"), "{err}");
    has(
        &out,
        "T3 is already ticked - dropped from this landing's tick",
    );
    assert!(!fx.subjects().contains("ticked (make land)"));
}

// A landing writes no feature report: the hand-in whose tick closes the feature writes it into its commit
// (`rust/gate/crates/land_hand_in/src/hand_in/own_tick.rs`). A hand landing of the last open boxes with none is refused by its
// first pass's closing check, naming the command, nothing written or committed.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_landing_of_the_last_boxes_writes_no_feature_report() {
    let fx = fx("land-closing-report");
    let d = fx.root.join("specs/open/features/449-x");
    assert_eq!(fx.land.land(&d, &tasks(&["T1", "T2"]), NOTE), Ok(2));
    let (out, err) = fx.said();
    assert!(
        err.contains("449-x has no report.md - `make feature-report F=449 WRITE=1` writes it"),
        "{err}"
    );
    assert!(!out.contains("feature report written"), "{out}");
    assert!(!d.join("report.md").exists());
    assert!(!fx.subjects().contains("its feature report"));
}

// A task ticked and folded into an archive part (`archive/tasks-done/*.md`, the feature with no flat tasks-done.md) is ticked as
// the lane's hold reads it, so it is dropped from the tick as a flat one is.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_task_ticked_only_in_an_archive_part_is_dropped_from_the_tick() {
    let fx = lane_43("ticked-archived");
    std::fs::remove_file(fx.root.join("specs/open/features/450-y/tasks-done.md")).unwrap();
    put(
        &fx.root,
        "specs/open/features/450-y/archive/index.json",
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T4-T4.md\"]}}\n",
    );
    put(
        &fx.root,
        "specs/open/features/450-y/archive/tasks-done/001-T4-T4.md",
        "# 450-y tasks-done.md, part 1\n\n- [x] T4 four\n      verify: DONE. the auto-tick\n",
    );
    let both = of(&fx, &[("449", &["T1"]), ("450", &["T1", "T4"])]);
    let (kept, notes) = drop_ticked(&both, None);
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert_eq!(kept[1].tasks, tasks(&["T1"]));
    assert_eq!(notes.len(), 1, "{notes:?}");
    has(&notes[0], "450:T4 is already ticked - dropped");
}

// A lane batch's candidate rebuilt on its fix-up ref, whose base is not the batch's snapshot, holds a task's box open beside its
// unfilled plan stub; the snapshot (develop's) holds it ticked, its box archived. Read from the candidate alone, the task would
// count as open and be said to be owed its tick; the snapshot's tick drops it.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_task_ticked_at_its_promotion_in_the_snapshot_alone_is_dropped() {
    let mut fx = super::fx("ticked-at-promotion");
    // the snapshot: T1's box archived ticked, as develop holds it
    git(&fx.root, &["checkout", "-q", "-b", "snap"]);
    git(
        &fx.root,
        &[
            "rm",
            "-q",
            &karo_gate_core::ci::fixtures::task_file("specs/open/features/449-x", "T1"),
        ],
    );
    put(
        &fx.root,
        "specs/open/features/449-x/archive/index.json",
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T1-T1.md\"]}}\n",
    );
    put(
        &fx.root,
        "specs/open/features/449-x/archive/tasks-done/001-T1-T1.md",
        "- [x] T1 one\n      verify: DONE. at its promotion\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(
        &fx.root,
        &["commit", "-qm", "449 T1 ticked (promoted onto develop)"],
    );
    let snap = git(&fx.root, &["rev-parse", "HEAD"]);
    git(&fx.root, &["checkout", "-q", "main"]);
    // the candidate: T1 open, its section the unfilled stub, so the plan's review is no longer current
    put(
        &fx.root,
        "specs/open/features/449-x/plan.md",
        &format!("{PLAN}\n### T1 (<why: the finding or measurement that files it>)\n"),
    );
    git(&fx.root, &["commit", "-qam", "449 T1's stub"]);
    let line = serde_json::json!({"event": "batch", "batch": "449-1", "mode": "snapshot", "changes": [], "snapshot": snap});
    put(&fx.root, ".git/karo-lane/lane.jsonl", &format!("{line}\n"));
    fx.land.root = karo_text::env::Rooted::with(fx.root.clone(), &[("KARO_LANE_BATCH", "449-1")]);
    let rc = fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &tasks(&["T1"]),
        NOTE,
    );
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("refused"), "{err}");
    has(
        &out,
        "land: T1 is already ticked - dropped from this landing's tick",
    );
    assert!(!fx.subjects().contains("ticked (make land)"));
}
