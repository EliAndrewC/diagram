// The steps of a run: which one each second goes to, that they add up to the whole, and which tasks are read.

use karo_gate_core::ci::fixtures::git;
use serde_json::{json, Value};

use super::{cli, middle, shown, span, step_of, steps, STEPS, TASK};

fn call(second: u32, id: &str, name: &str, cmd: &str) -> Value {
    json!({"type": "assistant", "timestamp": format!("2026-12-28T03:00:{second:02}Z"), "message": {"content": [
        {"type": "tool_use", "id": id, "name": name, "input": {"command": cmd}}]}})
}

fn answer(second: u32, id: &str) -> Value {
    json!({"type": "user", "timestamp": format!("2026-12-28T03:00:{second:02}Z"), "message": {"content": [
        {"type": "tool_result", "tool_use_id": id, "content": "ok"}]}})
}

// A run of 50 seconds from 03:00:00, its hand-in's answer two seconds after its end.
fn records() -> Vec<Value> {
    vec![
        json!({"type": "user", "timestamp": "2026-12-28T03:00:04Z", "message": {"content": "BUILDER-BRIEF standalone S1 KIND=fix"}}),
        json!({"type": "summary"}),
        call(5, "a", "Read", ""),
        answer(6, "a"),
        call(10, "b", "Edit", ""),
        answer(11, "b"),
        call(18, "c", "Bash", "timeout 170 make builder-checks"),
        answer(38, "c"),
        json!({"type": "user", "timestamp": "2026-12-28T03:00:39Z", "message": {"content": "a notice"}}),
        call(42, "d", "Bash", "make builder-done T=S1"),
        answer(52, "d"),
    ]
}

// Catches a second counted twice or to the wrong step, and time past the commit on staging counted in.
#[test]
fn every_second_of_a_run_goes_to_one_step() {
    let from = karo_os::iso::parse("2026-12-28T03:00:00Z").unwrap();
    let got = steps(&records(), (from, from + 50.0));
    assert_eq!(got, [5.0, 4.0, 10.0, 2.0, 1.0, 20.0, 0.0, 8.0, 0.0]);
    // a transcript that ends early leaves the rest to the hand-in, so the steps still add up
    let short = steps(&records()[..4], (from, from + 50.0));
    assert_eq!((short[7], short.iter().sum::<f64>()), (44.0, 50.0));
}

// Catches a call booked to another step than the one it is.
#[test]
fn a_call_is_booked_by_what_it_runs() {
    for (name, cmd, step) in [
        ("Bash", "cat > x <<'E'\nE\nmake builder-done T=S1", 7),
        ("Bash", "make rust-test CRATE=x", 5),
        ("Bash", "make decide T=S1", 6),
        ("Agent", "", 6),
        ("Bash", "sed -i s/a/b/ x", 4),
        ("Write", "", 4),
        ("Bash", "make plan-section T=S1", 8),
        ("Bash", "git log", 3),
    ] {
        let got = step_of(&json!({"name": name, "input": {"command": cmd}}));
        assert_eq!(STEPS[got], STEPS[step], "{name} {cmd}");
    }
}

// Catches a task counted from an earlier builder's tree, and one still at work given a time.
#[test]
fn a_run_is_its_last_take_to_its_done() {
    let line = |event: &str, tree: &str, minute: u32| json!({"event": event, "tree": tree, "detail": "standalone S1", "utc": format!("2026-12-28T03:{minute:02}:00Z")});
    let mut log = vec![line("take", "/t/b1", 0), line("take", "/t/b2", 1)];
    assert_eq!(span(&log, "S1"), None);
    log.push(line("done", "/t/b2", 3));
    let (tree, from, to) = span(&log, "S1").unwrap();
    assert_eq!((tree.as_str(), to - from), ("b2", 120.0));
    log.push(line("take", "/t/b3", 4));
    assert_eq!(span(&log, "S1"), None);
}

#[test]
fn the_middle_of_an_even_count_is_the_mean_of_two() {
    assert_eq!((middle(&[9.0, 1.0, 2.0]), middle(&[4.0, 2.0])), (2.0, 3.0));
}

// Catches the standard change's text left behind by the code it names, so that its builders would have to search for it.
#[test]
fn the_standard_change_still_fits_the_code_it_names() {
    assert_eq!(shown(754.0), "754 s");
    let code = include_str!("../standard_change.rs");
    assert!(TASK.contains(
        "`rust/gate/crates/measure_session/src/measure/standard_change.rs`, the function `shown`"
    ));
    assert!(code.contains("fn shown(seconds: f64)"));
}

// Catches a trial left out of the report, one begun before the window counted, and one not finished passed over unsaid.
#[test]
fn the_report_reads_the_trials_and_the_tasks_named() {
    let d = karo_os::tempdir::TempDir::new("standard-change");
    git(&d, &["init", "-q", "-b", "staging"]);
    let home = d.join("specs/closed/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    for (id, field) in [
        ("S1", "trial: standard-change\n"),
        ("S2", ""),
        ("S3", "trial: standard-change\n"),
    ] {
        std::fs::write(
            home.join(format!("{id}.md")),
            format!("---\nid: {id}\n{field}---\n"),
        )
        .unwrap();
    }
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-qm", "filed"]);
    let line = |event: &str, second: u32| {
        json!({"event": event, "tree": "/t/b2", "detail": "standalone S1", "utc": format!("2026-12-28T03:00:{second:02}Z")}).to_string()
    };
    let common = karo_text::layout::common_dir(&d).unwrap();
    std::fs::write(
        common.join("builder-pool.log"),
        [line("take", 0), line("done", 50)].join("\n"),
    )
    .unwrap();
    let at = d.join("projects/-karo--worktrees-b2");
    std::fs::create_dir_all(&at).unwrap();
    let text: Vec<String> = records().iter().map(Value::to_string).collect();
    std::fs::write(at.join("a.jsonl"), text.join("\n")).unwrap();
    let ask = |since: &str, tasks: &str| {
        let root = d.to_string_lossy().into_owned();
        cli(
            &[root, since.to_owned(), tasks.to_owned()],
            &d.join("projects"),
        )
    };
    let said = ask("", "").stdout;
    let found = said.starts_with("1 finished run(s); not finished, or its transcript gone: S3\n");
    assert!(found, "{said}");
    let found = said.contains("| make builder-checks, rust-test | 20 s | 20 s to 20 s | 20 s |");
    assert!(found, "{said}");
    let found = said.contains("| the whole | 50 s |");
    assert!(found, "{said}");
    assert_eq!(
        ask("2026-12-28T04:00:00Z", "S1").stdout,
        "0 finished run(s)\n"
    );
    assert_eq!(ask("yesterday", "").code, 2);
    assert_eq!(cli(&[], &d).code, 2);
    assert_eq!(cli(&["task".to_owned()], &d).stdout, TASK);
}
