// The carried batch's actor, on attempts held in memory over a lane with no repository: what each end writes and what the decider
// is told of it. No git, no `make`.

use super::super::bare::{bare, hand_in, hand_ins, Bare, ID};
use super::super::fixup::tests::{changes as files, phase, redden, reds, strings};
use super::*;

const PUSH: &str = "land: the push failed (exit 1) - its ticks reverted";

fn sets<'a>(b: &Bare, l: &'a Lane<'a>, changes: &'a [HandIn]) -> Sets<'a> {
    let mut s = Sets::of(l, ID, changes);
    s.tree.clone_from(&b.tree);
    s
}

// Attempt `n` red in `lib/two`'s test, the set's changes writing `of`.
fn red_at(n: usize, of: &[&str]) -> Redden {
    Redden {
        n,
        attempt: format!("/a/lane-1-{n}.log"),
        ..redden(&reds(&[phase("test", "lib/two")], ""), &files(of))
    }
}

#[test]
fn the_reader_counts_the_batch_s_own_runs_and_failed_pushes() {
    let b = bare("lane-sets-desc");
    let (l, two) = (b.lane(), hand_ins("ab"));
    assert_eq!(sets(&b, &l, &two).desc().runs, 0);
    b.append("batch", &json!({"batch": ID, "changes": ["a", "b"]}));
    b.append("run", &json!({"batch": ID, "n": 1}));
    b.append("push", &json!({"batch": ID, "failed": true}));
    b.append("run", &json!({"batch": ID, "n": 2}));
    b.append("push", &json!({"batch": ID}));
    let desc = Desc {
        changes: 2,
        waiting: false,
        runs: 2,
        push_failures: 1,
    };
    assert_eq!(sets(&b, &l, &two).desc(), desc);
}

// The changes a hold names are told by their index in the batch, not in the attempt's set.
#[test]
fn a_hold_s_changes_are_named_in_the_batch_and_its_words_said_at_the_end_once() {
    let b = bare("lane-sets-held");
    let (l, three) = (b.lane(), hand_ins("abc"));
    let hold = || Attempt::Held {
        waiting: vec![1],
        rows: strings(&["held by T09"]),
        commands: strings(&["make land F=461 T=\"T03 T09\""]),
        attempt: "/a/lane-1-1.log".to_owned(),
    };
    for (round, events) in [(1, vec!["landed", "owed", "owed"]), (2, vec!["landed"])] {
        let before = b.lines().len();
        let mut s = sets(&b, &l, &three);
        assert_eq!(s.landed(&[0, 2], true, hold()), Ok(Came::Held(vec![2])));
        let landed = if round == 1 { vec![0] } else { Vec::new() };
        let fin = Fin::Ended {
            landed,
            waited: vec![2],
            runs: 1,
        };
        s.ended(fin).unwrap();
        assert_eq!(b.events()[before..], events, "round {round}");
        let end = &b.lines()[before];
        assert_eq!(end["hold"]["held"], json!([three[2].commit]));
        assert_eq!(end["hold"]["rows"], json!(["held by T09"]));
        assert_eq!(end["hold"]["again"], json!(round == 2));
    }
    let lines = b.lines();
    let said = lines[2]["line"].as_str().unwrap();
    assert!(said.contains("461 T03 left waiting on a hold, not ejected (held by T09)"));
    assert!(said.contains("(make land F=461 T=\"T03 T09\"); the runner goes on"));
    assert!(lines.iter().all(|x| x[crate::lines::STOPPED] != true));
    assert!(b.entries().is_empty());
}

#[test]
fn a_set_whose_push_failed_twice_is_one_integrate_repair_a_feature_and_one_owed_line() {
    let b = bare("lane-sets-push");
    let mut all = hand_ins("ab");
    all.push(hand_in("462", &["T01"], "c"));
    let l = b.lane();
    let mut s = sets(&b, &l, &all);
    let failed = Attempt::PushFailed {
        line: PUSH.to_owned(),
        attempt: "/a/lane-1-2.log".to_owned(),
    };
    assert_eq!(s.landed(&[0, 1, 2], false, failed), Ok(Came::PushFailed));
    let filed = s.act(Do::Integrate(vec![0, 1, 2]));
    assert_eq!(filed, Ok(Outcome::Integrated));
    let entry = |r: &str, feature: &str, tasks: &[&str], of: &[HandIn]| {
        let ejected: Vec<&str> = of.iter().map(|h| h.commit.as_str()).collect();
        json!({"repair": r, "feature": feature, "tasks": tasks, "kind": "integrate", "ejected": ejected, "batch": ID,
            "why": "push", "units": [PUSH], "attempt": "/a/lane-1-2.log"})
    };
    let entries = [
        entry("r1", "461-x", &["T01", "T02"], &all[..2]),
        entry("r2", "462-y", &["T01"], &all[2..]),
    ];
    assert_eq!(b.entries(), entries);
    s.ended(Fin::Ended {
        landed: Vec::new(),
        waited: Vec::new(),
        runs: 2,
    })
    .unwrap();
    assert_eq!(b.events(), ["eject", "eject", "eject", "landed", "owed"]);
    let lines = b.lines();
    assert!(lines[..3].iter().all(|x| x["why"] == "push"));
    assert_eq!(lines[4].get(crate::lines::STOPPED), None);
    assert_eq!(
        lines[4]["line"],
        format!("lane: batch lane-1 green but its push failed twice - 461 T01 T02 filed as repair r1, 462 T01 filed as repair r2 (integrate, push: {PUSH}) - make builder-next hands it to a fresh builder: /a/lane-1-2.log")
    );
}

#[test]
fn a_refusal_routes_each_change_a_row_names_as_a_repair_of_its_own_with_its_rows_whole() {
    let b = bare("lane-sets-refused");
    let (l, three) = (b.lane(), hand_ins("abc"));
    let mut s = sets(&b, &l, &three);
    let rows = strings(&["T02, T03: owe their claims round"]);
    let refused = Attempt::Refused(red_at(1, &[]), vec![(0, rows.clone()), (1, rows.clone())]);
    let came = s.landed(&[1, 2], false, refused);
    assert_eq!(came, Ok(Came::Refused(vec![1, 2])));
    let entries = b.entries();
    assert_eq!(entries.len(), 2);
    for (e, h) in entries.iter().zip(&three[1..]) {
        assert_eq!(
            (&e["why"], &e["units"], &e["ejected"]),
            (&json!("refusal"), &json!(rows), &json!([h.commit]))
        );
    }
    assert_eq!(
        b.lines()[1]["line"],
        "lane: batch lane-1 refused at attempt 1 - 461 T02 ejected as repair r1 (refusal: T02, T03: owe their claims round) - make builder-next hands it to a fresh builder: /a/lane-1-1.log"
    );
}

#[test]
fn a_red_the_record_places_ejects_its_change_under_its_own_feature() {
    let b = bare("lane-sets-placed");
    let all = [
        hand_in("461", &["T01"], "a"),
        hand_in("461", &["T02"], "b"),
        hand_in("462", &["T01"], "c"),
    ];
    let l = b.lane();
    let mut s = sets(&b, &l, &all);
    let red = Attempt::Red(red_at(1, &["a.txt", "lib/two/x.rs"]));
    assert_eq!(s.landed(&[0, 2], false, red), Ok(Came::Out(vec![2])));
    assert_eq!(b.events(), ["attribute", "eject", "owed"]);
    let lines = b.lines();
    assert_eq!(lines[0]["how"], "record");
    assert_eq!(lines[0]["candidates"], json!([all[2].commit]));
    assert_eq!(lines[1]["change"], json!(all[2].commit));
    assert_eq!(
        lines[2]["line"],
        "lane: batch lane-1 red at attempt 1 - 462 T01 ejected as repair r1 (red: lib/two test) - make builder-next hands it to a fresh builder: /a/lane-1-1.log"
    );
    assert_eq!(
        b.entries(),
        [
            json!({"repair": "r1", "feature": "462-y", "tasks": ["T01"], "kind": "fix", "ejected": [all[2].commit], "batch": ID,
            "why": "red", "units": ["lib/two test"], "attempt": "/a/lane-1-1.log"})
        ]
    );
}

// An unplaced red names every change of its set and begins a halving, and a red half is told to it. Its ejection names the attempt
// its red rests on, or the first red attempt read where none has that number.
#[test]
fn a_red_on_no_change_begins_a_halving_whose_ejection_names_the_run_its_red_rests_on() {
    let b = bare("lane-sets-halved");
    let (l, three) = (b.lane(), hand_ins("abc"));
    let mut s = sets(&b, &l, &three);
    let first = Attempt::Red(red_at(1, &["b.txt", "c.txt"]));
    let halve = Came::Halve {
        named: vec![1, 2],
        riders: Vec::new(),
    };
    assert_eq!(s.landed(&[1, 2], false, first), Ok(halve));
    let lines = b.lines();
    assert_eq!(lines[0]["how"], "none");
    assert_eq!(
        lines[0]["candidates"],
        json!([three[1].commit, three[2].commit])
    );
    let half = Attempt::Red(red_at(2, &["b.txt"]));
    assert_eq!(s.landed(&[1], true, half), Ok(Came::Record(false)));
    for (change, why, at) in [
        (1, crate::halve::Why::Red, 2),
        (2, crate::halve::Why::Inferred, 9),
    ] {
        let out = s.act(Do::Eject { change, why, at });
        assert_eq!(out, Ok(Outcome::Ejected(vec![change])));
    }
    let entries = b.entries();
    let of = |i: usize| (&entries[i]["why"], &entries[i]["attempt"]);
    assert_eq!(of(0), (&json!("red"), &json!("/a/lane-1-2.log")));
    assert_eq!(of(1), (&json!("inferred"), &json!("/a/lane-1-1.log")));
}

// A red that names no unit, such as cargo failing to load the workspace, is never halved. Every change that ran is filed as one
// `integrate` repair a feature, `why` `unnamed`, each is ejected, and the batch is over with its one `owed` line.
// Asserts RED_BATCH_SEARCH.unnamed_red_not_split.
#[test]
fn a_red_in_no_unit_is_one_integrate_repair_a_feature_never_a_halving() {
    let b = bare("lane-sets-unnamed");
    let mut all = hand_ins("ab");
    all.push(hand_in("462", &["T01"], "c"));
    let l = b.lane();
    let mut s = sets(&b, &l, &all);
    let red = Redden {
        n: 3,
        attempt: "/a/lane-1-3.log".to_owned(),
        ..redden(&reds(&[], ""), &files(&["a.txt", "b.txt", "c.txt"]))
    };
    assert_eq!(
        s.landed(&[0, 1, 2], false, Attempt::Red(red)),
        Ok(Came::Over)
    );
    let entry = |r: &str, feature: &str, tasks: &[&str], of: &[HandIn]| {
        let ejected: Vec<&str> = of.iter().map(|h| h.commit.as_str()).collect();
        json!({"repair": r, "feature": feature, "tasks": tasks, "kind": "integrate", "ejected": ejected, "batch": ID,
            "why": "unnamed", "units": [], "attempt": "/a/lane-1-3.log"})
    };
    let entries = [
        entry("r1", "461-x", &["T01", "T02"], &all[..2]),
        entry("r2", "462-y", &["T01"], &all[2..]),
    ];
    assert_eq!(b.entries(), entries);
    s.ended(Fin::Ended {
        landed: Vec::new(),
        waited: Vec::new(),
        runs: 3,
    })
    .unwrap();
    assert_eq!(b.events(), ["eject", "eject", "eject", "landed", "owed"]);
    let lines = b.lines();
    assert!(lines[..3].iter().all(|x| x["why"] == "unnamed"));
    assert_eq!(
        lines[4]["line"],
        "lane: batch lane-1 red at attempt 3 in no unit, so on no change: not halved (499 T48) - 461 T01 T02 filed as repair r1, 462 T01 filed as repair r2 (integrate, unnamed) - make builder-next hands it to a fresh builder: /a/lane-1-3.log"
    );
}

#[test]
fn a_pushed_set_a_rerun_and_an_end_on_no_change_s_files_write_nothing() {
    let b = bare("lane-sets-plain");
    let (l, one) = (b.lane(), hand_ins("a"));
    let mut s = sets(&b, &l, &one);
    for (came, is) in [
        (Attempt::Pushed, Came::Pushed),
        (Attempt::Again, Came::Again),
        (Attempt::Waited, Came::Again),
        (Attempt::Unowned(Some("said".to_owned())), Came::Over),
    ] {
        assert_eq!(s.landed(&[0], false, came), Ok(is));
    }
    assert!(b.lines().is_empty());
    assert_eq!(s.said.as_deref(), Some("said"));
    s.ended(Fin::Waiting).unwrap();
    assert!(b.lines().is_empty());
}

// A fix-up dropped for its own red runs the set again; one asked for a one-pass red leaves the batch waiting.
#[test]
fn a_red_the_fix_up_answers_waits_open_and_the_fix_up_s_own_red_runs_the_set_again() {
    let b = bare("lane-sets-fixup");
    let (l, one) = (b.lane(), hand_ins("a"));
    let mut s = sets(&b, &l, &one);
    s.fix.commit = Some("c0ffee".to_owned());
    let own = Redden {
        own: strings(&["fixed.txt cover-run"]),
        ..red_at(1, &["a.txt"])
    };
    assert_eq!(s.landed(&[0], false, Attempt::Red(own)), Ok(Came::Again));
    assert_eq!(b.events(), ["fixed"]);
    s.fix.waiting = true;
    s.fix.commit = Some("c0ffee".to_owned());
    let own = Redden {
        own: strings(&["fixed.txt cover-run"]),
        ..red_at(2, &["a.txt"])
    };
    assert_eq!(s.landed(&[0], false, Attempt::Red(own)), Ok(Came::Waits));
}

#[test]
fn a_batch_whose_tree_is_not_brought_or_whose_feature_has_no_spec_directory_is_an_error() {
    let b = bare("lane-sets-no-tree");
    let (l, one) = (b.lane(), hand_ins("a"));
    let gone = run_batch(&l, ID, &one).unwrap_err();
    assert!(gone.contains("batch lane-1: builder-tree: "), "{gone}");
    let mut s = sets(&b, &l, &one);
    let unnamed = [hand_in("999", &["T01"], "a")];
    let todo = Do::Land {
        set: vec![0],
        n: 1,
        halving: false,
    };
    s.changes = &unnamed;
    let gone = s.act(todo).unwrap_err();
    assert!(gone.contains("no single feature 999"), "{gone}");
    assert!(b.lines().is_empty());
}
