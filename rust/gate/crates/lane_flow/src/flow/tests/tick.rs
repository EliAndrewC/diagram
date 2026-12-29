// THE COORDINATOR'S TICK: `make tick` in the coordinator's tree commits its tick and files it onto `staging` by the filing's own by-ref
// door, which then moves the ticked box to the archive, `main` and `develop` unmoved. Nothing is left for the session to remember to file.
// In a pool tree the tick is refused, naming the hand-in, which ticks there.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;

use super::{World, DEVELOP, SPEC, STAGING};

// `make tick F=900 T=<task> NOTE=...` run in `tree` (`karo-gate land --tick`), its note given on the line.
pub(super) fn tick(tree: &Path, task: &str) -> Reply {
    let words = [
        "900".to_owned(),
        task.to_owned(),
        "the flow's tick".to_owned(),
    ];
    karo_gate_land_filing::file_staged::tick::tick_with(&words, tree, &|_| None)
}

#[test]
fn a_tick_in_the_coordinator_s_tree_puts_one_commit_on_staging_holding_its_box() {
    let w = World::new("flow-tick");
    let (main, develop, was) = (w.tip("main"), w.tip(DEVELOP), w.tip(STAGING));
    let said = tick(&w.coordinator, "T02");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let tip = w.tip(STAGING);
    // one commit on `staging`, its parent the tip the tick found: the task's file moved to `closed/`, T01 left open
    assert_ne!(tip, was, "staging unmoved: {}", said.stdout);
    assert_eq!(w.tip(&format!("{tip}^")), was);
    assert_eq!(
        w.changed(&tip),
        vec![format!("{SPEC}/tasks/closed/F900.T02.md")]
    );
    assert!(w.ticked_at(&tip, "T02"), "{}", w.tasks_at(&tip));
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
    assert!(w
        .tree
        .join(karo_gate_core::ci::fixtures::task_file(SPEC, "T01"))
        .is_file());
    assert_eq!(w.tip(STAGING), was);
}
