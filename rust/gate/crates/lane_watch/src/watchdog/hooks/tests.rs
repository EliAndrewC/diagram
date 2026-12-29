// A slow hook is a finding where its slow runs are a real share of its runs, or take long together, and lie outside every stall; and once.

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::{stamp, Finding};
use super::{found, log_dir, named, stall, tally, Places, KIND, OUTSIDE, QUIET_S, SLOW_S};

const T: f64 = 1_798_200_000.0;

// A guard's row, of the session `dee7e504` in the tree `/d`.
fn row(at: f64, event: &str, guard: &str, secs: f64) -> String {
    row_of((at, event, ""), guard, secs, "dee7e504-e8dc")
}

fn row_of((at, event, tool): (f64, &str, &str), guard: &str, secs: f64, session: &str) -> String {
    format!(
        "{}\t{event}\t{guard}\t{secs:.3}\t{session}\t/d\t{tool}\n",
        stamp(at)
    )
}

// `n` calls of `event` and `tool` at `at`, as the event logs hold them, beside lines that are no call.
fn calls(d: &TempDir, n: usize, at: f64, (event, tool): (&str, &str)) {
    let dir = d.join("events");
    std::fs::create_dir_all(&dir).unwrap();
    let one = json!({"t": stamp(at), "sid": "s", "ev": event, "tool": tool}).to_string() + "\n";
    let noise = format!("torn\n{{\"t\":\"{}\"}}\n", stamp(at));
    let text = std::fs::read_to_string(dir.join("f.jsonl")).unwrap_or_default();
    std::fs::write(dir.join("f.jsonl"), text + &noise + &one.repeat(n)).unwrap();
}

// The memory sampler's samples: when, the host's disk pressure and the container's memory pressure.
fn samples(d: &TempDir, all: &[(f64, f64, f64)]) {
    let file = d.join(karo_gate_memory::memuse::SAMPLES);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let one = |(at, disk, memory): &(f64, f64, f64)| {
        let host = json!({"io_full": [disk, 1.0, 1.0]});
        let own = json!({"io_full": [1.0, 1.0, 1.0], "mem_full": [memory, 0.0, 0.0]});
        json!({"utc": stamp(*at), "host": host, "own": own, "load1": 31.5, "held": ["standalone S9"]})
            .to_string()
            + "\n"
    };
    let text: String = all.iter().map(one).collect();
    std::fs::write(file, text + "torn\n").unwrap();
}

// The finding at `now` over the `rows` and the transcript's `lines`.
fn check(d: &TempDir, rows: &str, lines: &[Value], now: f64) -> Option<Finding> {
    std::fs::create_dir_all(d.join("karo-lane")).unwrap();
    std::fs::write(d.join("stop-timing.tsv"), rows).unwrap();
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(d.join("t.jsonl"), text).unwrap();
    let transcript = d.join("t.jsonl");
    let p = Places {
        common: d,
        events: &d.join("events"),
        log: d,
        transcript: Some(&transcript),
    };
    found(&p, now, SLOW_S)
}

// The finding's line, "" for none, and the session woken with it.
fn ask(d: &TempDir, rows: &str, lines: &[Value], now: f64) -> String {
    let Some(f) = check(d, rows, lines, now) else {
        return String::new();
    };
    let said = [json!({"kind": f.kind, "line": f.line, "evidence": f.evidence})];
    super::super::record(d, &json!({"event": "wake", "t": now, "found": said})).unwrap();
    assert_eq!(f.kind, KIND);
    f.line
}

// The stalls recorded in `d`.
fn stalls(d: &TempDir) -> Vec<Value> {
    let text = std::fs::read_to_string(d.join("karo-lane/stalls.jsonl")).unwrap_or_default();
    let read = |l: &str| serde_json::from_str(l).unwrap();
    text.lines().map(read).collect()
}

// A hook is said at its third slow run where those are a twentieth of its runs, with its slowest step, and not again while the cause lasts.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_slow_hook_is_said_once_with_its_slowest_step() {
    let d = TempDir::new("watchdog-hooks");
    let prompt = |at: f64, secs: f64| {
        row(at, "UserPromptSubmit", "escalation-hooks", secs)
            + &row(at, "UserPromptSubmit", "escalation-hooks/owed", secs - 0.5)
            + &row(at, "UserPromptSubmit", "event-log-hooks", 0.1)
            + &row(at, "UserPromptSubmit", "(all)", secs + 0.1)
    };
    calls(&d, 60, T, ("UserPromptSubmit", ""));
    // a run at the bound, lines that do not read, and one before the hour that a check reads
    let mut rows = prompt(T - 4000.0, 90.0) + "torn\n" + &row(T, "Stop", "(all)", SLOW_S);
    rows += "a\tb\tc\tx\te\n";
    rows += &(prompt(T + 10.0, 9.8) + &prompt(T + 11.0, 9.7));
    assert_eq!(ask(&d, &rows, &[], T + 30.0), "");
    rows += &prompt(T + 40.0, 9.5);
    // the third has only just ended: the sample after it may not be there yet
    assert_eq!(ask(&d, &rows, &[], T + 50.0), "");
    let line = ask(&d, &rows, &[], T + 60.0);
    let want = "watchdog: hook(s) past 3 s - UserPromptSubmit escalation-hooks/owed is slow in 3 of 60 run(s) of the last day, none of them in a stall of the machine: 9.9 s at the longest (session dee7e504, ";
    assert!(line.starts_with(want), "{line}");
    assert!(!line.contains("more"), "{line}");
    rows += &prompt(T + 70.0, 40.0);
    assert_eq!(ask(&d, &rows, &[], T + 90.0), "");
    // a day later the cause still stands; a day without it, and it has come back
    let next = T + 60.0 + QUIET_S;
    rows += &prompt(next, 40.0);
    assert_eq!(ask(&d, &rows, &[], next + 20.0), "");
    let back = next + QUIET_S + 10.0;
    rows += &prompt(back, 40.0);
    let line = ask(&d, &rows, &[], back + 20.0);
    let good = line.contains("slow in 1 run(s)") && line.contains("40.1 s");
    assert!(good, "{line}");
}

// Catches the count of 2026-12-26: slow runs of a hook that runs all day add up to any number of seconds, and are no share of its runs. A hook
// of the same event and another tool has its own runs, and one whose runs nobody counted is not said.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_hook_that_runs_often_is_not_said_for_a_few_slow_runs() {
    let d = TempDir::new("watchdog-hooks-share");
    calls(&d, 81, T, ("PreToolUse", "Bash"));
    calls(&d, 40, T, ("PreToolUse", "Agent"));
    let slow = |tool: &str, guard: &str| -> String {
        let one = |i: u32| row_of((T + f64::from(i), "PreToolUse", tool), guard, 9.0, "s");
        (0..4).map(one).collect()
    };
    let rows = slow("Bash", "event-log-hooks") + &slow("", "old-hooks");
    assert_eq!(ask(&d, &rows, &[], T + 30.0), "");
    let rows = slow("Agent", "check-bundle-hooks");
    let d = TempDir::new("watchdog-hooks-share-agent");
    calls(&d, 40, T, ("PreToolUse", "Agent"));
    let line = ask(&d, &rows, &[], T + 30.0);
    let want = "PreToolUse of Agent check-bundle-hooks is slow in 4 of 40 run(s)";
    assert!(line.contains(want), "{line}");
}

// The three wakes with nothing to do, as the rows and the samples beside them stood: each hook slow in a stall of the disk. None is said, and
// each stall is recorded with its hooks and what the disk was doing.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
// Asserts STOP_HOOKS_TIME_BUDGET.stall_recorded.
#[test]
fn a_run_slow_in_a_stall_of_the_disk_is_the_stall_s_and_not_the_hook_s() {
    let d = TempDir::new("watchdog-hooks-stall");
    let bash = |at: f64, guard: &str, secs: f64, sid: &str| {
        row_of((at, "PreToolUse", "Bash"), guard, secs, sid)
    };
    let rows = bash(T, "batching-hooks", 9.515, "535428d5")
        + &bash(T + 1.0, "batching-hooks", 6.542, "535428d5")
        + &bash(T + 1.0, "batching-hooks", 10.336, "535428d6")
        + &bash(T + 600.0, "event-log-hooks", 11.261, "561f37d0")
        + &row_of(
            (T + 600.0, "SubagentStop", ""),
            "event-log-hooks",
            4.384,
            "82a5c5bf",
        )
        + &bash(T + 1200.0, "source-block-hooks", 3.329, "4d42658e");
    // few runs, so that a share alone would name the first hook
    calls(&d, 10, T, ("PreToolUse", "Bash"));
    samples(
        &d,
        &[
            (T - 60.0, 90.0, 0.0),
            (T - 5.0, 33.87, 1.59),
            (T + 5.0, 41.03, 0.79),
            (T + 595.0, 61.62, 1.83),
            (T + 1205.0, 49.71, 6.68),
        ],
    );
    assert_eq!(ask(&d, &rows, &[], T + 1230.0), "");
    let got = stalls(&d);
    let of = |v: &Value| (v["by"].clone(), v["hooks"].as_array().unwrap().len());
    let all: Vec<_> = got.iter().map(of).collect();
    assert_eq!(
        all,
        [(json!("disk"), 3), (json!("disk"), 2), (json!("disk"), 1)]
    );
    assert_eq!(got[0]["sample"]["host"]["io_full"][0], 41.03);
    assert_eq!(got[0]["sample"]["held"], json!(["standalone S9"]));
    assert_eq!(
        got[1]["hooks"][0]["cause"],
        "PreToolUse of Bash event-log-hooks"
    );
    assert_eq!(got[1]["hooks"][0]["tree"], "/d");
    let said = stall::tally(&d, T + 1230.0);
    let want = "3 in 1 day(s), 0.4 min, 6 slow hook run(s), the disk's 3, the memory's 0, not sampled 0; 3 in 7 day(s)";
    assert!(said.starts_with(want), "{said}");
    let later = stall::tally(&d, T + 2.0 * QUIET_S);
    let good = later.starts_with("0 in 1 day(s)") && later.contains("; 3 in 7");
    assert!(good, "{later}");
}

// Memory stalls the machine too. With a quiet sample beside them, hooks slow together have a cause of their own, a lock of ours; with no
// sample, another session's slow at the same time is the sign, and a lone one has none.
// Asserts STOP_HOOKS_TIME_BUDGET.stall_recorded.
#[test]
fn a_stall_is_told_by_the_samples_and_without_them_by_two_sessions() {
    let two = |at: f64| {
        row_of((at, "Stop", ""), "a-hooks", 5.0, "one")
            + &row_of((at + 1.0, "Stop", ""), "b-hooks", 5.0, "two")
    };
    let lone = |at: f64| row_of((at, "Stop", ""), "c-hooks", 5.0, "one");
    let by = |name: &str, taken: &[(f64, f64, f64)]| {
        let d = TempDir::new(name);
        samples(&d, taken);
        assert_eq!(ask(&d, &(two(T) + &lone(T + 100.0)), &[], T + 130.0), "");
        let of = |v: &Value| (v["by"].as_str().unwrap().to_owned(), v["sample"].is_null());
        stalls(&d).iter().map(of).collect::<Vec<_>>()
    };
    let memory = by(
        "watchdog-hooks-memory",
        &[(T, 5.0, 40.0), (T + 100.0, 0.0, 0.0)],
    );
    assert_eq!(memory, [("memory".to_owned(), false)]);
    let quiet = by(
        "watchdog-hooks-lock",
        &[(T, 5.0, 1.0), (T + 100.0, 0.0, 0.0)],
    );
    assert_eq!(quiet, []);
    assert_eq!(
        by("watchdog-hooks-unsampled", &[]),
        [("not sampled".to_owned(), true)]
    );
}

// A check cut off between the stall's line and its own record reads the same runs again and writes the stall twice; two checks can also see
// one stall. Either is one stall in the count.
// Asserts STOP_HOOKS_TIME_BUDGET.stall_recorded.
#[test]
fn a_stall_written_twice_is_counted_once() {
    let d = TempDir::new("watchdog-hooks-twice");
    samples(&d, &[(T, 50.0, 0.0), (T + 25.0, 50.0, 0.0)]);
    let mut rows = row(T, "Stop", "a-hooks", 6.0);
    assert_eq!(ask(&d, &rows, &[], T + 20.0), "");
    std::fs::remove_file(d.join("karo-lane/slow-hooks.json")).unwrap();
    assert_eq!(ask(&d, &rows, &[], T + 21.0), "");
    rows += &row(T + 24.0, "Stop", "b-hooks", 6.0);
    assert_eq!(ask(&d, &rows, &[], T + 40.0), "");
    assert_eq!(stalls(&d).len(), 3);
    let said = stall::tally(&d, T + 40.0);
    let good = said.starts_with("1 in 1 day(s), 0.5 min, 2 slow hook run(s)");
    assert!(good, "{said}");
}

// Would catch a hook that loses more time than any other and is never filed, its share being small (`check-bundle-hooks` on Read, 3,461 s at
// 3.0%); a task that cannot be found again by its hook; a title or a header broken over lines; and a small loser seen nowhere.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_cause_that_loses_long_is_filed_at_any_share_and_a_small_one_counted() {
    let d = TempDir::new("watchdog-hooks-lost");
    calls(&d, 1000, T, ("PreToolUse", "Read"));
    let slow = |guard: &str, secs: f64| -> String {
        let one = |i: u32| row_of((T + f64::from(i), "PreToolUse", "Read"), guard, secs, "s");
        (0..4).map(one).collect()
    };
    let small = slow("a-hooks", 49.0);
    assert_eq!(ask(&d, &small, &[], T + 30.0), "");
    let said = tally(&d, T + 30.0);
    let want = "1 cause(s) in the last day, 196 s together, each filed from 5% of its hook's runs or 200 s on; PreToolUse of Read a-hooks 4 of 1000 run(s), 196 s";
    assert_eq!(said, want);
    let d = TempDir::new("watchdog-hooks-lost-long");
    calls(&d, 1000, T, ("PreToolUse", "Read"));
    let found = check(&d, &slow("b-hooks\u{b}x", 50.0), &[], T + 30.0).unwrap();
    let all = super::super::filing::of(&found);
    let [one] = &all[..] else {
        panic!("{all:?}");
    };
    assert_eq!(
        (one.hook.as_str(), one.mark.as_str()),
        ("b-hooks x", "slow-hook b-hooks x")
    );
    let benefit = "3.3 min/day, the seconds its slow runs took in the day to ";
    assert!(one.benefit.starts_with(benefit), "{}", one.benefit);
    let title = "b-hooks x ends in under 3 s: PreToolUse of Read b-hooks x is slow in 4 of 1000 run(s) of the last day";
    assert!(one.title.starts_with(title), "{}", one.title);
    assert!(
        one.note.ends_with(", 200 s of slow runs together"),
        "{}",
        one.note
    );
    assert!(tally(&TempDir::new("watchdog-hooks-none"), T).starts_with("0 cause(s)"));
}

// Catches the mark of 2026-12-26: 11 causes were marked as said and 3 were in a wake, the session being at work at the others' checks.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_cause_no_wake_said_is_found_again() {
    let d = TempDir::new("watchdog-hooks-unsaid");
    let rows = row(T, "UserPromptSubmit", "escalation-hooks", 12.0);
    let first = check(&d, &rows, &[], T + 20.0).unwrap();
    // nothing new is slow, and no wake said the first
    let line = ask(&d, &rows, &[], T + 80.0);
    assert_eq!(line, first.line);
    assert_eq!(ask(&d, &rows, &[], T + 140.0), "");
}

// The 2026-12-25 prompt of 12 s, the first slow one of its cause: the GM waited for it, so it is said at once, and once. A Stop as long is
// not, one slow run being no share.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn one_long_prompt_is_said_at_its_first_run() {
    let d = TempDir::new("watchdog-hooks-felt");
    calls(&d, 1, T, ("Stop", ""));
    let mut rows = row(T, "Stop", "escalation-hooks", 12.0);
    rows += &row(T, "UserPromptSubmit", "event-log-hooks", 9.9);
    assert_eq!(ask(&d, &rows, &[], T + 15.0), "");
    rows += &row(T + 10.0, "UserPromptSubmit", "escalation-hooks", 12.0);
    let line = ask(&d, &rows, &[], T + 30.0);
    let want = "3 s - UserPromptSubmit escalation-hooks is slow in 1 run(s)";
    assert!(line.contains(want) && line.contains(": 12.0 s"), "{line}");
    rows += &row(T + 40.0, "UserPromptSubmit", "escalation-hooks", 12.0);
    assert_eq!(ask(&d, &rows, &[], T + 60.0), "");
}

// An event with no whole row is its guards added up, and the causes past five are counted.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn many_causes_are_one_finding_the_slowest_first() {
    let d = TempDir::new("watchdog-hooks-many");
    let mut rows = String::new();
    for i in 0..3 {
        let at = T + f64::from(i);
        rows += &row(at, "PreToolUse", "a-hooks", 20.0);
        rows += &row(at, "PreToolUse", "b-hooks", 25.0 - f64::from(i));
        rows += &row(at, "SubagentStop", "(all)", 35.0);
        for g in ["c", "e", "f", "g", "h"] {
            rows += &row_of((at, "PostToolUse", g), g, 40.0, "dee7e504-e8dc");
            calls(&d, 1, at, ("PostToolUse", g));
        }
        calls(&d, 1, at, ("PreToolUse", ""));
        calls(&d, 1, at, ("SubagentStop", ""));
    }
    let line = ask(&d, &rows, &[], T + 20.0);
    let first = "3 s - PreToolUse b-hooks is slow in 3 of 3 run(s)";
    assert!(line.contains(first) && line.contains(": 45.0 s"), "{line}");
    assert!(line.contains("; and 2 more - each is filed once"), "{line}");
}

// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn the_transcript_gives_the_other_hooks_and_what_ours_takes_outside_its_guards() {
    let d = TempDir::new("watchdog-hooks-told");
    let ours = "\"$CLAUDE_PROJECT_DIR\"/scripts/hooks/karo-hook";
    let one = |at: f64, event: &str, command: &str, ms: u64| json!({"timestamp": stamp(at), "sessionId": "dee7e504-e8dc", "attachment": {"type": "hook_success", "hookEvent": event, "command": command, "durationMs": ms}});
    let prompt = format!("{ours} UserPromptSubmit");
    let rows = row(T, "UserPromptSubmit", "(all)", 2.0);
    // 4.5 s in all, 2 of it in the guards: 2.5 outside is not slow
    let near = one(T + 3.0, "UserPromptSubmit", &prompt, 4_500);
    assert_eq!(ask(&d, &rows, &[near], T + 20.0), "");
    let late = one(T + 6.0, "UserPromptSubmit", &prompt, 42_500);
    let line = ask(&d, &rows, &[late], T + 25.0);
    let want = format!("UserPromptSubmit {OUTSIDE} is slow in 1 of 2 run(s)");
    assert!(line.contains(&want) && line.contains(": 40.5 s"), "{line}");
    // a Stop's summary, with a hook that is not ours, and a record with no time of its own
    let stop = |at: f64| {
        json!({"timestamp": stamp(at), "sessionId": "dee", "subtype": "stop_hook_summary", "hookInfos": [
        {"command": "f=\"$HOME/.claude/hooks/fast/bin/x\"; bash \"$HOME/.claude/hooks/tab-title.sh\" stop  # a note.sh", "durationMs": 37_260},
        {"command": "cat"}]})
    };
    let lines = [
        json!({"durationMs": 1}),
        stop(T + 11.0),
        stop(T + 12.0),
        stop(T + 13.0),
    ];
    let line = ask(&d, &rows, &lines, T + 30.0);
    let want = "Stop tab-title.sh is slow in 3 of 3 run(s)";
    let good = line.contains(want) && line.contains("(session dee, ");
    assert!(good, "{line}");
    assert_eq!(named("cat > /dev/null"), "cat > /dev/null");
}

// Only the end of a long record is read, from its first whole line; no record is nothing slow.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_long_record_is_read_from_its_end() {
    let d = TempDir::new("watchdog-hooks-tail");
    let filler = row(T - 10.0, "Stop", "(all)", 0.1);
    let n = usize::try_from(super::TAIL).unwrap() / filler.len() + 10;
    let rows = row(T, "UserPromptSubmit", "early-hooks", 90.0)
        + &filler.repeat(n)
        + &row(T, "UserPromptSubmit", "late-hooks", 90.0);
    let line = ask(&d, &rows, &[], T + 20.0);
    let early = line.contains("early-hooks");
    assert!(line.contains("late-hooks") && !early, "{line}");
    let none = Places {
        common: &d.join("none"),
        events: &d.join("none"),
        log: &d.join("none"),
        transcript: None,
    };
    assert_eq!(found(&none, T, SLOW_S), None);
}

// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn the_guard_log_is_found_as_the_guards_find_it() {
    let env = |n: &str| (n == "HOME").then(|| "/h".to_owned());
    assert_eq!(log_dir(&env), std::path::Path::new("/h/.claude/guard-log"));
    let named = |n: &str| (n == "GUARD_LOG_DIR").then(|| "/g".to_owned());
    assert_eq!(log_dir(&named), std::path::Path::new("/g"));
}
