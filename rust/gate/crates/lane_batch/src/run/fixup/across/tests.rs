// What a fix-up's own attempt keeps, read on lines held in memory.

use serde_json::json;

use super::*;

// At `fixup-partial` a lint or format fix-up keeps what `full` keeps - the crate checks' tests and coverage in every crate and the
// guard suites, unscoped - and the rest of the partial set where its commit does not reach. With every check scoped `reach` it
// would run more again than at `full`. A coverage gap's keeps stay its class's (`untouched`), and a red of no class keeps all in
// `reach`.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.partial_rerun.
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

// The class table: a fix-up answering only lint and format reds keeps the crate checks' tests and coverage in every crate, and the
// guard suites; one answering a test or coverage red keeps the crate checks only in the crates its commit does not touch; any red
// of no class - a build, a first-pass row - keeps nothing, and so does no red at all.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.lint_fix_keeps_tests.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.other_red_keeps_nothing.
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
    // a coverage gap or a test red keeps the crate checks, in the untouched crates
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

// A tier review's red - `review <finding> <class>` - keeps the crate checks in the crates the fix-up's commit does not touch, as a
// test or coverage red does, so one beside a lint red does not empty what is kept. An interface finding keeps nothing (a crate
// built on the changed one is untouched yet reads the new interface), and neither does a review unit whose class is no word of the
// table.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.test_fix_keeps_untouched.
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
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.own_attempt_only.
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
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.own_attempt_only.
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

// The reds appended to the one fix-up are answered by it as the first ones are, each once.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.test_fix_keeps_untouched.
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
