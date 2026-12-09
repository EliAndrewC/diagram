use std::time::{Duration, UNIX_EPOCH};

use serde_json::json;

use super::{record, rows, timed, write_rows, FILE, ROLL_BYTES};
use crate::session::Session;

#[test]
fn a_row_is_one_line_a_guard_its_fields_kept_to_their_columns() {
    let s = Session::from_input(&json!({"session_id": "a\tb", "cwd": "/x\ny"}));
    let at = UNIX_EPOCH + Duration::from_secs(1_796_797_998);
    let text = rows(
        "Stop",
        &s,
        &[("pool-idle-hooks", 6.4), ("finished-run-hooks", 0.0123)],
        at,
    );
    assert_eq!(
        text,
        "2026-12-09T06:33:18Z\tStop\tpool-idle-hooks\t6.400\ta b\t/x y\n\
         2026-12-09T06:33:18Z\tStop\tfinished-run-hooks\t0.012\ta b\t/x y\n"
    );
}

#[test]
fn only_a_stop_outside_a_suite_is_timed() {
    assert!(timed("Stop") && timed("SubagentStop"));
    assert!(!timed("PreToolUse") && !timed("UserPromptSubmit"));
    crate::env::set("L7R_MESSAGE_CORPUS", "/c");
    assert!(!timed("Stop"));
    crate::env::unset("L7R_MESSAGE_CORPUS");
}

#[test]
fn no_guard_timed_writes_nothing() {
    let d = crate::tempdir::TempDir::new("timing-none");
    crate::env::set("GUARD_LOG_DIR", d.path().as_os_str());
    record("Stop", &Session::from_input(&json!({})), &[]);
    crate::env::unset("GUARD_LOG_DIR");
    assert!(!d.join(FILE).exists());
}

/// Past its size the file rolls to `stop-timing.1.tsv` (the one before dropped); a directory that cannot be written is said nothing.
#[test]
fn the_file_rolls_past_its_size_and_an_unwritable_one_is_dropped() {
    let d = crate::tempdir::TempDir::new("timing-roll");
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
