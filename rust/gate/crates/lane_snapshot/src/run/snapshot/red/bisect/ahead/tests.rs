// Which units are asked, before which prefix, on a directory with no repository; the prefix brought and run on real git is
// `run::tests::snapshot::ahead`'s.

use super::super::step::{Chain, Point};
use super::*;
use crate::run::bare::{bare, gap, hand_ins, phase, redden, reds, row, strings, Bare, ID};

fn snap(b: &Bare) -> Snap<'_> {
    Snap {
        id: ID,
        d: "0123456789abcdef",
        tree: &b.tree,
    }
}

fn point(change: &str) -> Point {
    Point {
        sha: change.to_owned(),
        change: Some(change.to_owned()),
        merge: false,
    }
}

// The prefix ends just before the change, or before the repair chain that place lies in: cut there, it would lack the chain's repair.
// Nothing stands before the first change, or before one the chain does not hold.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn the_prefix_ends_before_the_change_and_inside_no_repair_chain() {
    let mut d = Desc {
        chain: ["a", "b", "c", "d"].map(point).to_vec(),
        ..Desc::default()
    };
    let of = |d: &Desc| ["a", "b", "d", "x"].map(|c| before(d, c));
    assert_eq!(of(&d), [None, Some(1), Some(3), None]);
    d.chains = vec![Chain {
        first: 1,
        repair: 3,
        last: 3,
    }];
    assert_eq!(of(&d), [None, Some(1), Some(1), None]);
}

// A crate's tests are its own run's to answer and a coverage gap the gate's; a first-pass row and a review's finding are no run's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_row_and_a_review_s_finding_are_not_asked() {
    let b = bare("lane-ahead-askable");
    let r = redden(&reds(&[phase("test", "lib/two")], &gap("a.txt")), &[]);
    let of = |r: &Redden| -> Vec<(bool, bool)> {
        let one = |u: &String| (askable(r, u), of_run(r, u, &b.tree));
        r.units.iter().map(one).collect()
    };
    let mut both = of(&r);
    both.sort_unstable();
    assert_eq!(both, [(true, false), (true, true)]);
    assert!(!askable(&r, "a finding"));
    let rows = redden(&reds(&[], &row("461 T01: its box is not ticked")), &[]);
    assert!(!rows.units.is_empty());
    assert!(of(&rows).iter().all(|x| !x.0), "{:?}", rows.units);
}

// A span's revert that cannot be applied leaves the prefix red with nothing run, which shows no unit; one that ran shows the units its
// own `run` line says, and a green one none. The gate is handed in: a revert that does not apply is `gate::tests`'.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_prefix_that_ran_nothing_shows_nothing() {
    let b = bare("lane-ahead-nothing-ran");
    let r = redden(&reds(&[], &gap("a.txt")), &[]);
    let d = Desc {
        chain: ["a", "b", "c"].map(point).to_vec(),
        spans: vec![(0, "a".to_owned(), 2, "r".to_owned())],
        ..Desc::default()
    };
    let all = hand_ins("ab");
    let todo: Vec<&HandIn> = all.iter().collect();
    let of = |green: bool| {
        let part = (strings(&["a.txt", "b.txt"]), false);
        let gated = |_: &Lane, p: &Prefix, inside: &[Span]| {
            assert_eq!((p.prefix, p.k, p.n, p.afresh), ("a", 1, 7, false));
            // the span ends past this prefix, so its revert is owed on it
            assert_eq!(inside, d.spans);
            Ok(green)
        };
        shown(&b.lane(), &snap(&b), &todo, &r, (&d, 1, 7), part, &gated)
    };
    assert_eq!(of(false), Ok(Vec::new()));
    // another attempt's line is not this run's
    b.append("run", &json!({"batch": ID, "n": 6, "red": ["b.txt"]}));
    assert_eq!(of(false), Ok(Vec::new()));
    b.append("run", &json!({"batch": ID, "n": 7, "red": ["a.txt"]}));
    assert_eq!(of(false), Ok(strings(&["a.txt"])));
    assert_eq!(of(true), Ok(Vec::new()));
}

// A hook suite is a run of its own to ask.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_hook_suite_s_red_is_a_run_s_to_answer() {
    let b = bare("lane-ahead-suite");
    let text = "HOOK TESTS FAILED: l7r-guard.sh (whole log kept: /c/x.log)\nhooks-test FAILED: l7r-guard.sh\n";
    let r = redden(&reds(&[], text), &[]);
    assert_eq!(r.units, ["hooks l7r-guard.sh"]);
    assert!(of_run(&r, "hooks l7r-guard.sh", &b.tree));
    assert!(!of_run(&r, "hooks another.sh", &b.tree));
}

// Asked afresh, a unit stands where the prefix fails the case the whole failed, whatever its `run` line names; another event's or
// another batch's line is not its run.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_unit_asked_afresh_stands_by_its_failing_case() {
    const DIR: &str = "rust/gate/crates/land_carry";
    let panicked = |test: &str| {
        format!("thread 'carry::tests::{test}' panicked at gate/crates/land_carry/src/carry/tests.rs:158:5:\n")
    };
    let b = bare("lane-ahead-afresh");
    let file = |name: &str, test: &str| {
        let at = b.dir.path().join(name);
        std::fs::write(&at, panicked(test)).unwrap();
        at.to_string_lossy().into_owned()
    };
    let mut r = redden(&reds(&[phase("test", DIR)], ""), &[]);
    r.attempt = file("whole.log", "one");
    let d = Desc {
        chain: ["a", "b"].map(point).to_vec(),
        ..Desc::default()
    };
    let all = hand_ins("ab");
    let todo: Vec<&HandIn> = all.iter().collect();
    let unit = format!("{DIR} test");
    let of = || {
        let part = (vec![unit.clone()], true);
        let red = |_: &Lane, _: &Prefix, _: &[Span]| Ok(false);
        shown(&b.lane(), &snap(&b), &todo, &r, (&d, 1, 7), part, &red).unwrap()
    };
    let run = |event: &str, id: &str, at: &str| {
        b.append(event, &json!({"batch": id, "n": 7, "attempt": at}))
    };
    run("run", ID, &file("same.log", "one"));
    run("run", "lane-2", &file("theirs.log", "two"));
    run("beside", ID, &file("beside.log", "two"));
    assert_eq!(of(), [unit.as_str()]);
    run("run", ID, &file("other.log", "two"));
    assert!(of().is_empty());
}
