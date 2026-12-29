// Which prefix strays and what holds a snapshot run again, read alone.

use std::path::Path;

use super::{holds, strayed, Ran};
use crate::attribute::cases;
use crate::snapshot::red::Snap;

const SUITE_1: &str = "HOOK TESTS FAILED: karo-gate.sh.1\n  FAIL  case 1\n";
const SUITE_12: &str = "HOOK TESTS FAILED: karo-gate.sh.1\n  FAIL  case 12\n";

fn units() -> Vec<String> {
    vec![
        "hooks karo-gate.sh".to_owned(),
        "rust/gate/crates/x test".to_owned(),
    ]
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_prefix_strays_only_in_a_red_hook_suite_with_none_of_the_snapshot_s_cases() {
    let (first, other) = (cases(SUITE_1), cases(SUITE_12));
    let s = strayed(&units(), &first, &other, 3).unwrap();
    assert_eq!((s.k, s.suite.as_str()), (3, "hooks karo-gate.sh"));
    assert_eq!((s.first[0].name(), s.here[0].name()), ("case 1", "case 12"));
    // the snapshot's own case among the prefix's, a prefix with no case, a suite not among the red units, a Rust test's file
    let both = cases(&format!("{SUITE_1}  FAIL  case 12\n"));
    assert!(strayed(&units(), &first, &both, 3).is_none());
    assert!(strayed(&units(), &first, &[], 3).is_none());
    assert!(strayed(&["hooks other.sh".to_owned()], &first, &other, 3).is_none());
    let test = |t: &str| {
        cases(&format!(
            "thread '{t}' panicked at gate/crates/x/src/a.rs:1:1:\n"
        ))
    };
    assert!(strayed(&units(), &test("a"), &test("b"), 3).is_none());
}

// A snapshot whose attempt holds `output`, `held` against the run again `ran`.
fn held(output: &str, ran: &[Ran]) -> Option<String> {
    let dir = karo_os::tempdir::TempDir::new("stray-holds");
    let attempt = dir.join("check-1.log");
    std::fs::write(&attempt, output).unwrap();
    let (red, chain) = (vec!["hooks-test".to_owned()], Vec::new());
    let snap = Snap {
        id: "check-1",
        s: "s",
        d: "d",
        tree: Path::new("/"),
        attempt: &attempt,
        span: ("", ""),
        red: &red,
        unrun: &[],
        chain: &chain,
        since: None,
        part: None,
        nth: 0,
        from: 0,
        asked: &[],
    };
    holds(&snap, &units(), ran)
}

fn ran(output: &str, code: i32) -> Ran {
    Ran {
        target: "hooks-test".to_owned(),
        code,
        cases: cases(output),
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_run_again_holds_on_a_case_twice_or_a_red_beyond_its_suites() {
    assert_eq!(
        held(SUITE_1, &[ran(SUITE_1, 1)]).unwrap(),
        "the same case red twice: case 1"
    );
    let test = "thread 'a' panicked at gate/crates/x/src/a.rs:1:1:\n";
    for (again, code) in [("", 2), (test, 101)] {
        let why = held(SUITE_1, &[ran(again, code)]).unwrap();
        assert_eq!(why, "red in more than its suites' cases: hooks-test");
    }
    // green, or red only in another case of its suite: not reproducing
    assert!(held(SUITE_1, &[ran("", 0)]).is_none());
    assert!(held(SUITE_1, &[ran(SUITE_12, 1)]).is_none());
}

// A run again that finds the red gone ends its snapshot as green, so it asks the checks the snapshot's run ended before as well. Catches
// `develop` moved over a check that nothing ever ran.
// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_run_again_asks_the_checks_its_snapshot_was_ended_before() {
    let dir = karo_os::tempdir::TempDir::new("stray-unrun");
    let attempt = dir.join("check-1-again.log");
    let (red, unrun) = (
        vec!["hooks-test".to_owned()],
        vec!["rust-changed".to_owned()],
    );
    let snap = Snap {
        id: "check-1",
        s: "s",
        d: "d",
        tree: dir.path(),
        attempt: &attempt,
        span: ("", ""),
        red: &red,
        unrun: &unrun,
        chain: &[],
        since: None,
        part: None,
        nth: 0,
        from: 0,
        asked: &[],
    };
    let make = |_: &Path, target: &str, _: &Path| i32::from(target == "rust-changed");
    let tier = crate::snapshot::Tier {
        common: dir.path(),
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &[],
        tree: &|_| Err(String::new()),
        make: &make,
        push: &|_, _| Ok(()),
        mirror: &|_| Ok(()),
        refresh: &|_| (),
        env: &|_| None,
        second: None,
    };
    let ran = super::run_again(&tier, &snap, dir.path(), &attempt).unwrap();
    let why = holds(&snap, &units(), &ran).unwrap();
    assert_eq!(why, "red in more than its suites' cases: rust-changed");
}
