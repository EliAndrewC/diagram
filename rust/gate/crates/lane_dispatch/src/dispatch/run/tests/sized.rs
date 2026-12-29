// A listed task the ranking sets aside for its size is said once a list, waking no one, and the next task is the runner's pick. A
// designated one is said once a designation, and wakes the session.

use std::path::{Path, PathBuf};

use karo_lane::lane_wake::take_unread_split;
use karo_lane::tiers::{set, RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};

use super::super::sized::{said, SIZED};
use super::super::{handouts, pick};
use super::{designate, git, moves_named, repo, run_list, Stand, BY};

const NOW: &str = "2026-12-20T15:36:43Z";

// A clone whose feature 494 holds two tasks too large for a brief, T97 and T98, and T99.
fn world(tag: &str) -> (Stand, PathBuf) {
    let (t, common) = repo(tag);
    karo_gate_core::ci::fixtures::tasks(
        t.path(),
        "specs/open/features/494-x",
        &[
            "T97 [measure] which, what, how, whether, which, what, how, off the list",
            "T98 [measure] which, what, how, whether, which, what, how",
            "T99 the next",
        ],
    );
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "tasks"]);
    git(t.path(), &["branch", "-f", "staging"]);
    (t, common)
}

// The pool's one tree, held by the tasks `held` of 494, free where empty.
fn pool(t: &Stand, common: &Path, held: &str) {
    let tree = t.path().join("b1");
    std::fs::create_dir_all(&tree).unwrap();
    let b1 = Tree {
        tree,
        feature: if held.is_empty() { "" } else { "494" }.to_owned(),
        tasks: held.split_whitespace().map(str::to_owned).collect(),
        since: String::new(),
    };
    builder_pool::write(common, &[b1]).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.oversized_set_aside.
#[test]
fn a_listed_task_set_aside_for_its_size_is_said_once_a_list_and_the_next_picked() {
    let (t, common) = world("t17-sized");
    let pool = |held: &str| pool(&t, &common, held);
    // no run list: nothing to say
    pool("");
    assert!(said(&common, NOW, true).is_empty());
    run_list(&common, &["494 T98", "494 T99"], "u1");
    let next = "make builder-brief T=T99 F=494 KIND=fix".to_owned();
    let picked = pick(&common, &[], false);
    assert_eq!(picked, Some(("494 T99".to_owned(), next)));
    // every tree at work and nothing written by the sweep: not read
    pool("T50");
    assert!(said(&common, NOW, false).is_empty());
    // the sweep wrote a line
    let made = said(&common, NOW, true);
    assert_eq!(made.len(), 2, "{made:?}");
    let told = take_unread_split(&common);
    assert_eq!(told.len(), 1);
    assert!(told[0].1, "{told:?}");
    assert!(told[0].0.contains("the run list's 494 T98 is passed over, the next tasks briefed - make builder-brief refuses its size (MEASURES=7: a measurement brief measures at most 6 things): split it; its brief: make builder-brief T=T98 F=494 KIND=measurement MEASURES=7"), "{told:?}");
    assert!(said(&common, NOW, true).is_empty());
    // a list set since says it too, a free tree enough
    run_list(&common, &["494 T98", "494 T99"], "u2");
    pool("");
    assert_eq!(said(&common, NOW, false).len(), 2);
    assert_eq!(moves_named(&common, SIZED).len(), 2);
    // the runner's sweep says it, at the knob, once
    run_list(&common, &["494 T98", "494 T99"], "u3");
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    for _ in 0..2 {
        let _ = handouts(&common, &|_| None, NOW);
        assert_eq!(moves_named(&common, SIZED).len(), 3);
    }
}

// Would catch: a designated task set aside for its size with nobody told or woken, one outside the designation said, or one said again
// at each sweep or never again under the next designation.
// Asserts POOL_TREES_KEPT_BUSY.oversized_set_aside.
#[test]
fn a_designated_task_set_aside_for_its_size_is_said_once_a_designation_and_wakes() {
    let (t, common) = world("t03-sized");
    pool(&t, &common, "");
    designate(&common, &["494 T98", "494 T99"], "d1");
    let made = said(&common, NOW, false);
    assert_eq!(made.len(), 2, "{made:?}");
    assert_eq!(
        (&made[1]["task"], &made[1]["run"]),
        (&"494 T98".into(), &"d1".into())
    );
    let told = take_unread_split(&common);
    assert_eq!(told.len(), 1);
    assert!(!told[0].1, "{told:?}");
    assert!(told[0].0.contains("lane: the designated 494 T98 is passed over, the next tasks briefed - make builder-brief refuses its size (MEASURES=7"), "{told:?}");
    assert!(said(&common, NOW, true).is_empty());
    designate(&common, &["494"], "d2");
    assert_eq!(said(&common, NOW, true).len(), 4);
    assert_eq!(moves_named(&common, SIZED).len(), 3);
}
