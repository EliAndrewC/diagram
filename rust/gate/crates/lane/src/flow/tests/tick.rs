//! CASE 3, THE COORDINATOR'S TICK (486 T03, plan D1 and D5; spec US1 scenario 5, FR-005, SC-010): `make tick` in the coordinator's
//! tree commits its tick and archive move and files that commit onto `staging` by the filing's own by-ref door, `main` and `develop`
//! unmoved; in a pool tree it is refused, naming the hand-in. Red on a8aef3fa78's code: the tick wrote tasks.md and its archive and
//! committed nothing, `staging` waiting on a `make file-staged` the session had to remember, and ticked in a pool tree too
//! (both cases failed there, `make rust-test CRATE=rust/gate/crates/lane ONLY=flow::tests::tick`, 2026-12-13: staging unmoved; exit 0 for 2).

use std::path::Path;

use l7r_gate_core::Reply;

use super::{World, DEVELOP, SPEC, STAGING};

/// `make tick F=900 T=<task> NOTE=...` run in `tree` (`l7r-gate land --tick`), its note given on the line.
fn tick(tree: &Path, task: &str) -> Reply {
    let words = [
        "900".to_owned(),
        task.to_owned(),
        "the flow's tick".to_owned(),
    ];
    l7r_gate_land::land::file_staged::tick::tick_with(&words, tree, &|_| None)
}

#[test]
fn a_tick_in_the_coordinator_s_tree_puts_one_commit_on_staging_holding_its_box_and_archive_move() {
    let w = World::new("flow-tick");
    let (main, develop, was) = (w.tip("main"), w.tip(DEVELOP), w.tip(STAGING));
    let said = tick(&w.coordinator, "T02");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let tip = w.tip(STAGING);
    // one commit on `staging`, its parent the tip the tick found
    assert_ne!(tip, was, "staging unmoved: {}", said.stdout);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    // the box ticked and moved to the archive in that commit, T01 left open
    let changed = w.changed(&tip);
    assert!(changed.contains(&format!("{SPEC}/tasks.md")), "{changed:?}");
    assert!(
        w.ticked_at(&tip, "T02"),
        "{changed:?}\n{}",
        w.tasks_at(&tip)
    );
    assert!(!w.ticked_at(&tip, "T01"));
    // main and develop unmoved
    assert_eq!(w.tip("main"), main);
    assert_eq!(w.tip(DEVELOP), develop);
}

#[test]
fn a_tick_in_a_pool_tree_is_refused_naming_the_hand_in_and_ticks_nothing() {
    let w = World::new("flow-tick-pool");
    let was = w.tip(STAGING);
    let said = tick(&w.tree, "T01");
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stderr.contains("make builder-done"), "{}", said.stderr);
    let open = std::fs::read_to_string(w.tree.join(SPEC).join("tasks.md")).unwrap();
    assert!(open.contains("- [ ] T01"), "{open}");
    assert_eq!(w.tip(STAGING), was);
}
