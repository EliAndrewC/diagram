// CASE 3, THE COORDINATOR'S TICK (486 T03, plan D1 and D5; spec US1 scenario 5, FR-005, SC-010): `make tick` in the coordinator's
// tree commits its tick and archive move and files that commit onto `staging` by the filing's own by-ref door, `main` and `develop`
// unmoved; in a pool tree it is refused, naming the hand-in. Red on a8aef3fa78's code: the tick wrote tasks.md and its archive and
// committed nothing, `staging` waiting on a `make file-staged` the session had to remember, and ticked in a pool tree too
// (both cases failed there, `make rust-test CRATE=rust/gate/crates/lane ONLY=flow::tests::tick`, 2026-12-13: staging unmoved; exit 0 for 2).

use std::path::Path;

use l7r_gate_core::Reply;

use super::{World, DEVELOP, SPEC, STAGING};

// `make tick F=900 T=<task> NOTE=...` run in `tree` (`l7r-gate land --tick`), its note given on the line.
fn tick(tree: &Path, task: &str) -> Reply {
    let words = [
        "900".to_owned(),
        task.to_owned(),
        "the flow's tick".to_owned(),
    ];
    l7r_gate_land_filing::file_staged::tick::tick_with(&words, tree, &|_| None)
}

#[test]
fn a_tick_in_the_coordinator_s_tree_puts_one_commit_on_staging_holding_its_box_and_archive_move() {
    let w = World::new("flow-tick");
    let (main, develop, was) = (w.tip("main"), w.tip(DEVELOP), w.tip(STAGING));
    let said = tick(&w.coordinator, "T02");
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let tip = w.tip(STAGING);
    // 477 T588: two commits on `staging` - the tick's, the box alone, its parent the tip the tick found; then the filing's own
    // archive move on the commit `staging` took, its one writer
    assert_ne!(tip, was, "staging unmoved: {}", said.stdout);
    let ticked = w.tip(&format!("{tip}^"));
    assert_eq!(w.tip(&format!("{ticked}^")), was);
    let boxed = w.changed(&ticked);
    assert_eq!(boxed, vec![format!("{SPEC}/tasks.md")]);
    assert!(
        said.stdout.contains("after its merge (477 T588)"),
        "{}",
        said.stdout
    );
    // the box ticked and moved to the archive by then, T01 left open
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
