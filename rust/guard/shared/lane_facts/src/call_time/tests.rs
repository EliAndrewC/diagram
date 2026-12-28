use super::*;
use serde_json::json;

fn stamp(s: u32) -> String {
    format!("2026-12-28T10:{:02}:{:02}.000Z", s / 60, s % 60)
}

fn at(s: u32) -> f64 {
    parse(&stamp(s)).unwrap()
}

// A step's line of the session `a`, from `from` to `to` seconds after ten.
fn line(make: &str, step: &str, (from, to): (u32, u32)) -> Value {
    json!({"ev": "Phase", "make": make, "step": step, "sid": "a", "clone": "/x", "t0": stamp(from), "t1": stamp(to)})
}

fn runs(lines: &[Value]) -> Runs<'_> {
    let spans: Vec<_> = lines.iter().map(|v| (v, span(v).unwrap())).collect();
    Runs::of(&spans)
}

// Each part of the call `v` over `from` to `to`: its command, and its seconds after ten.
fn parts<'v>(runs: &Runs<'_>, v: &'v Value, (from, to): (u32, u32)) -> Vec<(&'v str, f64, f64)> {
    let all = runs.shared(v, (at(from), at(to))).into_iter();
    all.map(|(make, (a, b), _)| (make, a - at(0), b - at(0)))
        .collect()
}

// A call of 80 s that ran make decide for 19 of them was given to it whole (2026-12-28), and a run followed over three calls was three.
// Asserts BUILDER_STEP_WEIGHED.day_told, TARGET_TIME_RATCHETED.steps_walked
#[test]
fn a_call_is_shared_out_by_when_each_of_its_commands_ran() {
    let log = [
        line("decide", "run-start", (10, 11)),
        line("decide", "run-keep", (28, 29)),
        line("builder-done", "commit", (40, 50)),
        line("decide", "run-start", (100, 101)),
        line("decide", "run-keep", (199, 200)),
        // one whose start was not logged tells no time
        line("plan-delta", "run-keep", (60, 61)),
    ];
    let runs = runs(&log);
    let one = json!({"sid": "a", "id": "1", "make": "decide"});
    assert_eq!(parts(&runs, &one, (0, 80)), [("decide", 10.0, 29.0)]);
    // what is left goes to the first command that wrote nothing
    let four = json!({"sid": "a", "id": "2", "make": "decide", "makes": ["decide", "task-add", "builder-done", "plan-delta"]});
    let shared = [
        ("decide", 10.0, 29.0),
        ("builder-done", 40.0, 50.0),
        ("task-add", 0.0, 10.0),
        ("task-add", 29.0, 40.0),
        ("task-add", 50.0, 80.0),
    ];
    assert_eq!(parts(&runs, &four, (0, 80)), shared);
    // another session's runs are none of this call's
    let other = json!({"sid": "b", "id": "3", "make": "decide"});
    assert_eq!(parts(&runs, &other, (0, 80)), [("decide", 0.0, 80.0)]);
    // one run followed over two calls has one name, and the run before it another
    let name = |v, (from, to)| runs.shared(v, (at(from), at(to)))[0].2.clone();
    assert_eq!(name(&one, (100, 150)), name(&one, (150, 200)));
    assert_ne!(name(&one, (0, 80)), name(&one, (100, 150)));
}

// Asserts TARGET_TIME_RATCHETED.steps_walked
#[test]
fn a_run_is_named_by_its_line_or_by_when_it_began() {
    let log = [
        line("builder-checks", "run-start", (10, 11)),
        line("builder-checks", "run-start", (100, 101)),
    ];
    let runs = runs(&log);
    let mut keep = line("builder-checks", "run-keep", (90, 91));
    assert_eq!(runs.run(&keep, at(90)), format!("began {}", at(10)));
    assert_eq!(runs.run(&keep, at(5)), format!("began {}", at(5)));
    keep["run"] = json!(7);
    assert_eq!(runs.run(&keep, at(90)), "7");
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn only_a_builder_s_calls_are_read_and_a_moved_one_stands_to_its_own_end() {
    let call = |sid: &str, id: &str, make: &str| json!({"ev": "PostToolUse", "sid": sid, "id": id, "make": make, "ms": 10_000, "t": stamp(60)});
    let log = [
        call("a", "1", "builder-checks"),
        call("a", "2", "decide"),
        call("b", "3", "decide"),
        json!({"ev": "BgEnd", "id": "2", "t0": stamp(50), "t": stamp(300)}),
        line("decide", "run-start", (0, 1)),
    ];
    let calls = builders_calls(&log).into_iter();
    let read: Vec<_> = calls.map(|(v, stood)| (text(v, "id"), stood)).collect();
    assert_eq!(read, [("1", (at(50), at(60))), ("2", (at(50), at(300)))]);
}

// Asserts BUILDER_STEP_WEIGHED.day_told
#[test]
fn a_record_a_server_and_what_runs_inside_another_step_are_no_steps() {
    let mut carry = line("builder-done", "carry", (0, 1));
    assert!(!no_step(&carry));
    carry["src"] = json!("overlap");
    assert!(no_step(&carry));
    assert!(no_step(&line("builder-checks", "shared-build", (0, 1))));
    assert!(no_step(&line("builder-done", "check:md-size", (0, 1))));
}
