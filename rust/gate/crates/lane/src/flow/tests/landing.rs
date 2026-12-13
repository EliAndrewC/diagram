//! CASE 3, THE LANDING (486 T02; spec US3 scenario 3, SC-002): the lane's landing moves main to `develop`'s snapshot, main's tree is
//! the snapshot's, and the landing writes no tick and no ledger row onto main - T01's plan review owes its ledger row, which the
//! hand-in carries. Red on 5d87b24c03's code: the landing commits `docs/records/review-ledger/2026-12.md` onto main (`cheap.rs`'s
//! `write_ledger`).

use l7r_gate_core::ci::fixtures::git;

use super::{handed, World, DEVELOP};

#[test]
#[ignore = "red until 486 T09: the landing writes the plan review's ledger row onto main in a commit of its own, the hand-in carrying none"]
fn the_landing_moves_main_to_the_snapshot_and_writes_nothing_of_its_own() {
    let w = World::new("flow-landing");
    w.review_t01();
    handed(&w.hand_in());
    assert!(w.promote());
    let snapshot = w.tip(DEVELOP);
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let main = w.tip("origin/main");
    // main moved to the snapshot: it holds it
    git(&w.root, &["merge-base", "--is-ancestor", &snapshot, &main]);
    // and no commit of the landing's own changes a tracked file: no tick, no ledger row
    let own = git(&w.root, &["diff", "--name-only", &snapshot, &main]);
    assert_eq!(own, "", "the landing's own change on main");
}
