// 461 T254, red first on lane-43's case (`l7r-lane/attempts/lane-43-1.log`): a landing of two features, one hand-in naming an open
// task (T243) beside two its feature already ticked (T198, T202) - refused `T198 is already ticked` and ejected whole before the fix.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::{groups, ticked::drop_ticked, Group};
use super::{fx, has, tasks, Fx, NOTE, PLAN, PLAN_SHA};

// 450-y beside the fixture's 449-x, its T1 open and its T3 and T4 ticked by an earlier (wrong) auto-tick, on origin/main.
fn lane_43(tag: &str) -> Fx {
    let fx = fx(tag);
    put(&fx.root, "specs/450-y/plan.md", PLAN);
    let review =
        format!("{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n");
    put(&fx.root, "specs/450-y/plan-review.json", &review);
    put(
        &fx.root,
        "specs/450-y/tasks.md",
        "# Tasks\n\n- [ ] T1 one\n      verify: \n- [ ] T2 two\n- [x] T3 three\n",
    );
    put(
        &fx.root,
        "specs/450-y/tasks-done.md",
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
                l7r_gate_task::tick::spec_dir(&fx.root, f).unwrap(),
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
    let done = std::fs::read_to_string(fx.root.join("specs/450-y/tasks-done.md")).unwrap();
    // T1 not ticked by this landing (486 T07), T4's earlier tick left as it was and not ticked again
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

// RED FIRST (486 T07): a hand landing whose every task is ticked lands tickless as a lane batch does - since 486 T05 a hand-in ticks
// its own box, so every landing of handed-in work finds its boxes ticked; the old landing refused `T3 is already ticked` (exit 2).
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

// 477 f398: a lane batch whose every task its promotion onto `develop` ticked (477 T198) - the normal case since, the candidate
// carrying those tick commits - drops them all and lands tickless (461 T262), never refused `already ticked` (lane-42/43's ejection).
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_whose_every_task_was_ticked_at_its_promotion_lands_tickless() {
    let mut fx = lane_43("ticked-all-lane");
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "450-1")]);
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

// 477 T229 (ask:lane-ejects-develop-ticks): a lane batch whose boxes stand ticked only in an archive part
// (`archive/tasks-done/<n>.md`, no root tasks-done.md) - the tick's reader sees them, so before the fix `drop_ticked`, reading the
// root files alone, kept them and the first pass refused `T3 is already ticked`; now dropped, the batch lands tickless.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_whose_boxes_are_ticked_in_an_archive_part_lands_tickless() {
    let mut fx = fx("ticked-archive-part");
    put(&fx.root, "specs/450-y/plan.md", PLAN);
    let review =
        format!("{{\"plan_sha256\": \"{PLAN_SHA}\", \"verdict\": \"CLEAR\", \"decisions\": []}}\n");
    put(&fx.root, "specs/450-y/plan-review.json", &review);
    put(
        &fx.root,
        "specs/450-y/tasks.md",
        "# Tasks\n\n- [ ] T1 one\n      verify: \n",
    );
    put(
        &fx.root,
        "specs/450-y/archive/index.json",
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T3-T4.md\"]}}\n",
    );
    put(
        &fx.root,
        "specs/450-y/archive/tasks-done/001-T3-T4.md",
        "- [x] T3 three\n      verify: DONE. at its promotion\n- [x] T4 four\n      verify: DONE. at its promotion\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "450 archived"]);
    git(&fx.root, &["push", "-q", "origin", "main"]);
    git(&fx.root, &["fetch", "-q", "origin"]);
    assert!(!fx.root.join("specs/450-y/tasks-done.md").exists());
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "450-1")]);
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

// 486 T15 (plan D2): a landing writes no feature report - the hand-in whose tick closes the feature writes it into its commit
// (`hand_in/own_tick.rs`); a hand landing of the last open boxes with none is refused by its first pass's closing check, naming
// the command, as before 468 T148, nothing written or committed.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_landing_of_the_last_boxes_writes_no_feature_report() {
    let fx = fx("land-closing-report");
    let d = fx.root.join("specs/449-x");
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

// 477 T227 (the tier review of lane-332's f405): a task ticked and folded into an archive part (`archive/tasks-done/*.md`, the
// feature with no flat tasks-done.md) is ticked as the lane's hold reads it, so it is dropped from the tick as a flat one is.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_task_ticked_only_in_an_archive_part_is_dropped_from_the_tick() {
    let fx = lane_43("ticked-archived");
    std::fs::remove_file(fx.root.join("specs/450-y/tasks-done.md")).unwrap();
    put(
        &fx.root,
        "specs/450-y/archive/index.json",
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T4-T4.md\"]}}\n",
    );
    put(
        &fx.root,
        "specs/450-y/archive/tasks-done/001-T4-T4.md",
        "# 450-y tasks-done.md, part 1\n\n- [x] T4 four\n      verify: DONE. the auto-tick\n",
    );
    let both = of(&fx, &[("449", &["T1"]), ("450", &["T1", "T4"])]);
    let (kept, notes) = drop_ticked(&both, None);
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert_eq!(kept[1].tasks, tasks(&["T1"]));
    assert_eq!(notes.len(), 1, "{notes:?}");
    has(&notes[0], "450:T4 is already ticked - dropped");
}

// RED FIRST (477 T480, lane-446's third attempt, 2026-12-13): a lane batch's candidate rebuilt on its fix-up ref, whose base is not
// the batch's snapshot, holds 485 T17's box open beside its unfilled plan stub; the snapshot (develop's) holds it ticked at its
// promotion, its box archived. Before the fix the tick read the candidate's tasks alone, asked T17 its tick and refused it (`no current
// CLEAR review`, the section the stub), and the lane ejected work the correctness tier had passed. Now the snapshot's tick drops it.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_task_ticked_at_its_promotion_in_the_snapshot_alone_is_dropped() {
    let mut fx = super::fx("ticked-at-promotion");
    // the snapshot: T1's box archived ticked, as a promotion onto develop leaves it
    git(&fx.root, &["checkout", "-q", "-b", "snap"]);
    put(
        &fx.root,
        "specs/449-x/tasks.md",
        "# Tasks\n\n- [ ] T2 two\n",
    );
    put(
        &fx.root,
        "specs/449-x/archive/index.json",
        "{\"parts\": {\"tasks-done.md\": [\"tasks-done/001-T1-T1.md\"]}}\n",
    );
    put(
        &fx.root,
        "specs/449-x/archive/tasks-done/001-T1-T1.md",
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
        "specs/449-x/plan.md",
        &format!("{PLAN}\n### T1 (<why: the finding or measurement that files it>)\n"),
    );
    git(&fx.root, &["commit", "-qam", "449 T1's stub"]);
    let line = serde_json::json!({"event": "batch", "batch": "449-1", "mode": "snapshot", "changes": [], "snapshot": snap});
    put(&fx.root, ".git/l7r-lane/lane.jsonl", &format!("{line}\n"));
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1"]), NOTE);
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("refused"), "{err}");
    has(
        &out,
        "land: T1 is already ticked - dropped from this landing's tick",
    );
    assert!(!fx.subjects().contains("ticked (make land)"));
}
