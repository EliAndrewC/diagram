use serde_json::{json, Value};

use super::{before, crate_of, doubtful, failed_code, stuck};

fn ran(id: &str, unrun: &[&str]) -> Value {
    json!({"event": "run", "id": id, "unrun": unrun})
}

fn red(id: &str, unit: &str) -> Value {
    json!({"event": "red-units", "id": id, "units": [unit]})
}

// Would catch a red called standing though the snapshot between passed the unit or its change was put out, one lost behind a run cut short, as
// check-4460's was behind check-4461's on 2026-12-28, and a prefix's run taken for a snapshot's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn the_snapshot_before_is_the_last_that_was_asked_the_unit() {
    let units = ["rust/c test".to_owned()];
    let of = |own: &[Value]| before(own, "check-3", &units).map(|l| l["id"].clone());
    let first = [red("check-1", "rust/c test"), ran("check-1", &[])];
    let with = |more: &[Value]| [&first[..], more].concat();
    assert_eq!(of(&with(&[])), Some(json!("check-1")));
    let cut = [red("check-2", "quick"), ran("check-2", &["rust-changed"])];
    assert_eq!(of(&with(&cut)), Some(json!("check-1")));
    assert_eq!(of(&with(&[ran("check-2", &[])])), None);
    let prefix = json!({"event": "run", "id": "check-1", "prefix": "abc"});
    assert_eq!(of(&with(&[prefix])), Some(json!("check-1")));
    let out = json!({"event": "eject", "batch": "check-1"});
    assert_eq!(of(&with(&[out])), None);
    assert_eq!(of(&[]), None);
}

// Would catch a crate named by a file of it, and a test that failed or a crate that did not build taken for a rule's red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_unit_names_its_crate_and_an_output_whether_code_failed() {
    assert_eq!(
        crate_of("rust/gate/crates/a test"),
        Some("rust/gate/crates/a")
    );
    assert_eq!(crate_of("rust/gate/a/src/b.rs test"), Some("rust/gate/a"));
    assert_eq!(crate_of("builder-steps"), None);
    assert!(failed_code("x\ntest result: FAILED. 0 passed"));
    assert!(failed_code("error: could not compile `a`"));
    assert!(!failed_code("6 tests of `m` start the real git, 5 may"));
}

// Would catch a second word of a red whose stuck change the session was told of, and silence over another snapshot that lacks that change.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn a_change_a_search_stopped_on_is_told_of_already() {
    let own = [json!({"event": "owed", "stuck": "abc"})];
    let chain = |c: &str| [c.to_owned()];
    assert!(stuck(&own, &chain("abc")));
    assert!(!stuck(&own, &chain("def")));
}

// Would catch a failing test, a verdict, or a check with no program to blame taken for the judging program's fault.
// Asserts RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix.
#[test]
fn only_a_red_that_no_code_and_nobody_s_verdict_explains_may_be_the_judge_s_own() {
    for (check, output, may) in [
        ("rust-changed", "6 tests start git", true),
        ("rust-test CRATE=rust/a", "test result: FAILED", false),
        (
            "builder-steps",
            "test result: FAILED. of another check",
            true,
        ),
        (
            "builder-steps",
            "2 problem(s) with x that stop promotion. First ask",
            false,
        ),
        ("taken-ids", "", false),
    ] {
        assert_eq!(doubtful(check, output), may, "{check} {output}");
    }
}
