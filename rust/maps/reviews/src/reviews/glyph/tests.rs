// The glyph hour on scratch repositories: the landing mark, the batch.

use serde_json::{json, Value};

use super::super::readings::tests::{stub, HAMLET};
use super::super::tests::{bare, events, feature, put};
use super::*;
use std::path::Path;

// Each test reads an environment of its own, never the session's exports: the readers below shadow the crate's.
fn own(root: &Path) -> Rooted {
    Rooted::with(root, &[])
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

// A reopening starts the hour again: a unit of a feature worked for two hours waits where the feature was reopened a minute ago.
// Asserts GLYPH_CHECK_HOURLY.hour_from_reopening.
#[test]
fn the_hour_counts_from_the_last_reopening() {
    let r = bare("reopened-hour");
    feature(&r, "900-x", "- [ ] T1\n");
    events(&r, "900-x", &[(7200, "PreToolUse", false)]);
    let due = |by: &Readings| {
        super::glyph_due(&own(&r), &[glyph_unit()], None, by)
            .0
            .len()
    };
    assert_eq!(due(&stub(&r)), 1);
    let by = Readings {
        reopened: Box::new(|_, _| Some(now() - 60.0)),
        ..stub(&r)
    };
    assert_eq!(due(&by), 0);
}
