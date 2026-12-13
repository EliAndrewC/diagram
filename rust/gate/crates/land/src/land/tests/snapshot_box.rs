//! A TASK'S BOX READ FROM THE BATCH'S SNAPSHOT (477 T187; the round arbiter's ruling ask:r376-t24-unrevertable): a lane batch's
//! task whose box the landing tree's tasks.md lacks, but the snapshot its `batch` line names holds open, is no first-pass refusal -
//! it lands unticked, its tick its promotion's onto develop (477 T198) and owed to the session. WHY: lane-325 (2026-12-08) refused
//! 484 T24 "no open task T24 in tasks.md", its box open in the snapshot cfb9230686, on develop and on staging but not on
//! origin/main, where T24 was filed after; 4 runs, 20.9 minutes, nothing landed.

use super::*;

/// The task the snapshot files and the landing tree lacks.
const FILED: &str = "- [ ] T7 seven\n";

/// A commit off the clone's HEAD whose tasks.md also holds `line`, the branch left where it stood: its sha.
fn snapshot(fx: &Fx, line: &str) -> String {
    git(&fx.root, &["checkout", "-q", "-b", "snap"]);
    put(&fx.root, "specs/449-x/tasks.md", &format!("{TASKS}{line}"));
    git(&fx.root, &["commit", "-qam", "filed on staging"]);
    let sha = git(&fx.root, &["rev-parse", "HEAD"]);
    git(&fx.root, &["checkout", "-q", "main"]);
    sha
}

/// The lane's `batch` line of batch `449-1` (its `snapshot` where one is given), and the landing run under it.
fn under_batch(fx: &mut Fx, snapshot: Option<&str>) {
    let mut line =
        serde_json::json!({"event": "batch", "batch": "449-1", "mode": "snapshot", "changes": []});
    if let Some(s) = snapshot {
        line["snapshot"] = s.into();
    }
    put(&fx.root, ".git/l7r-lane/lane.jsonl", &format!("{line}\n"));
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
}

/// RED FIRST: T7 filed in the snapshot alone is landed, T1 beside it ticked and T7 not - the first pass refused it before.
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
    has(&out, &format!("land: T7's box is open in lane batch 449-1's snapshot {}, not in this tree's specs/449-x/tasks.md (filed after main) - landed unticked: a box ticks when it reaches develop (477 T198), so its promotion's tick is owed to the session (make tick F= T= NOTE=) (477 T187)\n", &snap[..10]));
    // 477 T198: a lane batch ticks nothing - T1's box ticks at its promotion onto develop, and one left open is said
    has(&out, "land: lane batch 449-1 ticks nothing - a box ticks when it reaches develop (477 T198); T1 still open there, its promotion's tick owed to the session (make tick F= T= NOTE=)\n");
    assert!(
        out.ends_with("land: the work landed - no task ticked\n"),
        "{out}"
    );
    assert!(!fx.subjects().contains("ticked (make land)"));
    // T2 still open: no feature report is owed, though two tasks land against two open boxes
    let subjects = fx.subjects();
    assert!(!subjects.contains("its feature report"), "{subjects}");
    let open = std::fs::read_to_string(fx.root.join("specs/449-x/tasks.md")).unwrap();
    assert!(!open.contains("T7"), "{open}");
    // T7 alone: the work lands, no tick commit is made
    let mut alone = super::fx("land-snapshot-box-alone");
    let snap = snapshot(&alone, FILED);
    under_batch(&mut alone, Some(&snap));
    let rc = alone
        .land
        .land(&alone.root.join("specs/449-x"), &tasks(&["T7"]), NOTE);
    assert_eq!(rc, Ok(0), "{:?}", alone.said());
    let (out, _) = alone.said();
    let tail = "land: the work landed - no task ticked\n";
    assert!(out.ends_with(tail), "{out}");
    assert!(!alone.subjects().contains("ticked (make land)"));
}

/// The refusal stands where the snapshot does not hold the box open: no `snapshot` on the batch line, no lane batch,
/// or a snapshot that never filed it. One that holds it ticked (its promotion's tick) drops it from the tick instead (477 T480).
#[test]
fn the_refusal_stands_where_the_snapshot_holds_no_open_box() {
    let refused = |tag: &str, line: Option<&str>, batch: bool, named: bool| {
        let mut fx = fx(tag);
        let snap = line.map(|l| snapshot(&fx, l));
        if batch {
            under_batch(&mut fx, snap.as_deref().filter(|_| named));
        }
        let rc = fx
            .land
            .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
        assert_eq!(rc, Ok(2), "{tag}");
        has(&fx.said().1, "T7: no open task T7 in tasks.md");
    };
    refused("land-snapshot-box-unnamed", Some(FILED), true, false);
    refused("land-snapshot-box-no-batch", Some(FILED), false, true);
    refused(
        "land-snapshot-box-unfiled",
        Some("- [ ] T8 eight\n"),
        true,
        true,
    );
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

/// RED FIRST (477 T192, the tier review's f393 on lane-328): a task let through on the snapshot's box still answers the first pass's
/// checks, read against the snapshot's tasks.md - here 451 T294's, for a file its snapshot line names that the candidate lacks. The
/// old `continue` skipped them all, and T7 landed without the file.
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

/// RED FIRST (477 T200, the tier review's f395 on lane-330): a task let through on the snapshot's box still answers the tick's own
/// refusal, asked of the snapshot's tasks.md, where its line is - here a research box left unticked. `checks_of` asked it only of a
/// task whose tick passed in the tree, so T7 landed with the box open.
#[test]
fn a_snapshot_task_with_a_research_box_unticked_is_refused() {
    let mut fx = fx("land-snapshot-box-refusal");
    let snap = snapshot(
        &fx,
        "- [ ] T7 seven\n      research: physical\n      - [ ] research pass\n",
    );
    under_batch(&mut fx, Some(&snap));
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
    assert_eq!(rc, Ok(2), "{:?}", fx.said());
    has(
        &fx.said().1,
        "T7: tick: refused - T7 is a `research: physical` task with a research box unticked",
    );
}

/// RED FIRST (the tier review's f395 on lane-330): a task let through on the snapshot's box still answers its tick refusal, read
/// against the snapshot's line - here an unticked research box under a `research: physical` line. Its tick here failed "no open
/// task", so `tick::checks_of` left its refusal empty, and T7 landed past the box.
#[test]
fn a_snapshot_task_with_its_research_box_unticked_is_refused() {
    let mut fx = fx("land-snapshot-box-boxes");
    let snap = snapshot(
        &fx,
        "- [ ] T7 seven\n  research: physical\n  - [ ] the drawn width checked\n",
    );
    under_batch(&mut fx, Some(&snap));
    let rc = fx
        .land
        .land(&fx.root.join("specs/449-x"), &tasks(&["T1", "T7"]), NOTE);
    assert_eq!(rc, Ok(2), "{:?}", fx.said());
    has(
        &fx.said().1,
        "T7: tick: refused - T7 is a `research: physical` task with a research box unticked",
    );
}
