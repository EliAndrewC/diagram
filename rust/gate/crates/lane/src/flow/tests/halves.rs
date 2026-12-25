// A task briefed as a build half and handed in so: the pick that follows is its closing half, while the build half's commit waits under
// its hand-in ref. Passed over for that ref, the closing half would wait for a session to brief it by hand.

use std::io::Write as _;

use l7r_gate_lane_dispatch::{dispatch::run, offer};

use super::{handed, World, STAGING};

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_build_half_handed_in_is_followed_by_the_pick_of_its_closing_half() {
    let w = World::new("flow-halves");
    let names = [("900 T01".to_owned(), None)];
    let since = ("the run", "2026-12-24T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, since, (false, 2, 10)).unwrap();
    let brief = serde_json::json!({"utc": "2026-12-24T18:01:00Z", "event": "brief", "tree": w.tree, "detail": "900 T01", "kind": "build-half"});
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .unwrap();
    writeln!(log, "{brief}").unwrap();
    let list = l7r_lane::pool_hold::run::read(&w.common).unwrap();
    // the runner's own reading of the pick, the command it would run
    let picked = || {
        let verdict = offer::free_verdict_at(&w.common, &|_| false, 0, false);
        run::of_verdict(verdict, &list).map(|(_, command)| command)
    };
    // its builder holds the tree
    assert_eq!(picked(), None);
    let before = w.tip(STAGING);
    let said = w.hand_in();
    handed(&said);
    assert_eq!(w.tip(STAGING), before);
    let refs = l7r_lane::task_refs::read(&w.root).unwrap();
    assert!(refs.iter().any(|r| r.name == "900-T01"));
    let closing = "make builder-brief T=T01 F=900 KIND=closing-half";
    assert_eq!(picked().as_deref(), Some(closing));
    assert!(said.stdout.contains(closing), "{}", said.stdout);
}
