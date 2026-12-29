// `make pool-count` over a small pool log: the takes against the count, the hold past a hand-in, the time-weighted trees held and the
// rule's deferrals, each figure worked by hand below.

use super::{cli, report};
use karo_check_rounds::checks::arbiter::epoch_iso;

// The window 10:00Z to 12:00Z on 2026-12-01, the count 1 from 09:00Z.
//
// - a: an ordinary take 10:00, done 10:30, released 10:31 (held 60 s past its hand-in), alone - under the count.
// - b: a measurement take 10:10 beside a - at the count; released 10:40.
// - c: a repair take 10:20 beside a and b, released 10:50 - left out, as the count does not bound it.
// - d: a take at 10:35 on a's tree again (`SCHED_OK`), beside b, released 11:00; e: a take with no brief at 11:30 alone,
//   still held at the window's end; and one line with no time, one not JSON, both skipped.
const LOG: &str = r#"{"utc":"2026-12-01T09:00:00Z","event":"adopt","tree":"/t/z","detail":"1 T0","builders":1}
{"utc":"2026-12-01T10:00:00Z","event":"brief","tree":"/t/a","detail":"1 T1","kind":"fix"}
{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:10:00Z","event":"brief","tree":"/t/b","detail":"1 T2","kind":"measurement"}
{"utc":"2026-12-01T10:10:00Z","event":"take","tree":"/t/b","detail":"1 T2","builders":1}
{"utc":"2026-12-01T10:20:00Z","event":"brief","tree":"/t/c","detail":"1 T3","kind":"fix","repair":"r1"}
{"utc":"2026-12-01T10:20:00Z","event":"take","tree":"/t/c","detail":"1 T3","builders":1}
{"utc":"2026-12-01T10:30:00Z","event":"done","tree":"/t/a","detail":"1 T1"}
{"utc":"2026-12-01T10:30:00Z","event":"done","tree":"/t/q","detail":"1 T9"}
{"utc":"2026-12-01T10:31:00Z","event":"release","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:32:00Z","event":"release","tree":"/t/q","detail":"1 T9"}
{"utc":"2026-12-01T10:35:00Z","event":"brief","tree":"/t/a","detail":"1 T4","kind":"fix","sched_ok":"the pick waits"}
{"utc":"2026-12-01T10:35:00Z","event":"take","tree":"/t/a","detail":"1 T4","builders":1}
{"utc":"2026-12-01T10:40:00Z","event":"release","tree":"/t/b","detail":"1 T2"}
{"utc":"2026-12-01T10:50:00Z","event":"release","tree":"/t/c","detail":"1 T3"}
{"utc":"2026-12-01T11:00:00Z","event":"release","tree":"/t/a","detail":"1 T4"}
{"utc":"2026-12-01T11:30:00Z","event":"take","tree":"/t/e","detail":"1 T5"}
{"event":"take","tree":"/t/f","detail":"1 T6"}
not json
"#;

fn window() -> (f64, f64) {
    (
        epoch_iso("2026-12-01T10:00:00Z"),
        epoch_iso("2026-12-01T12:00:00Z"),
    )
}

// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn the_takes_are_counted_against_the_count_each_read() {
    let out = report(LOG, window());
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[0],
        "takes 2026-12-01T10:00:00Z..2026-12-01T12:00:00Z: 5"
    );
    assert_eq!(
        lines[1],
        "left out, as the count does not bound them: light builders' trees 0, repair and fix-up builders' trees 1"
    );
    // b and d found a tree held at the count of 1; a and e found none
    assert_eq!(
        lines[2],
        "the other takes with the trees already held at or past the count the handout read: 2 (50%)"
    );
    assert!(out.contains("  measurement       1 of its 1\n"), "{out}");
    assert!(!out.contains("  repair/fix-up "), "{out}");
    assert!(out.contains("  SCHED_OK          1 of its 1\n"), "{out}");
    assert!(out.contains("  by the count read: {1: 2}\n"), "{out}");
    // a's hand-in at 10:30, its release at 10:31; q's done line had no take before it
    assert!(out.contains("a tree held past its hand-in (done line to release): 1 hand-ins, max 60 s, over 60 s: 0\n"), "{out}");
}

// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn the_trees_held_are_weighted_actual_and_under_the_rule() {
    let out = report(LOG, window());
    // actual, c left out: a 31 minutes, b 30, d 25, e 30 = 116 / 120 = 0.967 tree-minutes a minute.
    // under the rule: a 10:00-10:31; b, a hold of 30 min, waits for a's release, 10:31 to 11:01 (waited 21 min); d, a hold of 25 min,
    // waits for b's end, 11:01 to 11:26 (waited 26 min); e at 11:30 finds none held. The same 116 minutes, later.
    assert!(out.contains("      1    2.0    0.97    0.97\n"), "{out}");
    let all = "  all         actual 0.97, under the rule 0.97\n";
    assert!(out.contains(all), "{out}");
    assert!(out.contains("deferred takes: 2, wait median 23.5 min, mean 23.5 min, max 26 min; never started by the window end: 0\n"), "{out}");
}

#[test]
fn an_empty_log_says_none_and_the_door_says_how_to_use_it() {
    let out = report("", window());
    assert_eq!(out, "takes 2026-12-01T10:00:00Z..2026-12-01T12:00:00Z: 0\nleft out, as the count does not bound them: light builders' trees 0, repair and fix-up builders' trees 0\n  by the count read: {}\na tree held past its hand-in (done line to release): 0 hand-ins, max 0 s, over 60 s: 0\ntrees held, time-weighted, by the count in force (the count the last pool line read):\n  count  hours   actual  under the rule\n");
    let ask = |words: &[&str]| {
        cli(
            &words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            window().1,
        )
    };
    assert_eq!(ask(&["--nope"]).code, 2);
    assert_eq!(ask(&["--log", "/no/such/log"]).code, 2);
    assert_eq!(ask(&["--log", "x", "--since", "not a stamp"]).code, 2);
    assert_eq!(
        ask(&[
            "--log",
            "x",
            "--since",
            "2026-12-02T00:00:00Z",
            "--until",
            "2026-12-01T00:00:00Z"
        ])
        .code,
        2
    );
    let dir = karo_os::tempdir::TempDir::new("pool-count");
    let log = dir.path().join("builder-pool.log");
    std::fs::write(&log, LOG).unwrap();
    let path = log.display().to_string();
    let said = ask(&["--log", &path]);
    assert_eq!(said.code, 0);
    assert_eq!(
        said.stdout,
        report(LOG, (window().1 - 2.0 * 86_400.0, window().1))
    );
    let given = ask(&[
        "--log",
        &path,
        "--since",
        "2026-12-01T10:00:00Z",
        "--until",
        "2026-12-01T12:00:00Z",
    ]);
    assert_eq!(given.stdout, report(LOG, window()));
}

// A take with no count read yet waits on nothing, and a count of 0 bounds nothing either.
#[test]
fn a_take_with_no_count_is_unbounded() {
    let log = r#"{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/a","detail":"1 T1"}
{"utc":"2026-12-01T10:05:00Z","event":"take","tree":"/t/b","detail":"1 T2","builders":0}
{"utc":"2026-12-01T10:10:00Z","event":"release","tree":"/t/a","detail":"1 T1"}
{"utc":"2026-12-01T10:15:00Z","event":"release","tree":"/t/b","detail":"1 T2"}
"#;
    let out = report(log, window());
    let takes = "takes 2026-12-01T10:00:00Z..2026-12-01T12:00:00Z: 2\n";
    assert!(out.contains(takes), "{out}");
    assert!(!out.contains("deferred takes"), "{out}");
}

// Two takes of one class past the count are counted together, the class's line saying 2 of its 2.
#[test]
fn two_takes_of_one_class_past_the_count_share_its_line() {
    let log = r#"{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:05:00Z","event":"take","tree":"/t/b","detail":"1 T2","builders":1}
{"utc":"2026-12-01T10:06:00Z","event":"take","tree":"/t/c","detail":"1 T3","builders":1}
"#;
    let out = report(log, window());
    assert!(out.contains("  no brief          2 of its 3\n"), "{out}");
    assert!(out.contains("  by the count read: {1: 2}\n"), "{out}");
}

// Red if a freed tree put back read as free: a `rehold` is a hold of its own, and a later take finds its tree held.
#[test]
fn a_tree_put_back_is_held_again() {
    let log = r#"{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:05:00Z","event":"release","tree":"/t/a","detail":"1 T1"}
{"utc":"2026-12-01T10:06:00Z","event":"rehold","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:07:00Z","event":"take","tree":"/t/b","detail":"1 T2","builders":1}
"#;
    let out = report(log, window());
    assert!(out.contains("  no brief          1 of its 3\n"), "{out}");
}

// Red if a tree the count does not bound is counted: with a light builder's tree and a repair's held, an ordinary take at a count of 1
// finds no tree held, and the hours are its own alone. The repair's brief follows its take, as the handout writes them.
// Asserts MEASURED_MAX_BUILDERS.light_counted_apart.
// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn light_and_repair_builders_trees_are_left_out_of_the_count() {
    let log = r#"{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/light2","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:00:00Z","event":"brief","tree":"/t/light2","detail":"1 T1","kind":"fix","sched_ok":"light"}
{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/b1","detail":"main r7","builders":1}
{"utc":"2026-12-01T10:00:00Z","event":"brief","tree":"/t/b1","detail":"main r7","kind":"fixup","repair":"r7","runner":true}
{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/b2","detail":"1 T2","builders":1}
"#;
    let out = report(log, window());
    let left = "Z: 3\nleft out, as the count does not bound them: light builders' trees 1, repair and fix-up builders' trees 1\nthe other takes with the trees already held at or past the count the handout read: 0 (0%)\n";
    assert!(out.contains(left), "{out}");
    let all = "  all         actual 1.00, under the rule 1.00\n";
    assert!(out.contains(all), "{out}");
    assert!(!out.contains("deferred takes"), "{out}");
}

// Red if a task's later repair in the same tree left its first, ordinary hold out of the count as well: b finds a's first hold there.
// Asserts MEASURED_MAX_BUILDERS.repair_tree_uncounted.
#[test]
fn a_repair_s_brief_marks_its_own_hold_alone() {
    let log = r#"{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:00:00Z","event":"brief","tree":"/t/a","detail":"1 T1","kind":"fix"}
{"utc":"2026-12-01T10:05:00Z","event":"take","tree":"/t/b","detail":"1 T2","builders":1}
{"utc":"2026-12-01T10:10:00Z","event":"release","tree":"/t/a","detail":"1 T1"}
{"utc":"2026-12-01T10:20:00Z","event":"take","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T10:20:00Z","event":"brief","tree":"/t/a","detail":"1 T1","kind":"fix","repair":"r1"}
"#;
    let out = report(log, window());
    assert!(out.contains("repair and fix-up builders' trees 1\nthe other takes with the trees already held at or past the count the handout read: 1 (50%)\n"), "{out}");
}

// Red if a stretch with no take or release were booked whole to the count at its start: one hold of two hours, the count raised halfway.
#[test]
fn the_hours_are_split_where_the_count_changes() {
    let log = r#"{"utc":"2026-12-01T10:00:00Z","event":"take","tree":"/t/a","detail":"1 T1","builders":1}
{"utc":"2026-12-01T11:00:00Z","event":"take","tree":"/t/light1","detail":"1 T2","builders":2}
"#;
    let out = report(log, window());
    let rows = "      1    1.0    1.00    1.00\n      2    1.0    1.00    1.00\n";
    assert!(out.contains(rows), "{out}");
}
