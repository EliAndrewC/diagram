//! The owed dispatch's durable mark (464 T85): an Agent call's launch line in any of the clone's event logs, read from the log's end
//! back and stopped at the owed line's time.

use std::path::Path;

use serde_json::json;

use super::{logged, CHUNK};
use crate::tempdir::TempDir;

const BUNDLE: &str = "/c/.git/l7r-lane/reviews/464-1.md";
const SINCE: &str = "2026-11-30T02:06:53Z";

fn row(t: &str, ev: &str, bundle: &str) -> String {
    json!({"t": t, "sid": "s", "ev": ev, "tool": "Agent", "bundle": bundle}).to_string()
}

fn put(path: &Path, lines: &[String]) {
    std::fs::write(path, format!("{}\n", lines.join("\n"))).unwrap();
}

#[test]
fn a_launch_line_at_or_after_the_owed_line_naming_the_bundle_is_the_mark() {
    let d = TempDir::new("t85-owed-mark");
    let log = d.path().join("464-x.jsonl");
    let late = "2026-11-30T02:07:00.000Z";
    put(
        &log,
        &[
            row("2026-11-30T01:00:00.000Z", "PostToolUse", BUNDLE),
            "not json".to_owned(),
            json!({"ev": "PostToolUse", "tool": "Agent", "bundle": ""}).to_string(),
            row(late, "PreToolUse", BUNDLE),
            row(late, "PostToolUse", "/c/.git/l7r-lane/reviews/464-11.md"),
        ],
    );
    assert!(!logged(d.path(), BUNDLE, SINCE));
    // the earlier launch counts where the owed line has no time
    assert!(logged(d.path(), BUNDLE, ""));
    // a relative path naming the same bundle, in another file of the directory
    put(
        &d.path().join("_unassigned.jsonl"),
        &[row(late, "PostToolUse", ".git/l7r-lane/reviews/464-1.md")],
    );
    assert!(logged(d.path(), BUNDLE, SINCE));
    // a file not a log is not read
    std::fs::remove_file(d.path().join("_unassigned.jsonl")).unwrap();
    put(
        &d.path().join("notes.txt"),
        &[row(late, "PostToolUse", BUNDLE)],
    );
    assert!(!logged(d.path(), BUNDLE, SINCE));
}

#[test]
fn a_log_is_read_back_chunk_by_chunk_and_stops_at_lines_older_than_the_owed_line() {
    let d = TempDir::new("t85-owed-chunks");
    let log = d.path().join("461-x.jsonl");
    let pad = row("2026-11-30T03:00:00.000Z", "PostToolUse", "");
    let count = usize::try_from(3 * CHUNK).unwrap() / pad.len();
    // the mark sits at the start of a log three chunks long, every later line after the owed line: found by reading back
    let mut lines = vec![row("2026-11-30T02:07:00.000Z", "PostToolUse", BUNDLE)];
    lines.extend(std::iter::repeat_n(pad.clone(), count));
    put(&log, &lines);
    assert!(logged(d.path(), BUNDLE, SINCE));
    // the same mark behind a chunk of older lines is never reached
    let old = row("2026-11-30T01:00:00.000Z", "PostToolUse", "");
    let mut lines = vec![row("2026-11-30T02:07:00.000Z", "PostToolUse", BUNDLE)];
    lines.extend(std::iter::repeat_n(old, count));
    lines.push(pad);
    put(&log, &lines);
    assert!(!logged(d.path(), BUNDLE, SINCE));
}

#[test]
fn a_log_written_before_the_owed_line_no_directory_or_no_bundle_name_reads_as_none() {
    let d = TempDir::new("t85-owed-none");
    put(
        &d.path().join("464-x.jsonl"),
        &[row("2026-11-30T02:07:00.000Z", "PostToolUse", BUNDLE)],
    );
    // the file's own time is now, so a time far ahead of it skips it unopened
    assert!(!logged(d.path(), BUNDLE, "2999-01-01T00:00:00Z"));
    assert!(!logged(&d.path().join("missing"), BUNDLE, SINCE));
    assert!(!logged(d.path(), "", SINCE));
}
