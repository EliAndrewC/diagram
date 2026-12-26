// The glyph hour on scratch repositories: the active feature, its start and reopening, the landing mark, the batch.

use l7r_gate_core::ci::fixtures::task_files;
use serde_json::{json, Value};

use super::super::readings::tests::{stub, HAMLET};
use super::super::tests::{bare, commit, events, feature, put, real_repo};
use super::*;
use std::path::Path;

// Each test reads an environment of its own, never the session's exports: the readers below shadow the crate's.
fn own(root: &Path) -> Rooted {
    Rooted::with(root, &[])
}

fn active_feature(root: &Path) -> String {
    super::active_feature(&own(root), &stub(root))
}

fn glyph_due(root: &Path, units: &[Unit], at: Option<f64>) -> (Vec<Unit>, Vec<(Unit, String)>) {
    super::glyph_due(&own(root), units, at, &stub(root))
}

fn mark_landing(root: &Path, on: bool) {
    super::mark_landing(&own(root), on);
}

fn glyph_cli(root: &Path, slug: &str, gate: bool, escaped: bool) -> (i32, String) {
    super::glyph_cli(&own(root), slug, gate, escaped, &stub(root))
}

fn feature_start(root: &Path, feature: &str) -> Option<f64> {
    super::feature_start(root, feature, &stub(root))
}

fn glyph_unit() -> Unit {
    Unit {
        check: "glyph-check".to_owned(),
        subject: "well".to_owned(),
        on: "m".to_owned(),
        occasion: "x".to_owned(),
    }
}

fn clock(root: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root.join(".git").join(CLOCK)).unwrap()).unwrap()
}

// Asserts GLYPH_CHECK_HOURLY.landing_due.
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

// Asserts GLYPH_CHECK_HOURLY.hour_from_reopening.
#[test]
fn the_start_is_the_first_event_or_the_last_reopening() {
    let r = bare("start");
    assert_eq!(first_event(&r, "900-x"), None);
    assert_eq!(feature_start(&r, "900-x"), None);
    put(
        &r,
        ".git/l7r-events/900-x.jsonl",
        "{\"t\": \"1970-01-01T00:01:00Z\"}\n{\"t\": 5}\n",
    );
    assert_eq!(first_event(&r, "900-x"), Some(60.0));
    assert_eq!(feature_start(&r, "900-x"), Some(60.0));
    // reopened after its first event, or before it
    let reopened_at = |at: f64| {
        let by = Readings {
            reopened: Box::new(move |f, since| {
                assert_eq!((f, since), ("900-x", 60.0));
                Some(at)
            }),
            ..stub(&r)
        };
        super::feature_start(&r, "900-x", &by)
    };
    assert_eq!(reopened_at(90.0), Some(90.0));
    assert_eq!(reopened_at(30.0), Some(60.0));
    put(&r, ".git/l7r-events/900-y.jsonl", "not json\n");
    assert_eq!(first_event(&r, "900-y"), None);
}

// A line that marks no event is never the feature's start: a `Phase` line, or a background run's `BgEnd`, written first in the log is
// passed over for the first event, and a log of those alone has no start.
// Asserts GLYPH_CHECK_HOURLY.hour_from_reopening.
#[test]
fn a_phase_or_a_bgend_line_is_never_the_feature_s_start() {
    let r = bare("start-aside");
    put(
        &r,
        ".git/l7r-events/900-x.jsonl",
        "{\"ev\": \"Phase\", \"t\": \"1970-01-01T00:00:30Z\"}\n{\"ev\": \"BgEnd\", \"t\": \"1970-01-01T00:00:40Z\"}\n\
         {\"ev\": \"PreToolUse\", \"t\": \"1970-01-01T00:01:00Z\"}\n",
    );
    assert_eq!(first_event(&r, "900-x"), Some(60.0));
    put(
        &r,
        ".git/l7r-events/900-y.jsonl",
        "{\"ev\": \"Phase\", \"t\": \"1970-01-01T00:00:30Z\"}\n",
    );
    assert_eq!(first_event(&r, "900-y"), None);
}

// The log can be tens of megabytes and every Agent call asks for the start, so it is read only as far as its first event. Bytes past
// that which are not UTF-8, and which a reader of the whole file could not take, do not move the answer.
#[test]
fn the_start_reads_the_log_only_to_its_first_event() {
    let r = bare("start-first-line");
    let path = r.join(".git/l7r-events/900-x.jsonl");
    put(&r, ".git/l7r-events/900-x.jsonl", "");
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
// Asserts GLYPH_CHECK_HOURLY.hour_from_reopening.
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

// Asserts GLYPH_CHECK_HOURLY.landing_due.
#[test]
fn the_landing_mark_names_its_feature() {
    let r = bare("landing");
    assert!(!landing(&r, ""));
    mark_landing(&r, true);
    assert!(landing(&r, ""));
    assert!(!landing(&r, "900-x"));
    let mark: Value =
        serde_json::from_str(&std::fs::read_to_string(r.join(".git/glyph-landing")).unwrap())
            .unwrap();
    assert_eq!(mark["feature"], json!(""));
    mark_landing(&r, false);
    assert!(!landing(&r, ""));
    let nowhere = super::super::tests::dir("nogit");
    assert!(!landing(&nowhere, ""));
    mark_landing(&nowhere, true);
    assert!(!nowhere.join(".git").exists());
}

// Every tree shares the git common directory the marks are in, so one feature's refused push, or its clean one, leaves another's mark
// as it was: with one mark for all, the second refusal overwrote the first and any clean push ended both. The second feature is closed,
// as most are at their push.
// Asserts GLYPH_CHECK_HOURLY.landing_due.
#[test]
fn a_feature_s_landing_is_ended_by_its_own_clean_push_alone() {
    let r = bare("landing-each");
    let u = glyph_unit();
    let at = |name: &str, tasks: &str| {
        feature(&r, name, tasks);
        events(&r, name, &[(600, "PreToolUse", false)]);
    };
    let due = || glyph_due(&r, std::slice::from_ref(&u), None).0.len();
    at("900-x", "- [ ] T1\n");
    mark_landing(&r, true);
    at("901-y", "- [x] T1\n");
    assert_eq!(due(), 0);
    mark_landing(&r, true);
    assert_eq!(due(), 1);
    at("900-x", "- [ ] T1\n");
    assert_eq!(due(), 1);
    mark_landing(&r, false);
    assert_eq!(due(), 0);
    at("901-y", "- [x] T1\n");
    assert_eq!(due(), 1);
    // work of no feature has a mark of its own
    std::fs::remove_file(r.join(".tooling/feature.json")).unwrap();
    assert_eq!(due(), 0);
    mark_landing(&r, false);
    at("901-y", "- [x] T1\n");
    assert_eq!(due(), 1);
    // closed since its refusal, the feature's push still ends its own
    at("900-x", "- [ ] T1\n");
    mark_landing(&r, true);
    at("900-x", "- [x] T1\n");
    mark_landing(&r, false);
    at("900-x", "- [ ] T1\n");
    assert_eq!(due(), 0);
}

// Asserts GLYPH_CHECK_HOURLY.due_on_hour.
// Asserts GLYPH_CHECK_HOURLY.batch_together.
// Asserts GLYPH_CHECK_HOURLY.landing_due.
#[test]
fn a_glyph_unit_is_due_on_the_hour_in_its_batch_or_at_landing() {
    let r = bare("due");
    let u = glyph_unit();
    let other = Unit {
        check: "settlement-review".to_owned(),
        ..glyph_unit()
    };
    assert_eq!(
        glyph_due(&r, std::slice::from_ref(&other), None),
        (Vec::new(), Vec::new())
    );
    // no feature: waits for the landing
    let (due, waiting) = glyph_due(&r, std::slice::from_ref(&u), None);
    assert!(due.is_empty() && waiting[0].1 == "at landing");
    mark_landing(&r, true);
    assert_eq!(
        glyph_due(&r, std::slice::from_ref(&u), None).0,
        vec![u.clone()]
    );
    mark_landing(&r, false);
    feature(&r, "900-x", "- [ ] T1\n");
    events(&r, "900-x", &[(600, "PreToolUse", false)]);
    let (due, waiting) = glyph_due(&r, std::slice::from_ref(&u), None);
    assert!(due.is_empty());
    assert!(waiting[0].1.starts_with("at ") && waiting[0].1.len() == 8);
    let t = now();
    assert_eq!(
        glyph_due(&r, std::slice::from_ref(&u), Some(t + 3600.0))
            .0
            .len(),
        1
    );
    // an open batch keeps its units due until dispatched
    put(
        &r,
        ".git/glyph-clock.json",
        &json!({"900-x": {"batch_at": int_of(t) - 60, "batch": [u.slug()]}}).to_string(),
    );
    assert_eq!(glyph_due(&r, std::slice::from_ref(&u), None).0.len(), 1);
    put(
        &r,
        ".git/pairing-state.json",
        &json!({"dispatched": {u.slug(): {"at": t}}}).to_string(),
    );
    assert!(glyph_due(&r, std::slice::from_ref(&u), None).0.is_empty());
}

// The gate's answers for a unit not owed, not a glyph check, escaped or not yet due.
// Asserts GLYPH_CHECK_HOURLY.early_refused.
// Asserts GLYPH_CHECK_HOURLY.other_checks_unheld.
#[test]
fn the_gate_passes_a_unit_not_owed_another_check_or_an_escape_and_holds_one_not_due() {
    let r = bare("gate");
    put(&r, ".git/owed", HAMLET);
    let slug = "glyph-check--well--m";
    assert_eq!(
        glyph_cli(&r, "glyph-check--nope", true, false),
        (0, String::new())
    );
    assert_eq!(
        glyph_cli(&r, "settlement-review--m", true, false),
        (0, String::new())
    );
    assert_eq!(glyph_cli(&r, slug, true, true), (0, String::new()));
    let (code, said) = glyph_cli(&r, slug, true, false);
    assert_eq!(code, 1);
    assert!(said.contains("due at landing"));
}

// Asserts GLYPH_CHECK_HOURLY.batch_together.
#[test]
fn a_dispatch_on_the_hour_or_escaped_opens_a_batch() {
    let r = bare("batch");
    put(&r, ".git/owed", HAMLET);
    let slug = "glyph-check--well--m";
    // no feature: a dispatch opens nothing
    assert_eq!(glyph_cli(&r, slug, false, true), (0, String::new()));
    assert!(!r.join(".git").join(CLOCK).exists());
    feature(&r, "900-x", "- [ ] T1\n");
    events(&r, "900-x", &[(600, "PreToolUse", false)]);
    assert_eq!(glyph_cli(&r, slug, false, false), (0, String::new()));
    assert!(!r.join(".git").join(CLOCK).exists() || clock(&r)["900-x"].get("batch").is_none());
    assert_eq!(glyph_cli(&r, slug, false, true), (0, String::new()));
    assert_eq!(clock(&r)["900-x"]["batch"], json!([slug]));
}

// On the hour the gate passes and a plain dispatch opens the batch.
// Asserts GLYPH_CHECK_HOURLY.batch_together.
#[test]
fn on_the_hour_a_plain_dispatch_opens_the_batch() {
    let r = bare("batch-hour");
    put(&r, ".git/owed", HAMLET);
    let slug = "glyph-check--well--m";
    feature(&r, "900-x", "- [ ] T1\n");
    events(&r, "900-x", &[(7200, "PreToolUse", false)]);
    assert!(!r.join(".git").join(CLOCK).exists());
    assert_eq!(glyph_cli(&r, slug, true, false), (0, String::new()));
    assert_eq!(glyph_cli(&r, slug, false, false), (0, String::new()));
    assert_eq!(clock(&r)["900-x"]["batch"], json!([slug]));
    let nogit = super::super::tests::dir("nogit-batch");
    open_batch(&own(&nogit), &[glyph_unit()], 1.0, &stub(&nogit));
}

// The tests kept on the real program, each saying why no value stands in for it.
mod e2e {
    use super::*;

    // on real `git`: the walk's own reading, `git log` of the feature's directory and its state at each commit; and the answer kept in
    // the clock under the newest commit, read again from there
    // Asserts GLYPH_CHECK_HOURLY.hour_from_reopening.
    #[test]
    fn a_reopening_is_read_from_the_history_once_and_kept_by_its_newest_commit() {
        let r = real_repo("reopen");
        assert_eq!(last_reopening(&r, "900-x", 0.0), None, "no commit to it");
        task_files(&r.join("specs/open/features/900-x"), "- [x] T1\n");
        commit(&r, "closed");
        task_files(&r.join("specs/open/features/900-x"), "- [x] T1\n- [ ] T2\n");
        commit(&r, "reopened");
        let older = r#"{"900-x": {"reopened": {"key": "an older commit", "at": 1}}}"#;
        put(&r, ".git/glyph-clock.json", older);
        let at = last_reopening(&r, "900-x", 0.0);
        assert!((at.unwrap() - now()).abs() < 600.0, "{at:?}");
        let mut kept = clock(&r);
        assert_eq!(kept["900-x"]["reopened"]["at"], json!(at));
        // the newest commit's answer is the clock's, no walk
        kept["900-x"]["reopened"]["at"] = json!(5.0);
        put(&r, ".git/glyph-clock.json", &kept.to_string());
        assert_eq!(last_reopening(&r, "900-x", 0.0), Some(5.0));
    }
}
