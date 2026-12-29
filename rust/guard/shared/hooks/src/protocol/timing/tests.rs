use std::time::{Duration, UNIX_EPOCH};

use serde_json::json;

use super::{kept, record, rows, timed, write_rows, FILE, ROLL_BYTES, ROW_SECS, SLOW_SECS, TOTAL};
use karo_os::session::Session;

// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
#[test]
fn a_row_is_one_line_a_guard_its_fields_kept_to_their_columns() {
    let s = Session::from_input(&json!({"session_id": "a\tb", "cwd": "/x\ny"}));
    let at = UNIX_EPOCH + Duration::from_secs(1_796_797_998);
    let text = rows(
        ("Stop", "a\tb"),
        &s,
        &[("pool-idle-hooks", 6.4), ("finished-run-hooks", 0.0123)],
        at,
    );
    assert_eq!(
        text,
        "2026-12-09T06:33:18Z\tStop\tpool-idle-hooks\t6.400\ta b\t/x y\ta b\n\
         2026-12-09T06:33:18Z\tStop\tfinished-run-hooks\t0.012\ta b\t/x y\ta b\n"
    );
}

// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
#[test]
fn every_event_outside_a_suite_is_timed() {
    assert!(timed());
    karo_text::env::set("KARO_MESSAGE_CORPUS", "/c");
    assert!(!timed());
    karo_text::env::unset("KARO_MESSAGE_CORPUS");
}

// A call of any other event under `SLOW_SECS` in all keeps no row, and one at or past it none of a guard under `ROW_SECS`, while a Stop
// keeps every guard's row.
// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
// Asserts STOP_HOOKS_TIME_BUDGET.whole_time_kept.
#[test]
fn another_events_guard_keeps_its_row_only_past_the_slow_bar() {
    let timings = [("fast-hooks", ROW_SECS - 0.001), ("slow-hooks", SLOW_SECS)];
    assert_eq!(kept("PreToolUse", &timings), [("slow-hooks", SLOW_SECS)]);
    assert_eq!(
        kept("Notification", &[("near-hooks", SLOW_SECS - 0.001)]),
        []
    );
    let total = (TOTAL, timings[0].1 + timings[1].1);
    assert_eq!(kept("Stop", &timings), [timings[0], timings[1], total]);
    assert_eq!(
        kept("SubagentStop", &timings),
        [timings[0], timings[1], total]
    );
}

// A prompt keeps its total row on every call. Its fast guards are counted in it though their own rows are not kept, and a part is
// counted once, within its guard.
// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
// Asserts STOP_HOOKS_TIME_BUDGET.whole_time_kept.
#[test]
fn a_prompt_keeps_its_total_beside_the_guards_that_took_it() {
    let fast = [
        ("fast-hooks", 0.25),
        ("fast-hooks/read", 0.2),
        ("quick-hooks", 0.5),
    ];
    assert_eq!(kept("UserPromptSubmit", &fast), [(TOTAL, 0.75)]);
    // past the bar together, though no one of them is: each that took a share is named, its parts too
    let slow = [
        fast[0],
        fast[1],
        fast[2],
        ("still-hooks", 0.5),
        ("idle-hooks", ROW_SECS / 2.0),
    ];
    let total = (TOTAL, 1.25 + ROW_SECS / 2.0);
    assert_eq!(
        kept("UserPromptSubmit", &slow),
        [slow[0], slow[1], slow[2], slow[3], total]
    );
    assert_eq!(kept("PreToolUse", &slow), slow[..4]);
    assert_eq!(kept("UserPromptSubmit", &[]), []);
}

// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
#[test]
fn no_guard_timed_writes_nothing() {
    let d = karo_os::tempdir::TempDir::new("timing-none");
    karo_text::env::set("GUARD_LOG_DIR", d.path().as_os_str());
    record(("Stop", ""), &Session::from_input(&json!({})), &[]);
    karo_text::env::unset("GUARD_LOG_DIR");
    assert!(!d.join(FILE).exists());
}

// Past its size the file rolls to `stop-timing.1.tsv`, over the one before. A directory that cannot be written is passed over in
// silence.
// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
#[test]
fn the_file_rolls_past_its_size_and_an_unwritable_one_is_dropped() {
    let d = karo_os::tempdir::TempDir::new("timing-roll");
    write_rows(d.path(), "first\n");
    assert_eq!(std::fs::read_to_string(d.join(FILE)).unwrap(), "first\n");
    let big = "x".repeat(usize::try_from(ROLL_BYTES).unwrap() + 1);
    std::fs::write(d.join(FILE), &big).unwrap();
    write_rows(d.path(), "next\n");
    assert_eq!(std::fs::read_to_string(d.join(FILE)).unwrap(), "next\n");
    assert_eq!(
        std::fs::read_to_string(d.join("stop-timing.1.tsv"))
            .unwrap()
            .len(),
        big.len()
    );
    // a file where the directory should be: nothing is written and nothing fails
    std::fs::write(d.join("plain"), "").unwrap();
    write_rows(&d.join("plain"), "lost\n");
    assert_eq!(std::fs::read_to_string(d.join("plain")).unwrap(), "");
}

// A guard whose decision is timed in two parts.
fn parted(_: &crate::protocol::Event, _: &Session) -> Vec<crate::protocol::Answer> {
    let n = super::part("first", || 1);
    super::part("second", || {
        std::thread::sleep(Duration::from_millis(20));
    });
    assert_eq!(n, 1);
    Vec::new()
}

fn quiet(_: &crate::protocol::Event, _: &Session) -> Vec<crate::protocol::Answer> {
    Vec::new()
}

// The parts of a guard timed with `part` leave rows `<guard>/<part>` after the guard's own row, in the order they ended. A part
// timed outside a run is taken by no guard.
// Asserts STOP_HOOKS_TIME_BUDGET.guard_seconds_kept.
// Asserts STOP_HOOKS_TIME_BUDGET.whole_time_kept.
#[test]
fn a_guards_parts_leave_rows_after_its_own() {
    let d = karo_os::tempdir::TempDir::new("timing-parts");
    karo_text::env::set("GUARD_LOG_DIR", d.path().as_os_str());
    super::part("stray", || ());
    let guard = |name, decide| crate::protocol::Guard {
        name,
        events: &["Stop"],
        matcher: "*",
        decide,
    };
    let mut stop = crate::protocol::Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "s-2", "cwd": "/t"}),
    };
    crate::protocol::run(
        &mut stop,
        &[guard("parted-hooks", parted), guard("quiet-hooks", quiet)],
    );
    karo_text::env::unset("GUARD_LOG_DIR");
    let text = std::fs::read_to_string(d.join(FILE)).unwrap_or_default();
    let rows: Vec<Vec<&str>> = text.lines().map(|l| l.split('\t').collect()).collect();
    let names: Vec<&str> = rows.iter().map(|r| r[2]).collect();
    assert_eq!(
        names,
        [
            "parted-hooks",
            "parted-hooks/first",
            "parted-hooks/second",
            "quiet-hooks",
            TOTAL
        ]
    );
    assert!(rows[2][3].parse::<f64>().unwrap() >= 0.02);
    assert!(super::parts().is_empty());
}

// A Stop's rows end with one of its whole time, its guards' seconds summed and each part counted within its guard's alone.
// Asserts STOP_HOOKS_TIME_BUDGET.whole_time_kept.
#[test]
fn a_stops_rows_end_with_its_total_its_parts_counted_once() {
    let timings = [("a-hooks", 0.25), ("a-hooks/read", 0.2), ("b-hooks", 0.5)];
    assert_eq!(
        kept("Stop", &timings),
        [timings[0], timings[1], timings[2], (TOTAL, 0.75)]
    );
    assert_eq!(kept("Stop", &[]), []);
    assert_eq!(kept("PreToolUse", &[("a-hooks", 0.1)]), []);
}
