//! The pick the wait asks (468 T184): none while a builder is in flight or under a pause, and named as the pool-idle Stop names it.

use std::path::PathBuf;

use l7r_shared::builder_pool::{self, Tree};
use l7r_shared::builder_queue::{Idle, Unlisted, Verdict};
use l7r_shared::tempdir::TempDir;

use super::{named, pick};

fn idle(tasks: &str, unlisted: &[&str]) -> Verdict {
    idle_next(tasks, unlisted, &[])
}

fn idle_next(tasks: &str, unlisted: &[&str], next: &[&str]) -> Verdict {
    Verdict::Idle(Idle {
        tree: PathBuf::from("/b1"),
        tasks: tasks.to_owned(),
        command: String::new(),
        flag: String::new(),
        why: String::new(),
        unlisted: unlisted
            .iter()
            .map(|t| Unlisted {
                tasks: (*t).to_owned(),
                kind: "fix".to_owned(),
                command: String::new(),
            })
            .collect(),
        next: next.iter().map(|n| (*n).to_owned()).collect(),
        pick: l7r_shared::handout::Pick::default(),
        passed: Vec::new(),
    })
}

#[test]
fn an_idle_verdict_names_its_pick_then_its_next_and_any_other_names_none() {
    let none: Vec<String> = Vec::new();
    assert_eq!(named(Verdict::Quiet), none);
    assert_eq!(named(Verdict::Unread("q".to_owned())), none);
    assert_eq!(named(idle("468 T184", &[])), ["468 T184"]);
    assert_eq!(named(idle("", &["463 T159", "463 T163"])), ["463 T159"]);
    assert_eq!(named(idle("", &[])), none);
    // 468 T185: the next picks follow the pick
    assert_eq!(
        named(idle_next("468 T184", &[], &["468 T185", "470 T120"])),
        ["468 T184", "468 T185", "470 T120"]
    );
    // 468 T187: a repair pick is named as the next picks name it, its decoration dropped
    assert_eq!(
        named(idle_next(
            "461 T13 (repair r3), a FRESH builder",
            &[],
            &["468 T184"]
        )),
        ["461 T13", "468 T184"]
    );
}

#[test]
fn no_pick_is_offered_with_a_builder_in_flight_under_a_pause_or_with_no_queue() {
    let t = TempDir::new("lane-wake-offer-pick");
    let common = t.path().join("repo").join(".git");
    std::fs::create_dir_all(&common).unwrap();
    // no pool, no queue: nothing offered
    assert!(pick(&common)().is_empty());
    // a pause of the GM's
    l7r_shared::pool_hold::pause(&common, "the GM's pause", "2026-12-05T12:00:00Z").unwrap();
    assert!(pick(&common)().is_empty());
    // a builder in flight
    let held = Tree {
        tree: t.path().join("b1"),
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T184".to_owned()],
        since: "2026-12-05T12:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[held]).unwrap();
    assert!(pick(&common)().is_empty());
}
