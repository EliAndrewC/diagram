//! The pick the wait asks (468 T184): none while a builder is in flight or under a pause, and named as the pool-idle Stop names it.

use std::path::PathBuf;

use l7r_shared::builder_pool::{self, Tree};
use l7r_shared::builder_queue::{Idle, Unlisted, Verdict};
use l7r_shared::tempdir::TempDir;

use super::{named, pick};

fn idle(tasks: &str, unlisted: &[&str]) -> Verdict {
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
        next: Vec::new(),
        blocking: false,
    })
}

#[test]
fn an_idle_verdict_names_its_pick_and_any_other_names_none() {
    assert_eq!(named(Verdict::Quiet), None);
    assert_eq!(named(Verdict::Unread("q".to_owned())), None);
    assert_eq!(named(idle("468 T184", &[])).as_deref(), Some("468 T184"));
    assert_eq!(
        named(idle("", &["463 T159", "463 T163"])).as_deref(),
        Some("463 T159")
    );
    assert_eq!(named(idle("", &[])), None);
}

#[test]
fn no_pick_is_offered_with_a_builder_in_flight_under_a_pause_or_with_no_queue() {
    let t = TempDir::new("lane-wake-offer-pick");
    let common = t.path().join("repo").join(".git");
    std::fs::create_dir_all(&common).unwrap();
    // no pool, no queue: nothing offered
    assert_eq!(pick(&common)(), None);
    // a pause of the GM's
    l7r_shared::pool_hold::pause(&common, "the GM's pause", "2026-12-05T12:00:00Z").unwrap();
    assert_eq!(pick(&common)(), None);
    // a builder in flight
    let held = Tree {
        tree: t.path().join("b1"),
        feature: "468-landing-lane-pipeline".to_owned(),
        tasks: vec!["T184".to_owned()],
        since: "2026-12-05T12:00:00Z".to_owned(),
    };
    builder_pool::write(&common, &[held]).unwrap();
    assert_eq!(pick(&common)(), None);
}
