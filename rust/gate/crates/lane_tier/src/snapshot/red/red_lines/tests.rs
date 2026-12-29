// What the reading of a run's red lines keeps, and what it never opens.

use super::*;

const SPAN: (&str, &str) = ("2026-12-25T10:00:00.000Z", "2026-12-25T10:20:00.000Z");

fn phase(code: i32, t0: &str, t1: &str) -> String {
    format!(r#"{{"ev":"Phase","step":"test","code":{code},"t0":"{t0}","t1":"{t1}","clone":"/c"}}"#)
}

// A clone's common directory with an empty event log directory, and that directory.
fn clone(name: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
    let dir = karo_os::tempdir::TempDir::new(name);
    let logs = dir.join(EVENTS_DIR);
    std::fs::create_dir_all(&logs).unwrap();
    (dir, logs)
}

// Sets when the log `file` was last written, `secs` after [`SPAN`] began.
fn written(file: &Path, secs: i64) {
    let began = karo_os::iso::parse(SPAN.0).unwrap();
    #[expect(clippy::cast_precision_loss, reason = "a few seconds")]
    let at = SystemTime::UNIX_EPOCH + Duration::from_secs_f64(began + secs as f64);
    let f = std::fs::File::options().append(true).open(file).unwrap();
    f.set_modified(at).unwrap();
}

// The event logs are read a line at a time and only the red Phase lines inside the span kept: all of the clone's logs parsed and
// held at once take the tier's runner past a gigabyte of memory until its next exec.
#[test]
fn only_the_red_phase_lines_inside_the_span_are_kept_from_the_event_logs() {
    let (dir, logs) = clone("check-red-events");
    let a = [
        phase(2, "T10", "T20"),
        phase(0, "T10", "T20"),
        phase(2, "T01", "T20"),
        phase(2, "T10", "T99"),
        phase(2, "T10", ""),
        r#"{"ev":"Tool","code":2,"t0":"T10","t1":"T20"}"#.to_owned(),
        r#"{"ev":"Phase","code":2,"t0":"T1"#.to_owned(),
        // a step that a signal stopped
        r#"{"ev":"Phase","code":143,"cut":true,"t0":"T11","t1":"T20"}"#.to_owned(),
    ];
    std::fs::write(logs.join("a.jsonl"), a.join("\n")).unwrap();
    std::fs::write(logs.join("b.jsonl"), phase(1, "T15", "T15")).unwrap();
    std::fs::write(logs.join("c.txt"), phase(2, "T10", "T20")).unwrap();
    let got = events(&dir, ("T05", "T50"));
    let codes: Vec<_> = got
        .iter()
        .map(|e| (e["code"].clone(), e["t0"].clone()))
        .collect();
    assert_eq!(codes, [(2.into(), "T10".into()), (1.into(), "T15".into())]);
    assert!(events(&dir.join("none"), ("T05", "T50")).is_empty());
}

// A log last written before the run began is not opened: read, its line would be kept. One written as the run began, its time a little
// behind the line's by the coarser clock, is.
#[test]
fn a_log_last_written_before_the_run_began_is_not_read() {
    let (dir, logs) = clone("check-red-old-logs");
    let row = phase(2, "2026-12-25T10:00:00.001Z", "2026-12-25T10:00:00.004Z");
    for (name, secs) in [("old.jsonl", -3600), ("edge.jsonl", -1), ("live.jsonl", 60)] {
        std::fs::write(logs.join(name), &row).unwrap();
        written(&logs.join(name), secs);
    }
    let read = written_since(&logs, SPAN.0);
    assert_eq!(read, [logs.join("edge.jsonl"), logs.join("live.jsonl")]);
    assert_eq!(events(&dir, SPAN).len(), 2);
    // a span that begins at no time leaves no log out
    assert_eq!(written_since(&logs, "T05").len(), 3);
}

// The run's lines are found wherever they stand in a log: before a stretch of older lines written late, and past a line of broken bytes,
// at which the reading once stopped.
#[test]
fn a_red_line_is_found_before_older_lines_and_past_broken_ones() {
    let (dir, logs) = clone("check-red-order");
    let old = phase(2, "2026-12-25T09:00:00Z", "2026-12-25T09:10:00Z");
    let one = phase(2, "2026-12-25T10:01:00Z", "2026-12-25T10:02:00Z");
    let two = phase(3, "2026-12-25T10:03:00Z", "2026-12-25T10:04:00Z");
    let mut log = format!("{old}\n{one}\n{old}\n{old}\n").into_bytes();
    log.extend(b"{\"ev\":\"Phase\xff\n");
    log.extend(two.into_bytes());
    std::fs::write(logs.join("a.jsonl"), log).unwrap();
    let codes: Vec<_> = events(&dir, SPAN)
        .iter()
        .map(|e| e["code"].clone())
        .collect();
    assert_eq!(codes, [2, 3]);
}

// Only a line that says its step ended before the run is dropped on its text; one written another way is left to the parse.
#[test]
fn a_line_is_dropped_unparsed_only_where_it_ended_before_the_run() {
    let old = phase(2, "2026-12-25T09:00:00Z", "2026-12-25T09:59:59.999Z");
    assert!(ended_before(&old, SPAN.0));
    assert!(!ended_before(&phase(2, "", SPAN.0), SPAN.0));
    assert!(!ended_before(&old.replace("\":\"", "\": \""), SPAN.0));
    assert!(!ended_before(r#"{"ev":"Phase","t1":"2026"#, SPAN.0));
}

// A log that cannot be opened has no lines, and stops nothing.
#[test]
fn a_log_that_cannot_be_opened_is_passed_over() {
    let (dir, _) = clone("check-red-none");
    assert!(red_lines(&dir.join("none.jsonl"), SPAN).is_empty());
}

// Would catch: the reds of a run that died with the external drive placed on the snapshot's changes, or another tree's reds dropped with
// them.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
#[test]
fn the_reds_of_a_run_the_drive_went_away_under_are_left_out() {
    let (dir, logs) = clone("check-red-drive");
    let a = [phase(2, "T10", "T20"), phase(3, "T21", "T30")];
    std::fs::write(logs.join("a.jsonl"), a.join("\n")).unwrap();
    let said = |tree: &str| serde_json::json!({"tree": tree, "t0": "T05", "t1": "T20"});
    let codes = || -> Vec<Value> {
        let got = events(&dir, ("T05", "T50"));
        got.iter().map(|e| e["code"].clone()).collect()
    };
    crate::tier::line(&dir, super::super::super::DRIVE_LOST, &said("/other")).unwrap();
    assert_eq!(codes(), [2, 3]);
    crate::tier::line(&dir, super::super::super::DRIVE_LOST, &said("/c")).unwrap();
    assert_eq!(codes(), [3]);
}
