// A slow run's flag: raised, said again, answered, marked and counted, on lines as the watchdog's log holds them.

use serde_json::{json, Value};

use super::*;

// A wake at `t` whose finding is of `kind` and flags `run`.
fn wake(t: f64, kind: &str, run: &str, one_off: bool) -> Value {
    json!({"event": "wake", "t": t, "found": [{"kind": "lane-owed", "evidence": {}},
        {"kind": kind, "evidence": {"flag": run, "one_off": one_off}}]})
}

fn twice() -> Count {
    Count {
        again: 77,
        again_s: 453.0,
        builds: vec![("rust/gate".to_owned(), 77, 453.0)],
        ..Count::default()
    }
}

fn words(pairs: &[(&str, &str)]) -> Words {
    let get = |k: &str| {
        let found = pairs.iter().find(|(n, _)| *n == k);
        found.map(|(_, v)| (*v).to_owned())
    };
    Words {
        cause: get("cause"),
        why: get("why"),
        task: get("task"),
        no_task: get("no_task"),
        mark: get("mark"),
    }
}

const WHY: (&str, &str) = ("why", "one crate turned a feature on");

// Catches a flag let drop with no answer, or said at every check: said again each ten minutes from its last wake until it is answered, and
// one said as a one-off never.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn an_open_flag_is_said_again_until_it_is_answered() {
    let mut log = vec![
        wake(1000.0, "compiled-twice", "check-1", false),
        wake(1000.0, "slow-run", "check-2", true),
    ];
    assert_eq!(found(&log, 1599.0), []);
    let again = found(&log, 1600.0);
    assert_eq!((again.len(), again[0].kind), (1, OPEN));
    let want = "the flag of check-1, raised 1970-01-01T00:16:40Z, has no answer - make slow-run RUN=check-1";
    assert!(again[0].line.contains(want), "{}", again[0].line);
    log.push(wake(1600.0, OPEN, "check-1", false));
    assert_eq!(found(&log, 2100.0), []);
    assert_eq!(found(&log, 2200.0).len(), 1);
    let w = words(&[("cause", "compiled-twice"), WHY, ("task", "S1628")]);
    log.push(line(&log, "check-1", &w, &twice(), 2300.0).unwrap());
    log.push(json!({"event": ANSWER, "flag": "check-9", "t": 1.0}));
    assert_eq!(found(&log, 9000.0), []);
    let f = of(&log, "check-1").unwrap();
    assert_eq!((f.raised, f.said), (1000.0, 1600.0));
    assert_eq!(f.answer.unwrap()["task"], "S1628");
}

// A slow run is flagged once; again an hour after its answer, or an hour after it was said as a one-off that it no longer is.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn a_run_is_flagged_anew_only_an_hour_after_its_answer() {
    let may = |log: &[Value], now: f64, one_off: bool| may(log, "c", now, 3600.0, one_off);
    let mut log = vec![wake(100.0, "slow-run", "c", false)];
    assert!(may(&[], 0.0, false) && !may(&log, 9000.0, false));
    log.push(json!({"event": ANSWER, "flag": "c", "t": 200.0}));
    assert!(!may(&log, 3799.0, false) && may(&log, 3800.0, false));
    // raised anew, it is open again
    log.push(wake(3800.0, "slow-run", "c", false));
    assert!(!may(&log, 9000.0, false));
    let one = [wake(100.0, "slow-run", "c", true)];
    assert!(!may(&one, 9000.0, true) && may(&one, 3700.0, false) && !may(&one, 3699.0, false));
}

// Catches the answer check-4027 was given: "a big change" is refused while the count shows a crate compiled twice, and taken where none was.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn a_big_change_is_refused_while_a_crate_was_compiled_twice() {
    let log = [wake(1.0, "compiled-twice", "c", false)];
    let big = words(&[
        ("cause", "big-change"),
        WHY,
        ("no_task", "a base library moved once"),
    ]);
    let no = line(&log, "c", &big, &twice(), 9.0).unwrap_err();
    let want = "not a big change alone - 77 crate(s) were compiled twice, 7.5 minutes: rust/gate (77 crate(s), 7.5 min)";
    assert!(no.contains(want), "{no}");
    let ok = line(&log, "c", &big, &Count::default(), 9.0).unwrap();
    assert_eq!(
        (&ok["event"], &ok["cause"]),
        (&json!(ANSWER), &json!("big-change"))
    );
    assert_eq!(ok["no_task"], "a base library moved once");
    let mixed = words(&[("cause", "mixed"), WHY, ("task", "F530.T12")]);
    assert_eq!(line(&log, "c", &mixed, &twice(), 9.0).unwrap()["twice"], 77);
}

// Every other refusal, each naming what to give.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn an_answer_or_a_mark_that_lacks_a_word_is_refused_with_the_word() {
    let log = [wake(1.0, "slow-run", "c", false)];
    let task = ("task", "S1628");
    for (run, w, want) in [
        ("c", vec![("cause", "waited")], "WHY= says"),
        (
            "c",
            vec![("cause", "slow"), WHY],
            "CAUSE= is one of compiled-twice",
        ),
        ("c", vec![WHY], "CAUSE= is one of"),
        (
            "d",
            vec![("cause", "waited"), WHY, task],
            "no flag was raised for d",
        ),
        ("c", vec![("cause", "waited"), WHY], "TASK=<the task"),
        (
            "c",
            vec![("cause", "waited"), WHY, ("no_task", "no")],
            "TASK=<the task",
        ),
        (
            "c",
            vec![("cause", "waited"), WHY, ("task", "1628")],
            "TASK=1628 is no task's id",
        ),
        (
            "c",
            vec![("cause", "waited"), WHY, ("task", "F5.x")],
            "is no task's id",
        ),
        ("c", vec![("mark", "wrong"), WHY], "MARK=wrong is none of"),
        (
            "d",
            vec![("mark", "right"), WHY],
            "can only be marked MARK=miss",
        ),
    ] {
        let no = line(&log, run, &words(&w), &twice(), 9.0).unwrap_err();
        assert!(no.starts_with("slow-run: ") && no.contains(want), "{no}");
    }
}

// The marks counted, a run's last one alone; a miss needs no flag. At the tenth flag the counts are said to be due, once.
// Asserts COORDINATOR_KEPT_AWAKE.slow_run_answered.
#[test]
fn the_marks_are_counted_and_due_at_the_tenth_flag() {
    let mut log: Vec<Value> = (0..9)
        .map(|i| wake(1.0, "slow-run", &format!("c{i}"), true))
        .collect();
    for (run, mark) in [
        ("c0", "right"),
        ("c0", "false-alarm"),
        ("c1", "right"),
        ("x", "miss"),
    ] {
        let w = words(&[("mark", mark), WHY]);
        log.push(line(&log, run, &w, &Count::default(), 9.0).unwrap());
    }
    let nine =
        "9 flag(s), 9 with no answer; 1 marked right, 1 false alarm(s), 7 not marked; 1 miss(es)";
    assert_eq!(tally(&log), nine);
    assert_eq!(found(&log, 2.0), []);
    log.push(wake(1.0, "slow-run", "c9", true));
    let due = found(&log, 2.0);
    assert_eq!((due.len(), due[0].kind), (1, READ));
    assert!(due[0].line.contains("10 runs have been flagged"));
    log.push(
        json!({"event": "wake", "t": 2.0, "found": [{"kind": READ, "evidence": {"flags": 10}}]}),
    );
    assert_eq!(found(&log, 3.0), []);
}
