//! 486 T01: the hand-in's door for the lane's flow test (`super::super::hand_in_with`) reads its variables from its caller.

use std::cell::RefCell;

use l7r_shared::tempdir::TempDir;

/// No `MSG` given, in a directory that is no builder's tree: refused as `make builder-done` there is refused, nothing done.
#[test]
fn the_hand_in_door_reads_its_variables_from_its_caller() {
    let dir = TempDir::new("hand-in-door");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let asked = RefCell::new(Vec::new());
    let var = |n: &str| {
        asked.borrow_mut().push(n.to_owned());
        String::new()
    };
    let said = super::super::hand_in_with(&args, &dir, &var);
    assert_ne!(said.code, 0, "{}", said.stdout);
    let asked = asked.into_inner();
    assert!(asked.iter().any(|n| n == "MSG"), "{asked:?}");
}

/// 486 T02: the landing's door runs the landing's own argument checks - no feature directory here, so nothing lands, given the lane's
/// variables or none (the flow test's case 3 runs it whole).
#[test]
fn the_landing_door_runs_the_landing_s_own_checks() {
    let dir = TempDir::new("land-door");
    let args = ["9001".to_owned(), String::new()];
    let land = |vars: &[(&str, &str)]| super::super::land_with(&args, &dir, "n", vars, &dir).code;
    assert_eq!(land(&[]), 2);
    assert_eq!(land(&[("L7R_LANE_BATCH", "lane-1")]), 2);
}
