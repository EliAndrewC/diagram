// What a task's counts count, and a pool tree's line tied to its holder's run.

use std::collections::HashMap;

use serde_json::{json, Value};

use super::super::{runs, Window};
use super::*;

fn at(hms: &str) -> String {
    format!("2026-11-27T{hms}Z")
}

fn ev(v: &Value) -> Event {
    v.as_object().unwrap().clone()
}

fn phase(step: &str, (t0, t1): (&str, &str), make: &str, task: &str) -> Event {
    ev(
        &json!({"ev": "Phase", "src": "rust", "step": step, "t0": at(t0), "t1": at(t1), "make": make, "sid": "s",
        "task": task, "clone": "/c/pool-a", "crates": ["rust/guard", "rust/gate"], "feature": "451-x"}),
    )
}

// Every compiler invocation a compile, a unit-test run apart from a coverage run, a `make quick` line none; a compile under the
// knob counted as a no-op, the writer's `compiled` taken first.
// Asserts GATE_TIME_ATTRIBUTED.noop_told.
#[test]
fn every_compiler_invocation_is_a_compile_and_a_coverage_run_is_apart() {
    let lines = [
        ("build", ("03:00:00", "03:00:05")),
        ("cover-build", ("03:00:00", "03:00:00.4")),
        ("lint", ("03:00:00", "03:00:02")),
        ("lint", ("03:00:00", "03:00:00.2")),
        ("test", ("03:00:00", "03:00:03")),
        ("cover-run", ("03:00:00", "03:00:01")),
        ("format", ("03:00:00", "03:00:01")),
        ("slot-wait", ("03:00:00", "03:00:01")),
        // a link heal is counted apart, never a compile
        ("link-heal", ("03:00:01", "03:00:04")),
    ];
    let rans: Vec<Ran> = lines
        .iter()
        .filter_map(|(step, span)| {
            let p = phase(step, *span, "rust-test", "T1");
            let (a, b) = (ts(&at(span.0)).unwrap(), ts(&at(span.1)).unwrap());
            kind(&p).map(|k| Ran::of(&p, k, (a, b)))
        })
        .collect();
    let quick = ev(&json!({"ev": "Phase", "src": "quick", "step": "quick"}));
    assert_eq!(kind(&quick), None);
    let c = counts(&rans);
    assert_eq!((c.compile.0, c.worked, c.unit.0, c.cover.0), (4, 2, 1, 1));
    assert!((c.unit.1 - 3.0).abs() < 1e-6 && (c.cover.1 - 1.0).abs() < 1e-6);
    assert!(c.heal.0 == 1 && (c.heal.1 - 3.0).abs() < 1e-6, "{c:?}");
    let r = &rans[0];
    assert_eq!(
        (r.tree.as_str(), r.make.as_str(), r.crates.as_str(), &r.key),
        (
            "pool-a",
            "rust-test",
            "rust/guard rust/gate",
            &("451-x".to_owned(), "T1".to_owned())
        )
    );
    // the writer's word stands over the span: a fast build that compiled, a slow one that did not
    let mut said = phase("build", ("03:00:00", "03:00:00.1"), "rust-test", "");
    said.insert("compiled".into(), json!(2));
    let fast = Ran::of(&said, Kind::Compile, (0.0, 0.1));
    said.insert("compiled".into(), json!(0));
    let slow = Ran::of(&said, Kind::Compile, (0.0, 9.0));
    assert_eq!(
        (fast.worked(), slow.worked(), fast.key.1.as_str()),
        (true, false, "-")
    );
}

fn call(id: &str, by: &str, task: &str, make: &str, (t0, t1): (&str, &str)) -> [Event; 2] {
    let line = |ev_: &str, t: &str| {
        ev(
            &json!({"t": at(t), "sid": "s", "ev": ev_, "tool": "Bash", "id": id, "by": by, "make": make, "task": task}),
        )
    };
    [line("PreToolUse", t0), line("PostToolUse", t1)]
}

// Two builders of one session, each in a `make rust-test`; T2's build line from its pool tree, held for T2, falls inside both runs. It
// goes only to T2's run, though T1's started later, and to no run where T2's does not hold it. A lint (no category) is counted all
// the same.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_pool_trees_line_ties_only_to_its_holders_run() {
    let stream: Vec<Event> = [
        call("t2", "b2", "T2", "rust-test", ("03:00:00", "03:01:00")),
        call("t1", "b1", "T1", "rust-test", ("03:00:10", "03:02:00")),
    ]
    .concat();
    let held = |step: &str, span: (&str, &str)| {
        let mut p = phase(step, span, "rust-test", "T2");
        p.insert("held_for".into(), json!(["T2", "T9"]));
        p
    };
    let aside = [
        held("build", ("03:00:20", "03:00:30")),
        // T2's run ended at 03:01:00: this one T1's run alone holds, and it is not T1's
        held("build", ("03:01:10", "03:01:20")),
        held("lint", ("03:00:40", "03:00:50")),
        // the correctness tier's line is its runner's, no run's, and never loose
        phase("build", ("03:00:20", "03:00:30"), "check-tier", ""),
        // a lane run's line, tagged before the tie, is the lane runner's, no run's, and never loose
        {
            let mut p = held("build", ("03:00:40", "03:00:45"));
            p.insert("lane_run".into(), json!("lane-1 1"));
            p
        },
    ];
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("04:00:00")).unwrap(),
        enqueued: &none,
        goal: "done",
    };
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let by = |id: &str| r.runs.iter().find(|x| x.id == id).unwrap();
    assert_eq!(by("t1").split.spans("compile"), []);
    assert_eq!(by("t2").split.spans("compile").len(), 1);
    assert_eq!(r.loose.0, 1);
    let steps: Vec<&str> = by("t2").split.ran.iter().map(|x| x.step.as_str()).collect();
    assert_eq!(
        (steps, by("t1").split.ran.len()),
        (vec!["build", "lint"], 0)
    );
}

// A launcher's tool build under a holder's slot mark (a test that ran a tree's launcher) writes its `tool-build` line marked `nested`.
// Inside its holder's `test` step it is booked compile and the step's tests only the rest, the two summing to the step's span; tied to
// no run, it is not counted loose, the holder's own line (loose too) holding its seconds.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_nested_tool_build_is_compile_inside_its_holders_step_and_never_loose() {
    let stream: Vec<Event> = call("t1", "b1", "T1", "rust-test", ("03:00:00", "03:02:00")).to_vec();
    let nested = |span: (&str, &str)| {
        let mut p = phase("tool-build", span, "rust-test", "T1");
        p.insert("nested".into(), json!(true));
        p
    };
    let aside = [
        phase("test", ("03:00:10", "03:01:40"), "rust-test", "T1"),
        nested(("03:00:20", "03:01:00")),
        // after the run: its holder's line is loose, and it is not counted again
        phase("test", ("03:05:00", "03:06:00"), "rust-test", "T1"),
        nested(("03:05:10", "03:05:40")),
        // an unmarked tool build tied to no run is loose as ever
        phase("tool-build", ("03:07:00", "03:07:20"), "rust-test", "T1"),
    ];
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("04:00:00")).unwrap(),
        enqueued: &none,
        goal: "done",
    };
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let secs = |col: &str| -> f64 { r.runs[0].split.spans(col).iter().map(|(a, b)| b - a).sum() };
    assert!((secs("compile") - 40.0).abs() < 1e-6, "{}", secs("compile"));
    assert!((secs("tests") - 50.0).abs() < 1e-6, "{}", secs("tests"));
    assert_eq!(r.loose.0, 2);
    assert!((r.loose.1 - 80.0).abs() < 1e-6, "{}", r.loose.1);
}

// Every `slot-wait` line is in the footnote's total; one its run holds, and a scratch hold, are neither loose nor placed.
#[test]
fn a_slot_wait_tied_to_no_run_is_its_task_s() {
    let stream: Vec<Event> = call("t1", "b1", "T1", "rust-test", ("03:00:00", "03:02:00")).to_vec();
    let scratch = {
        let mut p = phase("slot-wait", ("03:06:00", "03:06:10"), "rust-test", "T1");
        p.insert("scratch".into(), json!(true));
        p
    };
    let aside = [
        phase("slot-wait", ("03:00:10", "03:00:20"), "rust-test", "T1"),
        phase("slot-wait", ("03:05:00", "03:05:30"), "rust-test", "T1"),
        scratch,
    ];
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("04:00:00")).unwrap(),
        enqueued: &none,
        goal: "done",
    };
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let s = |hms: &str| ts(&at(hms)).unwrap();
    assert_eq!(r.waits.len(), 3);
    // after the run: its task's, so neither loose nor lost
    let placed: Vec<(f64, f64)> = r.placed.iter().map(|p| p.1).collect();
    assert_eq!(placed, [(s("03:05:00"), s("03:05:30"))]);
    assert_eq!((r.loose.0, r.loose_waits.len()), (0, 0));
}

// A check runs on past the call that asked it, so its slot wait spans two calls and the gap between them. Each call of the check's own
// target holds its own seconds, another target's call none, and the gap is the tree's task's; a wait with no target named is its task's
// whole, a wait of no task, or one ending before it starts, stays loose.
#[test]
fn a_slot_wait_across_calls_is_its_calls_and_its_task_s() {
    let stream: Vec<Event> = [
        call("c1", "b1", "T1", "builder-checks", ("03:00:00", "03:02:50")),
        call("x", "b1", "T1", "guard-log", ("03:02:55", "03:03:05")),
        call("c2", "b1", "T1", "builder-checks", ("03:03:10", "03:06:00")),
        // another holder's call of the same target, beside them
        call("o", "b2", "T9", "builder-checks", ("03:00:00", "03:06:00")),
    ]
    .concat();
    let wait = |span, make: &str, task: &str, held: &[&str]| {
        let mut p = phase("slot-wait", span, make, task);
        p.insert("feature".into(), json!("494-x"));
        if !held.is_empty() {
            p.insert("held_for".into(), json!(held));
        }
        p
    };
    let aside = [
        wait(("03:02:00", "03:04:00"), "builder-checks", "T1", &["T1"]),
        // side by side with it: the calls' seconds are unioned
        wait(("03:02:30", "03:03:30"), "builder-checks", "T1", &["T1"]),
        wait(("03:05:00", "03:06:30"), "", "T2", &[]),
        wait(("03:05:50", "03:06:20"), "land", "", &[]),
        wait(("03:07:00", "03:06:50"), "land", "T1", &[]),
    ];
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("04:00:00")).unwrap(),
        enqueued: &none,
        goal: "done",
    };
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let s = |hms: &str| ts(&at(hms)).unwrap();
    let waited = |id: &str| {
        let run = r.runs.iter().find(|x| x.id == id).unwrap();
        run.split.spans(SLOT_WAIT).to_vec()
    };
    assert_eq!(waited("c1"), [(s("03:02:00"), s("03:02:50"))]);
    assert_eq!(waited("c2"), [(s("03:03:10"), s("03:04:00"))]);
    assert_eq!((waited("x"), waited("o")), (vec![], vec![]));
    let key = |t: &str| ("494-x".to_owned(), t.to_owned());
    let gap = (key("T1"), (s("03:02:50"), s("03:03:10")));
    let whole = (key("T2"), (s("03:05:00"), s("03:06:30")));
    assert_eq!(r.placed, [gap.clone(), gap, whole]);
    assert_eq!((r.loose.0, r.loose_waits.len()), (2, 2));
    // `make where-time`'s rows hold it too
    let rows = super::super::by_task(&r);
    let two = &rows.iter().find(|(t, _)| t == "T2").unwrap().1;
    let secs: f64 = two
        .items()
        .iter()
        .filter(|(c, _)| *c == SLOT_WAIT)
        .map(|(_, v)| *v)
        .sum();
    assert!((secs - 90.0).abs() < 1e-6, "{secs}");
}

// A line weighs only the runs of its session near its own time, since one session can hold most of a long window's runs. Here 100 runs of
// one session an hour apart, a build line in each: every line is tied to its own run, and one whose `t1` is before its `t0` to the run
// whose span it meets, with at most a few runs weighed a line, not the 100.
#[test]
fn a_line_weighs_only_the_runs_near_it() {
    let when = |i: usize, ms: &str| format!("2026-12-{:02}T{:02}:{ms}Z", 1 + i / 24, i % 24);
    let line = |i: usize, ev_: &str, ms: &str| {
        ev(
            &json!({"t": when(i, ms), "sid": "s", "ev": ev_, "tool": "Bash", "id": format!("r{i}"), "by": "b", "make": "rust-test",
            "task": "T1"}),
        )
    };
    let stream: Vec<Event> = (0..100)
        .flat_map(|i| {
            [
                line(i, "PreToolUse", "00:00"),
                line(i, "PostToolUse", "01:00"),
            ]
        })
        .collect();
    let build = |i: usize, (a, b): (&str, &str)| {
        ev(
            &json!({"ev": "Phase", "src": "rust", "step": "build", "t0": when(i, a), "t1": when(i, b), "make": "rust-test",
            "sid": "s", "task": "T1", "clone": "/c/pool-a"}),
        )
    };
    let mut aside: Vec<Event> = (0..100).map(|i| build(i, ("00:10", "00:20"))).collect();
    // t1 before t0: the run it meets holds it
    aside.push(build(50, ("00:30", "00:20")));
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts("2026-12-06T00:00:00Z").unwrap(),
        enqueued: &none,
        goal: "done",
    };
    WEIGHED.set(0);
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let tied: Vec<usize> = r.runs.iter().map(|x| x.split.ran.len()).collect();
    assert_eq!(
        (tied.iter().sum::<usize>(), tied[50], r.loose.0),
        (101, 2, 0)
    );
    assert!(tied.iter().all(|n| *n >= 1), "{tied:?}");
    let (weighed, lines) = (WEIGHED.get(), aside.len());
    assert!(weighed <= 3 * lines, "{weighed} weighed for {lines}");
}

// A build's line opens before its wait for a slot ends, so its seconds are its span less the waits its own check wrote inside it: two
// that overlap taken once, and none of another check's of the same tree, another tree's, or a scratch hold's. A build that said nothing
// of what it compiled and only waited is no compile that did work.
#[test]
fn a_builds_seconds_are_less_its_own_checks_slot_waits() {
    let stream: Vec<Event> = call("t1", "b1", "T1", "rust-test", ("03:00:00", "03:20:00")).to_vec();
    let by = |step: &str, span, run: u64, tree: &str| {
        let mut p = phase(step, span, "rust-test", "T1");
        p.insert("run".into(), json!(run));
        p.insert("clone".into(), json!(tree));
        p
    };
    let mut scratch = by("slot-wait", ("03:05:00", "03:06:00"), 7, "/c/pool-a");
    scratch.insert("scratch".into(), json!(true));
    let aside = [
        by("build", ("03:01:00", "03:08:00"), 7, "/c/pool-a"),
        by("slot-wait", ("03:01:00", "03:02:00"), 7, "/c/pool-a"),
        by("slot-wait", ("03:01:30", "03:02:30"), 7, "/c/pool-a"),
        by("slot-wait", ("03:03:00", "03:04:00"), 8, "/c/pool-a"),
        by("slot-wait", ("03:03:00", "03:04:00"), 7, "/c/pool-b"),
        scratch,
        by("build", ("03:10:00", "03:11:00"), 9, "/c/pool-a"),
        by("slot-wait", ("03:10:00", "03:10:59.5"), 9, "/c/pool-a"),
    ];
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("04:00:00")).unwrap(),
        enqueued: &none,
        goal: "done",
    };
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let rans = &r.runs[0].split.ran;
    let secs: Vec<f64> = rans.iter().map(Ran::secs).collect();
    let near = |x: f64, want: f64| (x - want).abs() < 1e-3;
    assert!(near(secs[0], 330.0) && near(secs[1], 0.5), "{secs:?}");
    let c = counts(rans);
    assert_eq!((c.compile.0, c.worked), (2, 1));
    assert!((c.compile.1 - 330.5).abs() < 1e-3, "{c:?}");
}

// A build that outlasts its call is its calls' too: each call holds its own seconds of it, less the wait inside, the gap between them is
// no compile, and the build is counted once, under its first call. One whose check no call of the session asked stays loose.
#[test]
fn a_build_across_calls_is_compile_in_each_of_them_less_its_wait() {
    let stream: Vec<Event> = [
        call("c1", "b1", "T1", "builder-checks", ("03:00:00", "03:02:50")),
        call("c2", "b1", "T1", "builder-checks", ("03:03:10", "03:06:00")),
        call("o", "b2", "T9", "builder-checks", ("03:00:00", "03:06:00")),
    ]
    .concat();
    let line = |step: &str, span, make: &str| {
        let mut p = phase(step, span, make, "T1");
        p.insert("held_for".into(), json!(["T1"]));
        p.insert("run".into(), json!(7));
        p
    };
    let aside = [
        line("build", ("03:01:00", "03:05:00"), "builder-checks"),
        line("slot-wait", ("03:01:00", "03:03:30"), "builder-checks"),
        line("build", ("03:01:00", "03:05:00"), "crate-checks"),
    ];
    let (none, no_stops) = (HashMap::new(), HashMap::new());
    let w = Window {
        stopped: &no_stops,
        queued: &HashMap::new(),
        end: ts(&at("04:00:00")).unwrap(),
        enqueued: &none,
        goal: "done",
    };
    let r = runs(&stream, &aside, &[], &w).unwrap();
    let s = |hms: &str| ts(&at(hms)).unwrap();
    let split = |id: &str| &r.runs.iter().find(|x| x.id == id).unwrap().split;
    let whole = |id: &str| split(id).parts.clone();
    assert_eq!(
        whole("c1"),
        [(SLOT_WAIT, vec![(s("03:01:00"), s("03:02:50"))])]
    );
    let second = [
        (SLOT_WAIT, vec![(s("03:03:10"), s("03:03:30"))]),
        ("compile", vec![(s("03:03:30"), s("03:05:00"))]),
    ];
    assert_eq!(whole("c2"), second);
    assert_eq!(whole("o"), []);
    let counted: Vec<f64> = split("c1").ran.iter().map(Ran::secs).collect();
    let one = counted.len() == 1 && (counted[0] - 90.0).abs() < 1e-3;
    assert!(one, "{counted:?}");
    assert!(split("c2").ran.is_empty());
    assert_eq!(r.loose.0, 1);
}
