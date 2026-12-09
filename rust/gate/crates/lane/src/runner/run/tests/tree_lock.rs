//! THE LANE'S TREE HAS ONE LOCK (461 T113): a holder of the lane's tree's lock (once `land-alone.sh`'s too, retired by 461 T30) puts
//! the batch step off - no `batch` line, the tree not brought - until it lets go; a batch holds the lock while it carries and gates, naming itself; and a
//! resume waits for the lock before it brings the tree.

use super::*;
use crate::tree_lock;

/// The lane's tree's HEAD.
fn tree_head(w: &World) -> String {
    git(&w.land(), &["rev-parse", "HEAD"])
}

#[test]
fn a_hand_landing_holding_the_tree_puts_the_batch_step_off_until_it_lets_go() {
    let w = world("lane-lock-step");
    w.hand_in("461", "T01", "a.txt", "a\n");
    // the tree moved by the hand landing: a step that brought it would put it back at origin/main
    let land = w.land();
    put(&land, "hand.txt", "the hand landing's\n");
    git(&land, &["add", "-A"]);
    git(&land, &["commit", "-qm", "the hand landing's commit"]);
    let moved = tree_head(&w);
    let held = tree_lock::take(&w.common, "a hand landing of 462 T563 (pid 1)")
        .unwrap()
        .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    // 461 T116: the wait said once on the lane's log, naming the holder - not once a poll
    assert_eq!(step(&l), Ok(false));
    // ... and its `declines` line, a hand-in waiting (477 T314)
    assert_eq!(w.events(), ["tree-held", "declines"]);
    assert_eq!(w.lane()[0]["holder"], "a hand landing of 462 T563 (pid 1)");
    assert_eq!(
        w.lane()[1]["why"],
        "the lane's tree is held by a hand landing of 462 T563 (pid 1) (461 T116)"
    );
    assert_eq!(tree_head(&w), moved);
    // ... and by make lane, while it holds
    assert!(tree_lock::status_line(&w.common).contains(
        "the lane's tree is held by a hand landing of 462 T563 (pid 1) - the runner forms no batch until it lets go"
    ));
    assert_eq!(
        tree_lock::holder(&w.common),
        "a hand landing of 462 T563 (pid 1)"
    );
    drop(held);
    assert_eq!(tree_lock::status_line(&w.common), "");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.origin_holds("a.txt"), "a");
    // a second holding after the batch is said again
    let again = tree_lock::take(&w.common, "a hand landing of 462 T563 (pid 1)")
        .unwrap()
        .unwrap();
    assert_eq!(step(&l), Ok(false));
    let held: Vec<String> = w
        .events()
        .into_iter()
        .filter(|e| e == "tree-held")
        .collect();
    assert_eq!(held.len(), 2);
    drop(again);
}

/// make lane says nothing of the lock where the runner holds it for a batch: the open batch is its own line.
#[test]
fn make_lane_names_no_wait_where_the_runner_itself_holds_the_tree() {
    let w = world("lane-lock-own");
    let held = tree_lock::take(&w.common, "the lane's batch lane-1 (runner pid 1)")
        .unwrap()
        .unwrap();
    assert_eq!(
        tree_lock::status_line(&w.common),
        "lane: the lane's tree is held by the lane's batch lane-1 (runner pid 1)\n"
    );
    drop(held);
}

#[test]
fn a_batch_holds_the_tree_s_lock_while_it_lands_naming_itself_and_lets_it_go() {
    let w = world("lane-lock-held");
    w.hand_in("461", "T01", "a.txt", "a\n");
    std::fs::write(w.common.join("probe-lock"), "").unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let probed = std::fs::read_to_string(w.common.join("probed")).unwrap();
    let pid = std::process::id();
    assert_eq!(
        probed,
        format!("held\nthe lane's batch lane-1 (runner pid {pid})\n")
    );
    // let go after the batch: a hand landing takes it at once
    assert!(tree_lock::take(&w.common, "after").unwrap().is_some());
}

#[test]
fn a_resume_waits_for_a_hand_landing_before_it_brings_the_tree() {
    let w = world("lane-lock-resume");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [one]}),
    )
    .unwrap();
    let b = open(&w);
    let held = tree_lock::take(&w.common, "a hand landing of 462 T563 (pid 1)")
        .unwrap()
        .unwrap();
    let common = w.common.clone();
    let resumed = std::thread::spawn(move || {
        let l = Lane {
            common: &common,
            now: &now,
            env: &no_env,
            moved: super::unmoved(),
        };
        resume(&l, &b, &b.changes)
    });
    std::thread::sleep(std::time::Duration::from_millis(400));
    assert!(!resumed.is_finished());
    assert_eq!(w.events(), ["batch"]);
    drop(held);
    assert_eq!(resumed.join().unwrap(), Ok(()));
    assert_eq!(w.origin_holds("a.txt"), "a");
}

#[test]
fn a_lock_that_cannot_be_opened_stops_the_step_and_the_resume_naming_it() {
    let w = world("lane-lock-error");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    std::fs::create_dir(tree_lock::path(&w.common)).unwrap();
    let said = step(&lane_of(&w)).unwrap_err();
    assert!(said.contains(tree_lock::LOCK), "{said}");
    log::append(
        &w.common,
        "t",
        "batch",
        &json!({"batch": "lane-1", "changes": [one]}),
    )
    .unwrap();
    let b = open(&w);
    let said = resume(&lane_of(&w), &b, &b.changes).unwrap_err();
    assert!(said.contains(tree_lock::LOCK), "{said}");
}
