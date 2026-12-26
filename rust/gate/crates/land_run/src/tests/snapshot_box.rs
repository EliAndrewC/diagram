// A task's box read from the batch's snapshot: a lane batch's task whose file the landing tree lacks, but the snapshot
// its `batch` line names holds open, lands, its first-pass checks read against the snapshot's line. Such a task was filed on
// `staging` after main, and the candidate is built on `origin/main`.

use super::*;

// The task the snapshot files and the landing tree lacks.
const FILED: &str = "T7 seven";

const HOME: &str = "specs/open/features/449-x";

// A commit off the clone's HEAD whose feature holds the task `line` too, finished where `done`, the branch left where it stood: its sha.
fn snapshot_of(fx: &Fx, line: &str, done: bool, text: &str) -> String {
    git(&fx.root, &["checkout", "-q", "-b", "snap"]);
    l7r_gate_core::ci::fixtures::tasks(&fx.root, HOME, &[line]);
    let (id, _) = line.split_once(' ').unwrap();
    if !text.is_empty() {
        l7r_gate_core::ci::fixtures::task_text(&fx.root, HOME, id, text);
    }
    if done {
        l7r_gate_core::ci::fixtures::tick(&fx.root, HOME, &[id]);
    }
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "filed on staging"]);
    let sha = git(&fx.root, &["rev-parse", "HEAD"]);
    git(&fx.root, &["checkout", "-q", "main"]);
    sha
}

// [`snapshot_of`] a task open, its file holding nothing under its header.
fn snapshot(fx: &Fx, line: &str) -> String {
    snapshot_of(fx, line, false, "")
}

// The lane's `batch` line of batch `449-1` (its `snapshot` where one is given), and the landing run under it.
fn under_batch(fx: &mut Fx, snapshot: Option<&str>) {
    let mut line =
        serde_json::json!({"event": "batch", "batch": "449-1", "mode": "snapshot", "changes": []});
    if let Some(s) = snapshot {
        line["snapshot"] = s.into();
    }
    put(&fx.root, ".git/l7r-lane/lane.jsonl", &format!("{line}\n"));
    fx.land.root = l7r_text::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
}

// T7, filed in the snapshot alone, is landed beside T1, neither ticked, and the batch says each box left open once.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_task_whose_box_the_snapshot_alone_holds_lands_unticked() {
    let mut fx = fx("land-snapshot-box");
    let snap = snapshot(&fx, FILED);
    under_batch(&mut fx, Some(&snap));
    let rc = fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &tasks(&["T1", "T7"]),
        NOTE,
    );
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
    let open = listed(&fx.root, HOME);
    assert!(!open.contains("T7"), "{open}");
}

// A lane batch asks no tick check, so a task no box holds - no `snapshot` on the batch line, or a snapshot that never filed it -
// lands unticked; a hand landing still asks it and is refused. One the snapshot holds ticked is dropped from the landing's tasks.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_asks_no_tick_check_and_a_hand_landing_still_does() {
    let landed = |tag: &str, line: Option<&str>, batch: bool, named: bool| {
        let mut fx = fx(tag);
        let snap = line.map(|l| snapshot(&fx, l));
        if batch {
            under_batch(&mut fx, snap.as_deref().filter(|_| named));
        }
        let rc = fx.land.land(
            &fx.root.join("specs/open/features/449-x"),
            &tasks(&["T1", "T7"]),
            NOTE,
        );
        (rc, fx.said().1)
    };
    let (rc, err) = landed("land-snapshot-box-unnamed", Some(FILED), true, false);
    assert_eq!(rc, Ok(0), "{err}");
    let (rc, err) = landed("land-snapshot-box-unfiled", Some("T8 eight"), true, true);
    assert_eq!(rc, Ok(0), "{err}");
    let (rc, err) = landed("land-snapshot-box-no-batch", Some(FILED), false, true);
    assert_eq!(rc, Ok(2));
    has(&err, "T7: no open task T7 in tasks.md");
    // a box the snapshot holds ticked is dropped from the tick, never refused, T1 landing
    let mut fx = fx("land-snapshot-box-ticked");
    let snap = snapshot_of(&fx, FILED, true, "");
    under_batch(&mut fx, Some(&snap));
    let rc = fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &tasks(&["T1", "T7"]),
        NOTE,
    );
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    has(
        &fx.said().0,
        "land: T7 is already ticked - dropped from this landing's tick",
    );
}

// A task let through on the snapshot's box still answers the first pass's checks, read against the snapshot's own - here the
// one that asks for each file a task's Occasions line names: the snapshot's names a file the candidate lacks.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_snapshot_task_naming_a_file_the_candidate_lacks_is_refused() {
    let mut fx = fx("land-snapshot-box-named");
    git(&fx.root, &["checkout", "-q", "-b", "occasions"]);
    let list = "# Tasks\n\n## Occasions\n\n- none: T7 - `rust/gate/seven.rs`\n";
    put(&fx.root, &format!("{HOME}/tasks.md"), list);
    git(&fx.root, &["commit", "-qam", "its line"]);
    let snap = snapshot(&fx, FILED);
    under_batch(&mut fx, Some(&snap));
    let rc = fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &tasks(&["T1", "T7"]),
        NOTE,
    );
    assert_eq!(rc, Ok(2), "{:?}", fx.said());
    has(&fx.said().1, "T7: its Occasions line or plan section names `rust/gate/seven.rs` that the landing tree's HEAD does not hold");
}

// A lane batch asks no tick refusal of a task let through on the snapshot's box, here a research box left unticked: the tick is its
// hand-in's, which asked it, so the landing lands it.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_snapshot_task_with_a_research_box_unticked_lands() {
    let mut fx = fx("land-snapshot-box-refusal");
    let snap = snapshot_of(
        &fx,
        "T7 [research: physical] seven",
        false,
        "      - [ ] research pass\n",
    );
    under_batch(&mut fx, Some(&snap));
    let rc = fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &tasks(&["T1", "T7"]),
        NOTE,
    );
    assert_eq!(rc, Ok(0), "{:?}", fx.said());
    assert!(!fx.said().1.contains("research box unticked"));
}

// Catches a standalone task, whose home has no tasks.md, never found in the snapshot that filed it.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_standalone_task_s_box_is_found_in_the_snapshot() {
    let mut fx = fx("land-snapshot-box-standalone");
    let home = "specs/open/standalone-tasks";
    git(&fx.root, &["checkout", "-q", "-b", "snap"]);
    let file = "---\nid: S7\ntitle: seven\n---\n\nWhy.\n";
    put(&fx.root, &format!("{home}/S7.md"), file);
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "filed on staging"]);
    let snap = git(&fx.root, &["rev-parse", "HEAD"]);
    git(&fx.root, &["checkout", "-q", "main"]);
    under_batch(&mut fx, Some(&snap));
    let open = |task: &str| fx.land.snapshot_text(&fx.root.join(home), "", task);
    let text = open("S7").unwrap();
    assert!(text.contains("- [ ] S7 "), "{text}");
    assert_eq!(open("S8"), None);
}
