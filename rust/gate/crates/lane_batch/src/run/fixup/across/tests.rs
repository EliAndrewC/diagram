// What a fix-up's own attempt keeps (468 T19, T23, T203, T222, T253), read on lines held in memory (491 T06, plan D1, D4).

use serde_json::json;

use super::*;

// RED FIRST (review f261 of batch lane-214): at `fixup-partial` a lint or format fix-up keeps what `full` keeps - the crate checks'
// tests and coverage in every crate and the guard suites, unscoped (the GM 2026-12-01) - and the rest of the partial set where its
// commit does not reach; before it every check was scoped `reach`, so a lint fix-up re-ran the tests, coverage and suites its commit
// reached, more than at `full`. A coverage gap's keeps stay its class's (`untouched`), and a red of no class keeps all in `reach`.
#[test]
fn at_fixup_partial_a_fix_up_keeps_what_its_class_or_the_partial_re_run_keeps_each_at_its_own_scope(
) {
    let units = |u: &[&str]| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let kept = |u: &[&str]| partial(&units(u));
    assert_eq!(
        kept(&["lib/two lint", "lib/one format"]),
        [
            "test",
            "test-counters",
            "cover",
            "lint:reach",
            "dead:reach",
            "format:reach",
            "hooks"
        ]
    );
    assert_eq!(
        kept(&["a.rs cover-run"]),
        [
            "test:untouched",
            "test-counters:untouched",
            "cover:untouched",
            "lint:reach",
            "dead:reach",
            "format:reach",
            "hooks:reach"
        ]
    );
    assert_eq!(
        kept(&["lib/two build"]),
        [
            "test:reach",
            "test-counters:reach",
            "cover:reach",
            "lint:reach",
            "dead:reach",
            "format:reach",
            "hooks:reach"
        ]
    );
}

// THE CLASS TABLE (468 T19, T23, T24, `fixup/across.rs`): a fix-up answering only lint and format reds keeps the crate checks' tests
// and coverage in every crate, and the guard suites; one answering a test or coverage red keeps them only in the crates its commit does not touch; any red of
// no class - a build, a first-pass row - keeps nothing, and so does no red at all.
#[test]
fn a_fix_up_keeps_the_checks_its_reds_classes_share() {
    let units = |u: &[&str]| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let all = ["test", "test-counters", "cover"];
    let with_hooks = ["test", "test-counters", "cover", "hooks"];
    assert_eq!(keeps(&units(&["lib/two lint"])), with_hooks);
    assert_eq!(
        keeps(&units(&["lib/two lint", "lib/one format"])),
        with_hooks
    );
    let lint = units(&["lib/two lint", "lib/one format"]);
    assert!(!untouched(&lint));
    // RED FIRST (468 T23): a coverage gap or a test red kept nothing before it
    let gap = units(&["lib/two lint", "a.rs cover-run"]);
    assert_eq!(keeps(&gap), all);
    assert!(untouched(&gap));
    let test = units(&["lib/two test", "lib/one cover-run"]);
    assert_eq!(keeps(&test), all);
    assert!(untouched(&test));
    assert!(keeps(&units(&["lib/two lint", "lib/two cover-build"])).is_empty());
    assert!(keeps(&units(&["first-pass lint"])).is_empty());
    assert!(keeps(&units(&["first-pass test"])).is_empty());
    assert!(keeps(&units(&["lib/twolint"])).is_empty());
    assert!(keeps(&[]).is_empty());
}

// RED FIRST (468 T253): a tier review's red - `review <finding> <class>` - keeps the crate checks in the crates the fix-up's
// commit does not touch, as a test or coverage red does, so the lint and cover-run rows beside it decide; before it a review red
// was of no class and emptied `keeps()` (lane-218 to lane-221: cover re-ran over 5, 34, 34 and 34 crates). An interface finding
// keeps nothing (a crate built on the changed one is untouched yet reads the new interface), and neither does a review unit whose
// class is no word of the table.
#[test]
fn a_review_red_keeps_the_crate_checks_in_the_crates_its_fix_up_does_not_touch() {
    let units = |u: &[&str]| u.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let all = ["test", "test-counters", "cover"];
    for class in ["prose", "scope", "redo", "edge"] {
        let review = units(&[&format!("review f1 {class}")]);
        assert_eq!(keeps(&review), all, "{class}");
        assert!(untouched(&review), "{class}");
    }
    let mixed = units(&[
        "lib/two lint",
        "lib/one/a.rs cover-run",
        "review f283 scope",
        "review f284 redo",
    ]);
    assert_eq!(keeps(&mixed), all);
    assert!(untouched(&mixed));
    assert_eq!(
        partial(&units(&["lib/two lint", "review f1 prose"]))[..3],
        [
            "test:untouched",
            "test-counters:untouched",
            "cover:untouched"
        ]
    );
    assert!(keeps(&units(&["review f1 interface"])).is_empty());
    assert!(keeps(&units(&["lib/two lint", "review f1 interface"])).is_empty());
    assert!(keeps(&units(&["review f1 lint"])).is_empty());
    assert!(keeps(&units(&["review scope"])).is_empty());
}

// The attempt's word: the fix-up's sha, the red attempt, the checks and their scope.
#[test]
fn a_fix_up_s_own_attempt_is_told_its_commit_the_red_attempt_and_what_its_reds_keep() {
    let line = json!({"n": 1, "units": ["lib/two lint"], "carried": ["c1", "c2"]});
    let told = |units: &[&str], partial: bool| {
        let units: Vec<String> = units.iter().map(|u| (*u).to_owned()).collect();
        let on = ("lane-1", &line, &units[..]);
        kept(on, ("f1x0123456789", partial), ("m0", "m0"), &["c1", "c2"])
    };
    let said = |s: &str| Some(format!("f1x0123456 lane-1-1 {s}"));
    assert_eq!(
        told(&["lib/two lint", "lib/two format"], false),
        said("test,test-counters,cover,hooks")
    );
    assert_eq!(
        told(&["a.txt cover-run"], false),
        said("test,test-counters,cover untouched")
    );
    assert_eq!(
        told(&["a.txt cover-run"], true),
        said("test:untouched,test-counters:untouched,cover:untouched,lint:reach,dead:reach,format:reach,hooks:reach")
    );
    // a red of no class keeps nothing, and at `fixup-partial` what its commit does not reach
    assert_eq!(told(&["lib/two build"], false), None);
    assert!(told(&["lib/two build"], true).is_some());
}

// Another set than the fix-up was asked over, a main that moved beneath it, and a base with no main keep nothing.
#[test]
fn an_attempt_that_is_not_the_fix_up_s_own_keeps_nothing() {
    let line = json!({"n": 1, "carried": ["c1"]});
    let units = ["lib/two lint".to_owned()];
    let told = |mains, shas: &[&str]| {
        let on = ("lane-1", &line, &units[..]);
        kept(on, ("f1", false), mains, shas)
    };
    assert!(told(("m0", "m0"), &["c1"]).is_some());
    assert_eq!(told(("m0", "m0"), &["c1", "c2"]), None);
    assert_eq!(told(("m0", "m1"), &["c1"]), None);
    assert_eq!(told(("", ""), &["c1"]), None);
}

// 468 T222: the reds appended to the one fix-up are answered by it as the first ones are, each once.
#[test]
fn a_red_appended_to_the_fix_up_narrows_what_its_attempt_keeps() {
    let line = json!({"units": ["lib/two lint"]});
    let entry = json!({"units": ["lib/two lint", "lib/two/x.rs cover-run"]});
    let units = answered(&line, &entry).unwrap();
    assert_eq!(units, ["lib/two lint", "lib/two/x.rs cover-run"]);
    assert_eq!(keeps(&units), ["test", "test-counters", "cover"]);
    assert!(untouched(&units));
    assert_eq!(answered(&json!({}), &entry), None);
}
