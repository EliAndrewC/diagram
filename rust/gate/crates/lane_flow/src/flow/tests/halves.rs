// A task briefed as a build half and handed in so: its commit goes onto `staging` at once, its box left open, and the pick that follows is
// its closing half. Kept off `staging` until that half handed in, a green fix would reach nobody meanwhile; passed over for its hand-in
// ref, the closing half would wait for a session to brief it by hand. Its tree starts at `staging`'s tip until `develop` has the half (S1881).

use std::io::Write as _;

use karo_gate_lane_dispatch::{dispatch::run, offer};
use karo_queue::builder_queue::staging_start::staging_start;

use super::{handed, World, DEVELOP, FEATURE, STAGING, WORK};

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_build_half_handed_in_is_followed_by_the_pick_of_its_closing_half() {
    let w = World::new("flow-halves");
    let names = [("900 T01".to_owned(), None)];
    let since = ("the run", "2026-12-24T18:00:00Z");
    karo_lane::pool_hold::run::set(&w.common, &names, since, (false, 2, 10)).unwrap();
    let brief = serde_json::json!({"utc": "2026-12-24T18:01:00Z", "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "build-half"});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .unwrap();
    writeln!(log, "{brief}").unwrap();
    let list = karo_lane::pool_hold::run::read(&w.common).unwrap();
    // the runner's own reading of the pick, the command it would run
    let picked = || {
        let verdict = offer::free_verdict_at(&w.common, &|_| false, 0, false);
        run::of_verdict(verdict, &list).map(|(_, command)| command)
    };
    // its builder holds the tree
    assert_eq!(picked(), None);
    let start = || staging_start(&w.root, FEATURE, &["T01".to_owned()]);
    assert_eq!(start(), None);
    let before = w.tip(STAGING);
    let said = w.hand_in();
    handed(&said);
    let half = w.tip(STAGING);
    assert_ne!(half, before);
    let waiting =
        karo_lane::lane_log::hand_ins(&karo_lane::lane_log::kept::hand_in_lines(&w.common));
    let commits: Vec<&str> = waiting.iter().map(|h| h.commit.as_str()).collect();
    assert_eq!(commits, [half.as_str()]);
    let refs = karo_lane::task_refs::read(&w.root).unwrap();
    assert!(refs.iter().any(|r| r.name == "900-T01"));
    let closing = "make builder-brief T=T01 F=900 KIND=closing-half";
    assert_eq!(picked().as_deref(), Some(closing));
    assert!(said.stdout.contains(closing), "{}", said.stdout);
    let own = format!("T01's own earlier hand-in {} ", &half[..10]);
    assert!(start().unwrap().starts_with(&own), "{:?}", start());
    // promoted like any other, its task open there too and its closing half still the pick
    assert!(w.promote());
    assert_eq!(start(), None);
    assert!(w.changed(DEVELOP).contains(&WORK.to_owned()));
    assert!(!w.ticked_at(DEVELOP, "T01"));
    assert_eq!(picked().as_deref(), Some(closing));
}
