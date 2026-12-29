// A prefix red on another case of the snapshot's suite: the suite is unsteady, and bisecting it would hold every hand-in off
// `develop` for hours and find nothing. Such a prefix ends the bisection and the snapshot's red check is run once more. The
// snapshot is held only where the same case fails twice (or the run again is red beyond its suite's cases); else it ends as a green
// one, `develop` moved to it.

use super::*;

// The suite's red output naming `case`.
fn suite_red(case: &str) -> String {
    format!("HOOK TESTS FAILED: karo-gate.sh.1 (whole log kept: /x)\n  FAIL  {case}\n")
}

// Four plain changes on `staging`, then one step of the tier whose `hooks-test` runs answer `runs` in turn (output, exit), green past
// them; `rust-test` is green. The snapshot runs first, its prefix of two next (the bisection's first probe).
fn bisected(tag: &str, runs: &[(String, i32)]) -> (World, Vec<String>) {
    let (w, shas, ended) = ended(tag, runs, &|_| ());
    ended.unwrap();
    (w, shas)
}

// [`bisected`] with how the step ended, `ran` told each attempt file as its run is written.
fn ended(
    tag: &str,
    runs: &[(String, i32)],
    ran: &dyn Fn(&Path),
) -> (World, Vec<String>, Result<bool, String>) {
    let w = World::new(tag);
    let shas: Vec<String> = (0..4).map(|i| w.hand_in(&format!("f{i}.txt"))).collect();
    let n = std::cell::Cell::new(0);
    let make = |_: &Path, target: &str, attempt: &Path| {
        if target != "hooks-test" {
            return 0;
        }
        let (said, code) = runs.get(n.get()).cloned().unwrap_or_default();
        n.set(n.get() + 1);
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        text.push_str(&said);
        std::fs::write(attempt, text).unwrap();
        ran(attempt);
        code
    };
    let checks = checks();
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    let ended = step(&tier, &mut None);
    (w, shas, ended)
}

// The tier's `owed` lines, less the one marked `unnamed`, which only tells the session that a bisection has started.
fn owed(w: &World) -> Vec<Value> {
    of(w, "owed")
        .into_iter()
        .filter(|l| l["unnamed"].is_null())
        .collect()
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn the_same_case_red_twice_holds_the_snapshot_with_one_owed_line_and_nothing_ejected() {
    let runs = [
        suite_red("case 1"),
        suite_red("case 12"),
        suite_red("case 1"),
    ]
    .map(|s| (s, 1));
    let (w, _) = bisected("check-stray-held", &runs);
    // one prefix, then the run again: no further prefix bisected, nothing ejected
    assert_eq!(prefix_runs(&w, "check-1").len(), 1);
    assert!(of(&w, "eject").is_empty());
    let rerun = of(&w, "rerun");
    assert_eq!(rerun.len(), 1);
    assert_eq!(rerun[0]["reproduced"], true);
    assert_eq!(rerun[0]["k"], 2);
    assert_eq!(rerun[0]["suite"], "hooks karo-gate.sh");
    assert_eq!(rerun[0]["first"], "case 1");
    assert_eq!(rerun[0]["prefix"], "case 12");
    assert!(rerun[0]["attempt"]
        .as_str()
        .unwrap()
        .ends_with("check-1-again.log"));
    let owed = owed(&w);
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0]["why"], "stray");
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.contains("the same case red twice: case 1") && said.contains("prefix p2"),
        "{said}"
    );
    // develop where it stood; a later step runs nothing until staging moves
    assert_ne!(develop_at(&w), staging_at(&w));
    assert!(of(&w, "moved").is_empty());
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_red_that_does_not_reproduce_ends_the_snapshot_green_and_moves_develop_to_it() {
    // run again green, or red only in yet another case of the same suite
    for (tag, again) in [
        ("check-stray-green", (String::new(), 0)),
        ("check-stray-other", (suite_red("case 12"), 1)),
    ] {
        let runs = [(suite_red("case 1"), 1), (suite_red("case 12"), 1), again];
        let (w, _) = bisected(tag, &runs);
        assert_eq!(prefix_runs(&w, "check-1").len(), 1, "{tag}");
        assert!(of(&w, "eject").is_empty(), "{tag}");
        let rerun = of(&w, "rerun");
        assert_eq!(rerun[0]["reproduced"], false, "{tag}");
        assert!(owed(&w).is_empty(), "{tag}");
        assert_eq!(develop_at(&w), staging_at(&w), "{tag}");
        let moved = of(&w, "moved");
        assert_eq!(moved.len(), 1, "{tag}");
        assert_eq!(moved[0]["id"], "check-1", "{tag}");
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_run_again_red_beyond_its_suite_s_cases_holds_the_snapshot() {
    let runs = [
        (suite_red("case 1"), 1),
        (suite_red("case 12"), 1),
        ("no case at all\n".to_owned(), 2),
    ];
    let (w, _) = bisected("check-stray-uncased", &runs);
    let owed = owed(&w);
    assert_eq!(owed.len(), 1);
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.contains("red in more than its suites' cases: hooks-test"),
        "{said}"
    );
    assert_ne!(develop_at(&w), staging_at(&w));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again.
#[test]
fn a_prefix_red_on_the_snapshot_s_own_case_is_bisected_as_ever() {
    // the prefix of two red in case 1 (and case 12 beside it), the prefix of one green: the second change ejected, no run again
    let both = format!("{}  FAIL  case 12\n", suite_red("case 1"));
    let runs = [(suite_red("case 1"), 1), (both, 1)];
    let (w, shas) = bisected("check-stray-same", &runs);
    assert!(of(&w, "rerun").is_empty());
    let eject = of(&w, "eject");
    assert_eq!(eject.len(), 1);
    assert_eq!(eject[0]["change"], shas[1].as_str());
}

// A run again whose attempt file cannot be made is the step's error, naming the file.
#[test]
fn a_run_again_with_no_attempt_file_is_an_error() {
    let runs = [suite_red("case 1"), suite_red("case 12")].map(|s| (s, 1));
    // a directory stands where the run again would write
    let blocked = |attempt: &Path| {
        let _ = std::fs::create_dir(attempt.with_file_name("check-1-again.log"));
    };
    let (w, _, ended) = ended("check-stray-unwritten", &runs, &blocked);
    let why = ended.unwrap_err();
    assert!(why.contains("check-1-again.log"), "{why}");
    assert!(of(&w, "rerun").is_empty());
}
