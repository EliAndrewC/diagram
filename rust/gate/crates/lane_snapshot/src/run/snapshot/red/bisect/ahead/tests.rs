// Which units are asked, before which prefix, on a directory with no repository; and the prefix brought and run on the git in memory,
// `make` answered by the test (`run/described.rs`).

use super::super::step::{Chain, Point};
use super::*;
use crate::run::bare::{bare, gap, hand_ins, phase, redden, reds, row, strings, Bare, ID};
use crate::run::described::{world, World};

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
    let text = "HOOK TESTS FAILED: karo-guard.sh (whole log kept: /c/x.log)\nhooks-test FAILED: karo-guard.sh\n";
    let r = redden(&reds(&[], text), &[]);
    assert_eq!(r.units, ["hooks karo-guard.sh"]);
    assert!(of_run(&r, "hooks karo-guard.sh", &b.tree));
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

// A world whose `make` is red, saying `said`, while the lane's tree holds `rule.txt`.
fn ruled(tag: &str, said: &'static str) -> World {
    world(tag, &[("lib/two/held.rs", "held\n")], move |tree, _| {
        if tree.join("rule.txt").is_file() {
            return (2, said.to_owned());
        }
        (0, String::new())
    })
}

// What [`stands`] says of the red `r` placed on the second of `of`, and the runs it counted.
fn asked(w: &World, of: &[HandIn], r: &Redden) -> (Vec<String>, usize) {
    let todo: Vec<&HandIn> = of.iter().collect();
    let mut runs = 0;
    let on = (1, &r.units[..]);
    let stood = stands(&w.lane(), &w.snap(), &todo, r, on, None, &mut runs);
    (stood.unwrap(), runs)
}

// A crate's red that an earlier change brought stands in the prefix just before the change it is placed on, asked by the crate's own
// tests run afresh: it is not that change's. Where the prefix is green the red is the change's own, and no line says otherwise.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_crate_s_red_is_asked_of_the_prefix_before_by_the_crate_s_own_tests() {
    let r = redden(&reds(&[phase("test", "lib/two")], ""), &[]);
    for (first, stood) in [("rule.txt", r.units.clone()), ("a.txt", Vec::new())] {
        let w = ruled("lane-ahead-crate", "");
        let of = [
            w.change("T01", &[(first, "1\n")]),
            w.change("T02", &[("lib/two/x.rs", "x\n")]),
        ];
        assert_eq!(asked(&w, &of, &r), (stood.clone(), 1));
        let probe = json!(["rust-test CRATE=lib/two KARO_RUST_FRESH=1"]);
        assert_eq!(w.each("run", "targets"), [probe]);
        assert_eq!(w.each("run", "prefix"), [json!(of[0].commit)]);
        let spared = w.of("spared");
        assert_eq!(spared.len(), usize::from(!stood.is_empty()), "{first}");
        for x in spared {
            assert_eq!((&x["change"], &x["k"]), (&json!(of[1].commit), &json!(1)));
            assert_eq!(x["units"], json!(stood));
        }
    }
}

// A check's finding in a file, which the whole gate alone answers, is asked by one `make done` of the prefix.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_check_s_finding_is_asked_of_the_prefix_before_by_the_whole_gate() {
    let said = "pipe-race: scripts/tool.sh:6: x\nhooks-test FAILED: pipe-race\n";
    let w = ruled("lane-ahead-finding", said);
    let of = [
        w.change("T01", &[("rule.txt", "1\n")]),
        w.change("T02", &[("scripts/tool.sh", "x\n")]),
    ];
    let r = redden(&reds(&[], said), &[]);
    assert!(!r.units.is_empty());
    assert_eq!(asked(&w, &of, &r), (r.units.clone(), 1));
    assert_eq!(w.each("run", "targets"), [json!(["done"])]);
    assert_eq!(w.each("spared", "change"), [json!(of[1].commit)]);
}

// A prefix that does not merge with main shows nothing: none of it is run, and the red stays the change's. The whole merges, as main
// took the file as the change leaves it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_prefix_that_does_not_merge_with_main_spares_nothing() {
    let w = ruled("lane-ahead-unbrought", "");
    let of = [
        w.change("T01", &[("m.txt", "ours\n"), ("rule.txt", "1\n")]),
        w.change("T02", &[("m.txt", "main\n"), ("lib/two/x.rs", "x\n")]),
    ];
    w.main_moves(&[("m.txt", "main\n")]);
    let r = redden(&reds(&[phase("test", "lib/two")], ""), &[]);
    assert_eq!(asked(&w, &of, &r), (Vec::new(), 0));
    assert!(w.of("run").is_empty() && w.of("spared").is_empty());
}

// The shortest prefix that holds the change, never inside a repair chain; none at the candidate's end, nor for a change it lacks.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn the_prefix_with_the_change_ends_at_it_and_inside_no_repair_chain() {
    let mut d = Desc {
        chain: ["a", "b", "c", "d", "e"].map(point).to_vec(),
        ..Desc::default()
    };
    let of = |d: &Desc| ["a", "b", "e", "x"].map(|c| after(d, c));
    assert_eq!(of(&d), [Some(1), Some(2), None, None]);
    d.chains = vec![Chain {
        first: 1,
        repair: 3,
        last: 3,
    }];
    assert_eq!(of(&d), [Some(1), Some(4), None, None]);
}

// A red that a later change brought is not there with the change it is placed on: it is not that change's, asked by its crate's tests or by
// one gate. One that is there with it is its own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.prefix_before_asked.
#[test]
fn a_red_not_there_with_the_change_is_a_later_one_s() {
    let krate = redden(&reds(&[phase("test", "lib/two")], ""), &[]);
    let finding = redden(&reds(&[], &gap("lib/two/x.rs")), &[]);
    for r in [krate, finding] {
        for (own, later) in [("lib/two/y.rs", true), ("rule.txt", false)] {
            let w = ruled("lane-ahead-later", "");
            let edit = [("lib/two/x.rs", "x\n"), (own, "1\n")];
            let of = [
                w.change("T01", &edit),
                w.change("T02", &[("rule.txt", "2\n")]),
                w.change("T03", &[("a.txt", "1\n")]),
            ];
            let todo: Vec<&HandIn> = of.iter().collect();
            let mut runs = 0;
            let on = (0, &r.units[..]);
            let theirs = stands(&w.lane(), &w.snap(), &todo, &r, on, None, &mut runs).unwrap();
            let want = if later { r.units.clone() } else { Vec::new() };
            // a gate red with no line that names the unit does not show it
            if later || r.units[0].ends_with(" test") {
                assert_eq!((theirs, runs), (want, 1), "{:?}", r.units);
                assert_eq!(w.of("spared").len(), usize::from(later));
            }
            assert_eq!(w.each("run", "prefix"), [json!(of[0].commit)]);
        }
    }
}
