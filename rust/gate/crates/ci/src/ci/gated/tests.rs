// The route and a gated push's conditions, on a repository held in memory.

use super::super::fixtures::{commit, git, held_repo};
use super::{cli, entry, excused, green_since_edit, merged_engine_green, record_expedite};
use crate::state;

fn ask(dir: &std::path::Path, args: &[&str]) -> crate::Reply {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    cli(&owned, dir, None)
}

#[test]
fn the_route_is_direct_with_no_engine_code_and_gated_with_it() {
    // Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
    let dir = held_repo("route");
    commit(&dir, "docs/a.md", "x");
    assert_eq!(ask(&dir, &["status", "--route"]).stdout, "DIRECT\n");
    commit(&dir, "pool/m.json", "x = 2\n");
    assert_eq!(ask(&dir, &["status", "--route"]).stdout, "GATED\n");
}

// A repository whose delta changes engine code.
fn engine_delta(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = held_repo(tag);
    commit(&dir, "pool/m.json", "x = 1\n");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    commit(&dir, "pool/m.json", "x = 2\n");
    dir
}

#[test]
fn a_gated_push_needs_a_green_local_done_of_exactly_the_merged_engine_content() {
    karo_project::testkit::shop();
    // Asserts PAID_CI_RUN_CONDITIONS.green_since_edit.
    let dir = engine_delta("gated");
    let none = ask(&dir, &["gated-check"]);
    assert_eq!(none.code, 1);
    assert!(
        none.stdout.contains("no local check recorded") && none.stdout.contains("verdict: REFUSE(")
    );
    state::write(&dir, "failed-gate", "done").unwrap();
    assert!(ask(&dir, &["status"])
        .stdout
        .contains("the last gate FAILED"));
}

// A green local `make quick` in place of `make done`. This and the next are tests of their own because all the checks in one test
// ran over the time a test may take.
#[test]
fn a_green_local_quick_is_no_green_local_done() {
    karo_project::testkit::shop();
    // Asserts PAID_CI_RUN_CONDITIONS.merged_engine_green.
    let dir = engine_delta("gated-quick");
    state::write(&dir, "green-local", "quick").unwrap();
    let quick = ask(&dir, &["gated-check"]);
    assert!(quick.stdout.contains("no green local `make done`"));
}

// The green local `make done` that [`a_gated_push_needs_a_green_local_done_of_exactly_the_merged_engine_content`] asks for, and the
// code moving after it.
#[test]
fn a_green_local_done_pushes_until_the_code_changes() {
    karo_project::testkit::shop();
    // Asserts PAID_CI_RUN_CONDITIONS.merged_engine_green.
    // Asserts PAID_CI_RUN_CONDITIONS.green_since_edit.
    let dir = engine_delta("gated-done");
    state::write(&dir, "green-local", "done").unwrap();
    let done = ask(&dir, &["gated-check"]);
    assert_eq!(done.code, i32::from(!done.stdout.contains("verdict: PUSH")));
    assert!(done
        .stdout
        .contains("a green local `make done` on exactly the engine content"));
    commit(&dir, "pool/m.json", "x = 3\n");
    assert!(ask(&dir, &["gated-check"])
        .stdout
        .contains("the code changed since"));
}

#[test]
fn a_merge_conflict_refuses_before_the_conditions_and_the_usage_says_what_exists() {
    // Asserts PAID_CI_RUN_CONDITIONS.conflict_refused_first.
    let dir = held_repo("conflict");
    commit(&dir, "pool/m.json", "ours = 1\n");
    let head = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["reset", "-q", "--hard", "HEAD~1"]);
    commit(&dir, "pool/m.json", "theirs = 1\n");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&dir, &["reset", "-q", "--hard", &head]);
    let got = ask(&dir, &["gated-check"]);
    assert_eq!(got.code, 1);
    assert!(got.stdout.contains("verdict: REFUSE(merge-conflict)"));
    assert_eq!(ask(&dir, &["nonsense"]).code, 2);
}

#[test]
fn an_unreadable_repository_is_an_error_and_the_live_door_refuses_outside_make() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let _none = karo_os::testkit::git::elsewhere();
    let dir = super::super::fixtures::scratch("norepo");
    assert_eq!(ask(&dir, &["status", "--route"]).code, 2);
    assert_eq!(ask(&dir, &["status"]).code, 2);
    assert_eq!(ask(&dir, &["gated-check"]).code, 2);
    assert_eq!(entry(&["status".to_owned()], &dir).code, 2);
}

#[test]
fn every_condition_holding_is_a_push() {
    // Asserts PAID_CI_RUN_CONDITIONS.all_conditions_shown.
    let row = |passed| super::Condition {
        name: "a",
        passed,
        why: String::new(),
    };
    assert_eq!(super::verdict_of(&[row(true), row(true)]), "PUSH");
    assert_eq!(super::verdict_of(&[row(true), row(false)]), "REFUSE(a)");
}

// A process table with one make in it, run in `cwd`, or none.
struct Under(Option<String>);

impl karo_gate_core::via_make::Procs for Under {
    fn ancestry(&self) -> Vec<u32> {
        self.0.iter().map(|_| 1).collect()
    }

    fn comm(&self, _: u32) -> String {
        "make".to_owned()
    }

    fn cwd(&self, _: u32) -> String {
        self.0.clone().unwrap_or_default()
    }

    fn cmdline(&self, _: u32) -> Vec<String> {
        vec!["make".to_owned(), "ci-status".to_owned()]
    }
}

#[test]
fn outside_make_the_route_refuses_and_names_the_target_and_under_it_answers() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_under_make.
    let dir = held_repo("no-make");
    let got = super::guarded(&["status".to_owned()], &dir, &Under(None), None);
    assert_eq!(got.code, 2);
    assert!(got.stderr.contains("make ci-status"));
    let here = Under(Some(dir.display().to_string()));
    let got = super::guarded(&["nonsense".to_owned()], &dir, &here, None);
    assert!(!got.stderr.contains("make ci-status"));
}

// A failed condition passes on a reason that clears the shared floor and says what it excused; one word, two words under eight characters or
// no reason leaves it failed, and a reason not taken is said so.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gate_excused.
#[test]
fn an_expedite_with_a_reason_excuses_the_two_green_conditions_and_says_so() {
    let refused = excused(green_since_edit(None, "h", None), Some("the staging chain"));
    assert!(refused.passed);
    assert_eq!(
        refused.why,
        "EXPEDITED - the staging chain; the full `make done` is owed on main afterwards (unexcused: no local check recorded - run \
         `make done` first)"
    );
    assert!(
        excused(
            merged_engine_green(None, "k", None),
            Some("the staging chain")
        )
        .passed
    );
    for short in ["hurry", "a b", "go now"] {
        let left = excused(green_since_edit(None, "h", None), Some(short));
        assert!(!left.passed, "{short}");
        assert_eq!(
            left.why,
            "no local check recorded - run `make done` first (EXPEDITE_OK not taken: its reason needs two words and eight characters)"
        );
    }
    assert!(!excused(green_since_edit(None, "h", None), None).passed);
}

// A green that kept crate checks unrun across a fix-up lets its own attempt's push by, and stops every other push until a gate has run
// them. Were either condition to read it as whole, code would reach main with those checks never run on it.
// Asserts PAID_CI_RUN_CONDITIONS.green_since_edit.
// Asserts PAID_CI_RUN_CONDITIONS.merged_engine_green.
#[test]
fn an_attempts_green_lets_no_other_push_by() {
    let st = state::State {
        event: "green-local".to_owned(),
        target: "done".to_owned(),
        utc: "2026-12-25T00:00:00Z".to_owned(),
        hash: "h".to_owned(),
        commit: "c".to_owned(),
        engine_key: "k".to_owned(),
        attempt: "lane-1-2".to_owned(),
    };
    for (attempt, passes) in [
        (Some("lane-1-2"), true),
        (Some("lane-1-3"), false),
        (None, false),
    ] {
        assert_eq!(merged_engine_green(Some(&st), "k", attempt).passed, passes);
        assert_eq!(green_since_edit(Some(&st), "h", attempt).passed, passes);
    }
    let why = green_since_edit(Some(&st), "h", None).why;
    assert!(
        why.contains("for lane attempt lane-1-2 alone") && why.contains("run `make done` again")
    );
}

// An expedite is kept with its reason where it excused a condition, and a push that needed none keeps nothing.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn an_expedite_that_excused_a_condition_is_recorded_with_its_reason() {
    let log = karo_os::tempdir::TempDir::new("gated-expedite");
    let why = Some("the staging chain");
    record_expedite("  ok  green-since-edit: green\n", why, log.path());
    record_expedite("  ok  green-since-edit: EXPEDITED - x\n", None, log.path());
    assert_eq!(std::fs::read_dir(log.path()).unwrap().count(), 0);
    record_expedite("  ok  green-since-edit: EXPEDITED - x\n", why, log.path());
    let kept = std::fs::read_dir(log.path()).unwrap().next().unwrap();
    let text = std::fs::read_to_string(kept.unwrap().path()).unwrap();
    assert!(text.contains("the staging chain") && text.contains("expedite-ok"));
}
