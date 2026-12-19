// The owed dispatch's durable mark (464 T85): an Agent call's launch line in any of the clone's event logs, read from the log's end
// back and stopped at the owed line's time.

use std::path::Path;

use serde_json::json;

use super::{logged, CHUNK};
use l7r_base::tempdir::TempDir;

const BUNDLE: &str = "/c/.git/l7r-lane/reviews/464-1.md";
const SINCE: &str = "2026-11-30T02:06:53Z";

fn row(t: &str, ev: &str, bundle: &str) -> String {
    json!({"t": t, "sid": "s", "ev": ev, "tool": "Agent", "bundle": bundle}).to_string()
}

fn put(path: &Path, lines: &[String]) {
    std::fs::write(path, format!("{}\n", lines.join("\n"))).unwrap();
}

// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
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

// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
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

// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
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

// 464 T155: the dispatch a lane owes - none with no lane, a batch past review or a reply recorded; the review's bundle, line and
// time while its open batch awaits a tier review no `reviewed` line answers, or a fix-up check no `fixed` or `voided` line of its
// commit does.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn the_owed_dispatch_is_the_open_batch_s_unanswered_review_or_fix_up_check() {
    use super::{dispatch_owed, Owed, FINDINGS};
    use l7r_base::names::lane_dir;
    let d = TempDir::new("t155-dispatch-owed");
    let common = d.path();
    assert_eq!(dispatch_owed(common), None);
    let lane = lane_dir(common);
    std::fs::create_dir_all(&lane).unwrap();
    let batch = json!({"event": "batch", "batch": "464-1", "changes": ["abc"]}).to_string();
    let owed = json!({"event": "owed", "batch": "464-1", "line": "review it", "review": BUNDLE, "utc": SINCE})
        .to_string();
    // carrying: no review owed yet
    put(&lane.join(l7r_base::names::LANE_LOG), &[batch.clone()]);
    assert_eq!(dispatch_owed(common), None);
    put(
        &lane.join(l7r_base::names::LANE_LOG),
        &[batch.clone(), owed],
    );
    let want = Owed {
        batch: "464-1".to_owned(),
        bundle: BUNDLE.to_owned(),
        line: "review it".to_owned(),
        since: SINCE.to_owned(),
    };
    assert_eq!(dispatch_owed(common), Some(want.clone()));
    let findings = lane.join(FINDINGS);
    put(
        &findings,
        &[json!({"event": "reviewed", "batch": "464-1"}).to_string()],
    );
    assert_eq!(dispatch_owed(common), None);
    // a fix-up's check: answered only by its own commit's `fixed` or `voided`
    let fixup = json!({"event": "owed", "batch": "464-1", "line": "check it", "review": BUNDLE, "fixup": "fff"}).to_string();
    put(&lane.join(l7r_base::names::LANE_LOG), &[batch, fixup]);
    let check = Owed {
        line: "check it".to_owned(),
        since: String::new(),
        ..want
    };
    assert_eq!(dispatch_owed(common), Some(check));
    for event in ["fixed", "voided"] {
        put(
            &findings,
            &[json!({"event": event, "batch": "464-1", "commit": "fff"}).to_string()],
        );
        assert_eq!(dispatch_owed(common), None);
    }
}

// 464 T155: a log read to its start with no mark and no line older than the owed one is no mark.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_log_read_through_with_no_mark_is_none() {
    let d = TempDir::new("t155-owed-through");
    put(
        &d.path().join("464-x.jsonl"),
        &[row(
            "2026-11-30T02:07:00.000Z",
            "PostToolUse",
            "/c/other.md",
        )],
    );
    assert!(!logged(d.path(), BUNDLE, SINCE));
}

// 464 T155: a transcript's Agent or Task call whose prompt names the bundle is its dispatch; a mention, another tool, a user line
// or an unreadable transcript is none.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_transcript_s_agent_or_task_call_naming_the_bundle_is_the_dispatch() {
    use super::dispatched;
    let d = TempDir::new("t155-dispatched");
    let t = d.path().join("t.jsonl");
    let call = |name: &str, prompt: &str| {
        json!({"type": "assistant", "message": {"content": [
            {"type": "text", "text": "go"},
            {"type": "tool_use", "name": name, "input": {"prompt": prompt}}
        ]}})
        .to_string()
    };
    let read = format!("MODE 4, batched: read {BUNDLE}");
    put(
        &t,
        &[
            json!({"type": "user", "message": {"content": BUNDLE}}).to_string(),
            "not json naming /c/.git/l7r-lane/reviews/464-1.md".to_owned(),
            json!({"type": "assistant", "message": {"content": BUNDLE}}).to_string(),
            call("Bash", &read),
            // an Agent call whose prompt does not name it, on a line that does
            call("Agent", "another prompt").replace("\"go\"", &format!("\"{BUNDLE}\"")),
        ],
    );
    assert!(!dispatched(&t, BUNDLE, ""));
    for name in ["Agent", "Task"] {
        put(&t, &[call(name, &read)]);
        assert!(dispatched(&t, BUNDLE, ""));
    }
    assert!(!dispatched(&d.path().join("missing.jsonl"), BUNDLE, ""));
}

// An assistant's Agent call stamped `at` whose prompt names the bundle, and a filler record stamped `at` of `pad` bytes.
fn stamped(at: &str, prompt: &str) -> String {
    json!({"type": "assistant", "timestamp": at, "message": {"content": [
        {"type": "tool_use", "name": "Agent", "input": {"prompt": prompt}}
    ]}})
    .to_string()
}

// 477 T323: the dispatch is read from the transcript's END back to the owed line's time (`since`), never the whole file - the
// coordinator's 770 MB transcript was read into memory whole at every Stop an owed line stood (the pool-idle lane rule).
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn the_dispatch_is_read_from_the_transcript_s_end_back_to_the_owed_line() {
    use super::dispatched_read;
    let d = TempDir::new("t323-dispatched-end");
    let t = d.path().join("t.jsonl");
    let old: Vec<String> = (0..8_000)
        .map(|_| stamped("2026-11-30T01:00:00.000Z", &"x".repeat(500)))
        .collect();
    let mut lines = old.clone();
    lines.push(stamped(
        "2026-11-30T02:07:00.000Z",
        &format!("read {BUNDLE}"),
    ));
    put(&t, &lines);
    let size = std::fs::metadata(&t).unwrap().len();
    let (found, read) = dispatched_read(&t, BUNDLE, SINCE);
    assert!(found);
    assert!(read <= size / 4, "{read} of {size} bytes read");
    // no dispatch since: the reading stops at the first assistant record before the owed line, short of the file's start
    put(&t, &old);
    let (found, read) = dispatched_read(&t, BUNDLE, SINCE);
    assert!(!found);
    assert!(read <= size / 4, "{read} of {size} bytes read");
}

// 477 T323: a dispatch stamped before the owed line is an earlier ask's (a second fix-up's bundle repeats), as the event logs'
// mark is read (`logged`); one in the owed line's own second counts.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_dispatch_before_the_owed_line_is_an_earlier_ask_s() {
    let d = TempDir::new("t323-dispatched-before");
    let t = d.path().join("t.jsonl");
    put(
        &t,
        &[stamped(
            "2026-11-30T02:06:52.900Z",
            &format!("read {BUNDLE}"),
        )],
    );
    assert!(!super::dispatched(&t, BUNDLE, SINCE));
    put(
        &t,
        &[stamped(
            "2026-11-30T02:06:53.100Z",
            &format!("read {BUNDLE}"),
        )],
    );
    assert!(super::dispatched(&t, BUNDLE, SINCE));
}
