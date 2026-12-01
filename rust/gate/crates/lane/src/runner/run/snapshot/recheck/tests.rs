//! Which reds a re-check on `staging`'s tip answers (465 T20).

use super::*;

fn units(us: &[&str]) -> Vec<String> {
    us.iter().map(|u| (*u).to_owned()).collect()
}

#[test]
fn one_step_over_crate_units_is_checkable_each_crate_once() {
    let got = checkable(&units(&[
        "rust/gate lint",
        "rust/gate/crates/lane rust/gate lint",
    ]));
    assert_eq!(
        got,
        Some((
            "lint".to_owned(),
            vec!["rust/gate".to_owned(), "rust/gate/crates/lane".to_owned()]
        ))
    );
}

#[test]
fn other_reds_are_not_checkable() {
    for us in [
        &["a cover-run"][..],
        &["lint"],
        &["a b c (+2 more) lint"],
        &["a lint", "b test"],
        &["first-pass T01: refused"],
        &[],
    ] {
        assert_eq!(checkable(&units(us)), None, "{us:?}");
    }
}

#[test]
fn only_a_green_re_check_of_the_frozen_snapshot_waits() {
    let lane = vec![
        json!({"event": EVENT, "code": 1, "frozen": "d1"}),
        json!({"event": EVENT, "code": 0, "frozen": "d2"}),
    ];
    assert!(!waits(&lane, "d1"));
    assert!(waits(&lane, "d2"));
    assert!(!waits(&lane, "d3"));
}
