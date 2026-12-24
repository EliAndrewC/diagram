use super::text;
use l7r_base::tempdir::TempDir;

const TAKE: &str = "{\"event\":\"take-main\",\"main\":\"m\"}\n";
const BATCH: &str = "{\"event\":\"batch\",\"batch\":\"lane-1\"}\n";
const SNAPSHOT: &str = "{\"event\":\"snapshot\",\"tier\":\"check\",\"id\":\"check-1\"}\n";
const KNOB: &str = "{\"event\":\"knob\"}\n";

// The end of the log is read, whole lines alone, and more of it only while the newest batch, take of main or snapshot stands further back.
#[test]
fn the_log_s_end_is_read_back_to_the_newest_line_of_each_kind() {
    let t = TempDir::new("segment-recent");
    let log = t.path().join("lane.jsonl");
    let old = KNOB.repeat(500);
    let newest = format!("{TAKE}{BATCH}{SNAPSHOT}");
    std::fs::write(&log, format!("{old}{newest}")).unwrap();
    let read = text(&log, 200);
    assert!(read.len() <= 200 && read.starts_with('{') && read.ends_with(&newest));
    // the batch 2,000 bytes back, as while validation is off: read back to it, and not to the log's start
    let since = KNOB.repeat(100);
    std::fs::write(&log, format!("{old}{BATCH}{since}{TAKE}{SNAPSHOT}")).unwrap();
    let read = text(&log, 200);
    assert!(read.contains(BATCH) && read.len() < 4_000, "{}", read.len());
    // a tier's own batch line is no validation batch: with none in the log, all of it is read
    let tier = "{\"event\":\"batch\",\"tier\":\"check\"}\n";
    let all = format!("{old}{tier}{TAKE}{SNAPSHOT}");
    std::fs::write(&log, &all).unwrap();
    assert_eq!(text(&log, 200), all);
}

// A log cut inside its only line gives nothing of that line, and a missing one nothing at all.
#[test]
fn a_log_missing_or_of_one_long_line_is_read_whole_or_as_nothing() {
    let t = TempDir::new("segment-recent-none");
    let log = t.path().join("lane.jsonl");
    assert_eq!(text(&log, 200), "");
    let long = format!("{{\"event\":\"owed\",\"line\":\"{}\"}}", "x".repeat(900));
    std::fs::write(&log, &long).unwrap();
    assert_eq!(text(&log, 200), long);
}
