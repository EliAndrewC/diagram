// The feature's clock on scratch repositories: the active feature, its first event and its reopening.

use karo_gate_core::ci::fixtures::task_files;

use super::super::now;
use super::super::tests::{bare, commit, feature, put, real_repo};
use super::*;

// Each test reads an environment of its own, never the session's exports: the readers below shadow the crate's.
fn active_feature(root: &Path) -> String {
    super::active_feature(
        &Rooted::with(root, &[]),
        &super::super::readings::tests::state_of,
    )
}

fn feature_start(root: &Path, feature: &str) -> Option<f64> {
    super::feature_start(root, feature, &|_, _| None)
}

fn clock(root: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(".git").join(CLOCK)).unwrap()).unwrap()
}

// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn the_active_feature_is_the_open_one_the_pointer_names() {
    let r = bare("active");
    assert_eq!(active_feature(&r), "");
    feature(&r, "900-x", "- [ ] T1\n");
    assert_eq!(active_feature(&r), "900-x");
    let c = bare("closed");
    feature(&c, "901-y", "- [x] T1\n");
    assert_eq!(active_feature(&c), "");
    let n = bare("nospec");
    put(
        &n,
        ".tooling/feature.json",
        r#"{"feature_directory": "specs/open/features/902-z"}"#,
    );
    assert_eq!(active_feature(&n), "");
}

// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn the_start_is_the_first_event_or_the_last_reopening() {
    let r = bare("start");
    assert_eq!(first_event(&r, "900-x"), None);
    assert_eq!(feature_start(&r, "900-x"), None);
    put(
        &r,
        ".git/karo-events/900-x.jsonl",
        "{\"t\": \"1970-01-01T00:01:00Z\"}\n{\"t\": 5}\n",
    );
    assert_eq!(first_event(&r, "900-x"), Some(60.0));
    assert_eq!(feature_start(&r, "900-x"), Some(60.0));
    // reopened after its first event, or before it
    let reopened_at = |at: f64| {
        super::feature_start(&r, "900-x", &move |f, since| {
            assert_eq!((f, since), ("900-x", 60.0));
            Some(at)
        })
    };
    assert_eq!(reopened_at(90.0), Some(90.0));
    assert_eq!(reopened_at(30.0), Some(60.0));
    put(&r, ".git/karo-events/900-y.jsonl", "not json\n");
    assert_eq!(first_event(&r, "900-y"), None);
}

// A line that marks no event is never the feature's start: a `Phase` line, or a background run's `BgEnd`, written first in the log is
// passed over for the first event, and a log of those alone has no start.
// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn a_phase_or_a_bgend_line_is_never_the_feature_s_start() {
    let r = bare("start-aside");
    put(
        &r,
        ".git/karo-events/900-x.jsonl",
        "{\"ev\": \"Phase\", \"t\": \"1970-01-01T00:00:30Z\"}\n{\"ev\": \"BgEnd\", \"t\": \"1970-01-01T00:00:40Z\"}\n\
         {\"ev\": \"PreToolUse\", \"t\": \"1970-01-01T00:01:00Z\"}\n",
    );
    assert_eq!(first_event(&r, "900-x"), Some(60.0));
    put(
        &r,
        ".git/karo-events/900-y.jsonl",
        "{\"ev\": \"Phase\", \"t\": \"1970-01-01T00:00:30Z\"}\n",
    );
    assert_eq!(first_event(&r, "900-y"), None);
}

// The log can be tens of megabytes and every Agent call asks for the start, so it is read only as far as its first event. Bytes past
// that which are not UTF-8, and which a reader of the whole file could not take, do not move the answer.
// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn the_start_reads_the_log_only_to_its_first_event() {
    let r = bare("start-first-line");
    let path = r.join(".git/karo-events/900-x.jsonl");
    put(&r, ".git/karo-events/900-x.jsonl", "");
    let mut bytes = b"{\"ev\": \"Phase\", \"t\": \"1970-01-01T00:00:30Z\"}\n{\"t\": \"1970-01-01T00:01:00Z\"}\n".to_vec();
    bytes.extend_from_slice(b"\xff\xfe not text\n");
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(first_event(&r, "900-x"), Some(60.0));
    // a first line that is not text cannot be parsed: no start
    std::fs::write(&path, b"\xff\n{\"t\": \"1970-01-01T00:01:00Z\"}\n").unwrap();
    assert_eq!(first_event(&r, "900-x"), None);
    // a last line with no newline is read as one, and a blank line is unparseable
    std::fs::write(&path, b"{\"t\": \"1970-01-01T00:01:00Z\"}").unwrap();
    assert_eq!(first_event(&r, "900-x"), Some(60.0));
    std::fs::write(&path, b"\n{\"t\": \"1970-01-01T00:01:00Z\"}\n").unwrap();
    assert_eq!(first_event(&r, "900-x"), None);
}

// The reopening read from the feature's changes, newest first, their states given: the commit after which the feature is open again
// where the change before it left it closed.
// Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
#[test]
fn a_reopening_is_the_commit_after_which_the_feature_is_open_again() {
    let log = "d 400\nc 300\nb 200\na 100\n";
    let read = |states: [&'static str; 4], since: f64| {
        reopening(log, since, |h| states["dcba".find(h).unwrap()])
    };
    // filed, closed, reopened, worked
    assert_eq!(read(["open", "open", "closed", "open"], 0.0), Some(300.0));
    let pending = "done - GM review pending";
    assert_eq!(read(["open", pending, "open", "open"], 0.0), Some(400.0));
    // never closed; closed at its newest; a newer change whose state cannot be read
    assert_eq!(read(["open"; 4], 0.0), None);
    assert_eq!(read(["closed", "open", "open", "open"], 0.0), None);
    assert_eq!(read(["", "closed", "open", "open"], 0.0), None);
    // the walk stops at a change older than the feature's first event
    assert_eq!(read(["open", "open", "closed", "open"], 350.0), None);
    assert_eq!(reopening("", 0.0, |_| "open"), None);
    // a clock entry that is not an object is replaced
    let mut c = Map::new();
    c.insert("900-x".to_owned(), json!(3));
    entry(&mut c, "900-x").insert("k".to_owned(), json!(1));
    assert_eq!(c["900-x"], json!({"k": 1}));
}

// The tests kept on the real program, each saying why no value stands in for it.
mod e2e {
    use super::*;

    // on real `git`: the walk's own reading, `git log` of the feature's directory and its state at each commit; and the answer kept in
    // the clock under the newest commit, read again from there
    // Asserts SESSION_STEPS_BACK_HOURLY.hour_of_work.
    #[test]
    fn a_reopening_is_read_from_the_history_once_and_kept_by_its_newest_commit() {
        let r = real_repo("reopen");
        assert_eq!(last_reopening(&r, "900-x", 0.0), None, "no commit to it");
        task_files(&r.join("specs/open/features/900-x"), "- [x] T1\n");
        commit(&r, "closed");
        task_files(&r.join("specs/open/features/900-x"), "- [x] T1\n- [ ] T2\n");
        commit(&r, "reopened");
        let older = r#"{"900-x": {"reopened": {"key": "an older commit", "at": 1}}}"#;
        put(&r, ".git/feature-clock.json", older);
        let at = last_reopening(&r, "900-x", 0.0);
        assert!((at.unwrap() - now()).abs() < 600.0, "{at:?}");
        let mut kept = clock(&r);
        assert_eq!(kept["900-x"]["reopened"]["at"], json!(at));
        // the newest commit's answer is the clock's, no walk
        kept["900-x"]["reopened"]["at"] = json!(5.0);
        put(&r, ".git/feature-clock.json", &kept.to_string());
        assert_eq!(last_reopening(&r, "900-x", 0.0), Some(5.0));
    }
}
