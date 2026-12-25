// A slow hook is a finding with the step that took it, said once for its cause and again only after a day without it.

use l7r_base::tempdir::TempDir;
use serde_json::json;

use super::{found, log_dir, named, Places, KIND, OUTSIDE, QUIET_S, SLOW_S};

const T: f64 = 1_798_200_000.0;

fn row(at: f64, event: &str, guard: &str, secs: f64) -> String {
    format!(
        "{}\t{event}\t{guard}\t{secs:.3}\tdee7e504-e8dc\t/d\n",
        super::super::stamp(at)
    )
}

// The finding's line at `now` over the `rows` and the transcript's `lines`; "" for none.
fn ask(d: &TempDir, rows: &str, lines: &[serde_json::Value], now: f64) -> String {
    std::fs::create_dir_all(d.join("l7r-lane")).unwrap();
    std::fs::write(d.join("stop-timing.tsv"), rows).unwrap();
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(d.join("t.jsonl"), text).unwrap();
    let transcript = d.join("t.jsonl");
    let p = Places {
        common: d,
        log: d,
        transcript: Some(&transcript),
    };
    found(&p, now, SLOW_S).map_or_else(String::new, |f| {
        assert_eq!(f.kind, KIND);
        f.line
    })
}

// Prompts slow by a little are said with their step once their runs are worth saying, and not again while the cause lasts.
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
    // a run at the bound, lines that do not read, and one before the hour that a first check reads
    let mut rows = prompt(T - 4000.0, 90.0) + "torn\n" + &row(T, "Stop", "(all)", SLOW_S);
    rows += "a\tb\tc\tx\te\n";
    assert_eq!(ask(&d, &rows, &[], T), "");
    // two lone runs tell of the machine; the third brings the cause past what is worth saying
    rows += &(prompt(T + 10.0, 9.8) + &prompt(T + 11.0, 9.7));
    assert_eq!(ask(&d, &rows, &[], T + 20.0), "");
    rows += &prompt(T + 30.0, 10.9);
    let line = ask(&d, &rows, &[], T + 40.0);
    let want = "watchdog: hook(s) past 3 s - UserPromptSubmit took 11.0 s, most of it in escalation-hooks/owed (session dee7e504, ";
    assert!(line.starts_with(want), "{line}");
    assert!(line.contains("; slow runs: 3)"), "{line}");
    assert!(!line.contains("more"), "{line}");
    rows += &prompt(T + 60.0, 40.0);
    assert_eq!(ask(&d, &rows, &[], T + 70.0), "");
    // a day later the cause still stands; a day without it, and it has come back
    rows += &prompt(T + 60.0 + QUIET_S, 40.0);
    assert_eq!(ask(&d, &rows, &[], T + QUIET_S + 70.0), "");
    rows += &prompt(T + 61.0 + 2.0 * QUIET_S, 40.0);
    let line = ask(&d, &rows, &[], T + 2.0 * QUIET_S + 70.0);
    assert!(line.contains("took 40.1 s"), "{line}");
}

// The 2026-12-25 prompt of 12 s, the first slow one of its cause: the GM waited for it, so it is said at once, and once. A Stop as long is
// not, since it has yet to cost what is worth a wake.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn one_long_prompt_is_said_at_its_first_run() {
    let d = TempDir::new("watchdog-hooks-felt");
    let mut rows = row(T, "Stop", "escalation-hooks", 12.0);
    rows += &row(T, "UserPromptSubmit", "event-log-hooks", 9.9);
    assert_eq!(ask(&d, &rows, &[], T + 5.0), "");
    rows += &row(T + 10.0, "UserPromptSubmit", "escalation-hooks", 12.0);
    let line = ask(&d, &rows, &[], T + 20.0);
    let want = "3 s - UserPromptSubmit took 12.0 s, most of it in escalation-hooks (";
    assert!(line.contains(want) && line.contains("runs: 1)"), "{line}");
    rows += &row(T + 30.0, "UserPromptSubmit", "escalation-hooks", 12.0);
    assert_eq!(ask(&d, &rows, &[], T + 40.0), "");
}

// An event with no whole row is its guards added up, and the causes past five are counted.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn many_causes_are_one_finding_the_slowest_first() {
    let d = TempDir::new("watchdog-hooks-many");
    let mut rows = row(T, "PreToolUse", "a-hooks", 20.0) + &row(T, "PreToolUse", "b-hooks", 25.0);
    // the runs of one cause in one check are said by the slowest, those after the one that made it worth saying too
    for (i, secs) in [(0.0, 31.0), (1.0, 32.0), (2.0, 30.5)] {
        rows += &row(T + i, "Stop", "c-hooks", secs);
    }
    rows += &row(T, "SubagentStop", "(all)", 35.0);
    for (i, g) in [(2.0, "e"), (3.0, "f"), (4.0, "g"), (5.0, "h")] {
        rows += &row(T + i, "PostToolUse", g, 40.0);
    }
    let line = ask(&d, &rows, &[], T + 10.0);
    assert!(line.contains("3 s - PreToolUse took 45.0 s"), "{line}");
    assert!(line.contains("in b-hooks"), "{line}");
    assert!(line.contains("; and 2 more - each is said once"), "{line}");
    let d = TempDir::new("watchdog-hooks-worst");
    let stops: String = rows
        .lines()
        .filter(|l| l.contains("\tStop\t"))
        .map(|l| format!("{l}\n"))
        .collect();
    let line = ask(&d, &stops, &[], T + 10.0);
    let worst = "Stop took 32.0 s, most of it in c-hooks";
    assert!(line.contains(worst), "{line}");
}

// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn the_transcript_gives_the_other_hooks_and_what_ours_takes_outside_its_guards() {
    let d = TempDir::new("watchdog-hooks-told");
    let ours = "\"$CLAUDE_PROJECT_DIR\"/scripts/hooks/l7r-hook";
    let one = |at: f64, event: &str, command: &str, ms: u64| json!({"timestamp": super::super::stamp(at), "sessionId": "dee7e504-e8dc", "attachment": {"type": "hook_success", "hookEvent": event, "command": command, "durationMs": ms}});
    let prompt = format!("{ours} UserPromptSubmit");
    let rows = row(T, "UserPromptSubmit", "(all)", 2.0);
    // 4.5 s in all, 2 of it in the guards: 2.5 outside is not slow
    assert_eq!(
        ask(
            &d,
            &rows,
            &[one(T + 3.0, "UserPromptSubmit", &prompt, 4_500)],
            T + 5.0
        ),
        ""
    );
    let late = one(T + 6.0, "UserPromptSubmit", &prompt, 42_500);
    let line = ask(&d, &rows, &[late], T + 7.0);
    let want = format!("took 40.5 s, most of it in {OUTSIDE}");
    assert!(line.contains(&want), "{line}");
    // a Stop's summary, with a hook that is not ours, and a record with no time of its own
    let stop = json!({"timestamp": super::super::stamp(T + 9.0), "sessionId": "dee", "subtype": "stop_hook_summary", "hookInfos": [
        {"command": "f=\"$HOME/.claude/hooks/fast/bin/x\"; bash \"$HOME/.claude/hooks/tab-title.sh\" stop  # a note.sh", "durationMs": 37_260},
        {"command": "cat"}]});
    let line = ask(&d, &rows, &[json!({"durationMs": 1}), stop], T + 10.0);
    let want = "Stop took 37.3 s, most of it in tab-title.sh (session dee, ";
    assert!(line.contains(want), "{line}");
    assert_eq!(named("cat > /dev/null"), "cat > /dev/null");
}

// Only the end of a long record is read, from its first whole line; no record is nothing slow.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_long_record_is_read_from_its_end() {
    let d = TempDir::new("watchdog-hooks-tail");
    let filler = row(T - 10.0, "Stop", "(all)", 0.1);
    let n = usize::try_from(super::TAIL).unwrap() / filler.len() + 10;
    let rows = row(T, "Stop", "early-hooks", 90.0)
        + &filler.repeat(n)
        + &row(T, "Stop", "late-hooks", 90.0);
    let line = ask(&d, &rows, &[], T + 1.0);
    let early = line.contains("early-hooks");
    assert!(line.contains("late-hooks") && !early, "{line}");
    let none = Places {
        common: &d.join("none"),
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
