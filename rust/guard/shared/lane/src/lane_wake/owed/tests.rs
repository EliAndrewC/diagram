// The owed dispatch's durable mark: an Agent call's launch line in any of the clone's event logs, read from the log's end back and
// stopped at the owed line's time.

use std::path::Path;

use serde_json::json;

use super::{dispatch_owed, logged, may_owe, CHUNK, FINDINGS};
use karo_os::tempdir::TempDir;

const BUNDLE: &str = "/c/.git/karo-lane/reviews/464-1.md";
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
            row(late, "PostToolUse", "/c/.git/karo-lane/reviews/464-11.md"),
        ],
    );
    assert!(!logged(d.path(), BUNDLE, SINCE));
    // the earlier launch counts where the owed line has no time
    assert!(logged(d.path(), BUNDLE, ""));
    // a relative path naming the same bundle, in another file of the directory
    put(
        &d.path().join("_unassigned.jsonl"),
        &[row(late, "PostToolUse", ".git/karo-lane/reviews/464-1.md")],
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
    let pad = row("2026-11-30T03:00:00.000Z", &"x".repeat(9_000), "");
    let count = usize::try_from(3 * CHUNK).unwrap() / pad.len();
    // the mark sits at the start of a log three chunks long, every later line after the owed line: found by reading back
    let mut lines = vec![row("2026-11-30T02:07:00.000Z", "PostToolUse", BUNDLE)];
    lines.extend(std::iter::repeat_n(pad.clone(), count));
    put(&log, &lines);
    assert!(logged(d.path(), BUNDLE, SINCE));
    // the same mark behind a chunk of older lines is never reached
    let old = row("2026-11-30T01:00:00.000Z", &"x".repeat(9_000), "");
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

// The dispatch a lane owes - none with no lane, a batch past review or a reply recorded; the review's bundle, line and time while
// its open batch awaits a tier review no `reviewed` line answers, or a fix-up check no `fixed` or `voided` line of its commit does.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn the_owed_dispatch_is_the_open_batch_s_unanswered_review_or_fix_up_check() {
    use super::{dispatch_owed, Owed, FINDINGS};
    use karo_text::names::lane_dir;
    let d = TempDir::new("t155-dispatch-owed");
    let common = d.path();
    assert_eq!(dispatch_owed(common), None);
    let lane = lane_dir(common);
    std::fs::create_dir_all(&lane).unwrap();
    let batch = json!({"event": "batch", "batch": "464-1", "changes": ["abc"]}).to_string();
    let owed = json!({"event": "owed", "batch": "464-1", "line": "review it", "review": BUNDLE, "utc": SINCE})
        .to_string();
    // carrying: no review owed yet
    put(&lane.join(karo_text::names::LANE_LOG), &[batch.clone()]);
    assert_eq!(dispatch_owed(common), None);
    put(
        &lane.join(karo_text::names::LANE_LOG),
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
    put(&lane.join(karo_text::names::LANE_LOG), &[batch, fixup]);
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

// A log read to its start with no mark and no line older than the owed one is no mark.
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

// A transcript's Agent or Task call whose prompt names the bundle is its dispatch; a mention, another tool, a user line or an
// unreadable transcript is none.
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
            "not json naming /c/.git/karo-lane/reviews/464-1.md".to_owned(),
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

// The dispatch is read from the transcript's end back to the owed line's time (`since`), never the whole file: a coordinator's
// transcript grows to hundreds of megabytes.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn the_dispatch_is_read_from_the_transcript_s_end_back_to_the_owed_line() {
    use super::dispatched_read;
    let d = TempDir::new("t323-dispatched-end");
    let t = d.path().join("t.jsonl");
    let old: Vec<String> = (0..150)
        .map(|_| stamped("2026-11-30T01:00:00.000Z", &"x".repeat(30_000)))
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

// A dispatch stamped before the owed line is an earlier ask's (a second fix-up's bundle repeats), as the event logs' mark is read
// (`logged`); one in the owed line's own second counts.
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

// The cheap look says a dispatch may be owed wherever the whole reading names one, and says none for a batch that has moved on or is
// formed again, one whose runner dispatched its own agent, and one whose reply is recorded; a line that moves nothing on, as `beside`,
// leaves it owed. A batch left under review behind a later one costs only the whole reading, which answers none.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn the_cheap_look_passes_every_dispatch_the_whole_reading_names() {
    let d = TempDir::new("s1475-may-owe");
    let common = d.path();
    let lane = karo_text::names::lane_dir(common);
    std::fs::create_dir_all(&lane).unwrap();
    let batch = |b: &str| json!({"event": "batch", "batch": b, "changes": ["abcdef1"]}).to_string();
    let owed =
        |b: &str| json!({"event": "owed", "batch": b, "review": BUNDLE, "line": "l", "utc": SINCE});
    let review = |b: &str| owed(b).to_string();
    let event = |b: &str, e: &str| json!({"event": e, "batch": b}).to_string();
    let mut moved = owed("464-1");
    moved["moved"] = json!(true);
    let both = |lines: &[String]| {
        put(&lane.join(karo_text::names::LANE_LOG), lines);
        (may_owe(common), dispatch_owed(common).is_some())
    };
    assert_eq!(both(&[batch("464-1")]), (false, false));
    let one = [batch("464-1"), review("464-1")];
    assert_eq!(both(&one), (true, true));
    assert_eq!(
        both(&[one.to_vec(), vec![event("464-1", "taken")]].concat()),
        (false, false)
    );
    assert_eq!(both(&[batch("464-1"), moved.to_string()]), (false, false));
    assert_eq!(
        both(&[one.to_vec(), vec![batch("464-2")]].concat()),
        (true, false)
    );
    assert_eq!(
        both(&[one.to_vec(), vec![event("464-1", "beside")]].concat()),
        (true, true)
    );
    assert_eq!(
        both(&[one.to_vec(), vec![batch("464-1")]].concat()),
        (false, false)
    );
    put(&lane.join(FINDINGS), &[event("464-1", "reviewed")]);
    assert_eq!(both(&one), (false, false));
}

// What awaits its review is kept by the log's growth: a second look reads the lines written since the first alone, and answers by them.
// A look that parsed the whole log again would add its length to every Stop under a hold.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn the_cheap_look_reads_only_what_the_log_gained() {
    let d = TempDir::new("s1909-may-owe");
    let common = d.path();
    let lane = karo_text::names::lane_dir(common);
    std::fs::create_dir_all(&lane).unwrap();
    let log = lane.join(karo_text::names::LANE_LOG);
    let owed = json!({"event": "owed", "batch": "464-1", "review": BUNDLE, "line": "l"});
    put(&log, &[owed.to_string()]);
    assert!(may_owe(common));
    // the first line's bytes changed where no look reads them again: the kept answer stands
    let taken = json!({"event": "taken", "batch": "464-1"}).to_string();
    let first = owed.to_string().replace("owed", "gone");
    put(&log, std::slice::from_ref(&first));
    assert!(may_owe(common));
    put(&log, &[first, taken]);
    assert!(!may_owe(common));
}
