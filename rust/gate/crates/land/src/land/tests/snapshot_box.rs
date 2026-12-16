// A TASK'S BOX READ FROM THE BATCH'S SNAPSHOT (477 T187; the round arbiter's ruling ask:r376-t24-unrevertable): a lane batch's
// task whose box the landing tree's tasks.md lacks, but the snapshot its `batch` line names holds open, lands, its first-pass checks
// read against the snapshot's line. WHY: lane-325 (2026-12-08) refused 484 T24 "no open task T24 in tasks.md", its box open in
// the snapshot cfb9230686, on develop and on staging but not on origin/main, where T24 was filed after; 4 runs, 20.9 minutes,
// nothing landed. Since 486 T07 a landing ticks nothing and a lane batch asks no tick check at all.

use super::*;

// The task the snapshot files and the landing tree lacks.
const FILED: &str = "- [ ] T7 seven\n";

// A commit off the clone's HEAD whose tasks.md also holds `line`, the branch left where it stood: its sha.
fn snapshot(fx: &Fx, line: &str) -> String {
    git(&fx.root, &["checkout", "-q", "-b", "snap"]);
    put(&fx.root, "specs/449-x/tasks.md", &format!("{TASKS}{line}"));
    git(&fx.root, &["commit", "-qam", "filed on staging"]);
    let sha = git(&fx.root, &["rev-parse", "HEAD"]);
    git(&fx.root, &["checkout", "-q", "main"]);
    sha
}

// The lane's `batch` line of batch `449-1` (its `snapshot` where one is given), and the landing run under it.
fn under_batch(fx: &mut Fx, snapshot: Option<&str>) {
    let mut line =
        serde_json::json!({"event": "batch", "batch": "449-1", "mode": "snapshot", "changes": []});
    if let Some(s) = snapshot {
        line["snapshot"] = s.into();
    }
    put(&fx.root, ".git/l7r-lane/lane.jsonl", &format!("{line}\n"));
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
}

// T7 filed in the snapshot alone is landed beside T1, neither ticked (486 T07: a landing ticks nothing) - the first pass refused it
// before 477 T187. RED FIRST (486 T07): the snapshot's owed-tick note is gone, and the batch says each box left open once.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_task_whose_box_the_snapshot_alone_holds_lands_unticked() {
    let mut fx = fx("land-snapshot-box");
    let snap = snapshot(&fx, FILED);
    under_batch(&mut fx, Some(&snap));
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    let (out, _) = fx.said();
    assert!(!out.contains("snapshot"), "{out}");
    has(
        &out,
        "land: T1, T7 not ticked - a landing ticks nothing (486 T07, plan D3)",
    );
    assert!(
        out.ends_with("land: T1 T7 landed, nothing ticked\n"),
        "{out}"
    );
    assert!(!fx.subjects().contains("ticked (make land)"));
    // T2 still open: no feature report is owed, though two tasks land against two open boxes
    let subjects = fx.subjects();
    assert!(!subjects.contains("its feature report"), "{subjects}");
    let open = std::fs::read_to_string(fx.root.join("specs/449-x/tasks.md")).unwrap();
    assert!(!open.contains("T7"), "{open}");
}

// RED FIRST (486 T07): a lane batch asks no tick check, so a task no box holds - no `snapshot` on the batch line, or a snapshot that
// never filed it - lands unticked (the old first pass refused `no open task T7`); a hand landing still asks it and is refused. One
// the snapshot holds ticked (its promotion's tick) is dropped from the landing's tasks (477 T480).
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_asks_no_tick_check_and_a_hand_landing_still_does() {
    let landed = |tag: &str, line: Option<&str>, batch: bool, named: bool| {
        let mut fx = fx(tag);
        let snap = line.map(|l| snapshot(&fx, l));
        if batch {
            under_batch(&mut fx, snap.as_deref().filter(|_| named));
        }
        let rc = fx
            .land
            .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
        (rc, fx.said().1)
    };
    let (rc, err) = landed("land-snapshot-box-unnamed", Some(FILED), true, false);
    assert_eq!(rc, Ok(0), "{err}");
    let (rc, err) = landed(
        "land-snapshot-box-unfiled",
        Some("- [ ] T8 eight\n"),
        true,
        true,
    );
    assert_eq!(rc, Ok(0), "{err}");
    let (rc, err) = landed("land-snapshot-box-no-batch", Some(FILED), false, true);
    assert_eq!(rc, Ok(2));
    has(&err, "T7: no open task T7 in tasks.md");
    // 477 T480: a box the snapshot holds ticked was ticked at its promotion - dropped from the tick, never refused, T1 landing
    let mut fx = fx("land-snapshot-box-ticked");
    let snap = snapshot(&fx, "- [x] T7 seven\n");
    under_batch(&mut fx, Some(&snap));
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    has(
        &fx.said().0,
        "land: T7 is already ticked - dropped from this landing's tick",
    );
}

// RED FIRST (477 T192, the tier review's f393 on lane-328): a task let through on the snapshot's box still answers the first pass's
// checks, read against the snapshot's tasks.md - here 451 T294's, for a file its snapshot line names that the candidate lacks. The
// old `continue` skipped them all, and T7 landed without the file.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_snapshot_task_naming_a_file_the_candidate_lacks_is_refused() {
    let mut fx = fx("land-snapshot-box-named");
    let snap = snapshot(
        &fx,
        "- [ ] T7 seven\n\n## Occasions\n\n- none: T7 - `rust/gate/seven.rs`\n",
    );
    under_batch(&mut fx, Some(&snap));
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
    assert_eq!(rc, Ok(2), "{:?}", fx.said());
    has(&fx.said().1, "T7: its Occasions line or plan section names `rust/gate/seven.rs` that the landing tree's HEAD does not hold");
}

// RED FIRST (486 T07): a lane batch asks no tick refusal of a task let through on the snapshot's box - here a research box left
// unticked, which 477 T200 refused (exit 2): the tick is its hand-in's, which asked it, so the landing lands it.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_snapshot_task_with_a_research_box_unticked_lands() {
    let mut fx = fx("land-snapshot-box-refusal");
    let snap = snapshot(
        &fx,
        "- [ ] T7 seven\n      research: physical\n      - [ ] research pass\n",
    );
    under_batch(&mut fx, Some(&snap));
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    assert!(!fx.said().1.contains("research box unticked"));
}
