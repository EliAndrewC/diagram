//! `measurement_recorded` (483 T48, from the third trial's quiz of 2026-12-12: `TEXTS_CAP`'s `"measurement": null` beside the
//! code's "measured 2026-11-27" sizing comment made a reader answer "neither researched nor measured", confidently wrong): a new-layout
//! ident's value whose measurement is null while its code's comment or a history.md bullet naming it says it was measured is
//! refused, and a measurement naming no line of `measurements.jsonl` is refused.

use std::path::Path;

use super::super::DIR;
use super::layouts::{new_ident, new_json};
use super::{refused, run};
use crate::checks::tests::{put, repo};

const RULE: &str = "(docs/process/process-format.md `measurement_recorded`)";

/// `NEW_RULE` passing, its one value `CAP` held at `lib/cap.rs` under `comment`, its measurement `measurement` (a JSON text).
fn with_value(name: &str, comment: &str, measurement: &str) -> l7r_shared::tempdir::TempDir {
    let root = repo(name);
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        "lib/cap.rs",
        &format!("use x;\n{comment}\n#[allow(dead_code)]\npub const CAP: u64 = 4 << 20;\n"),
    );
    refs(&root);
    let mut v: serde_json::Value = serde_json::from_str(&new_json()).unwrap();
    v["values"] = serde_json::json!([{"name": "CAP", "value": 4, "date": "2026-12-07", "measurement": serde_json::from_str::<serde_json::Value>(measurement).unwrap(), "at": "lib/cap.rs:CAP#1"}]);
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    refs(&root);
    root
}

fn refs(root: &Path) {
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
}

fn passes(root: &Path) {
    let out = run(root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_null_measurement_beside_a_comment_saying_measured_is_refused() {
    let root = with_value(
        "pm-code",
        "/// A GUESS. WHY: one pass kept 728 KB, measured 2026-11-27,\n// so the cap holds five.",
        "null",
    );
    let out = run(&root, &[]);
    refused(&out, "NEW_RULE/ident.json: value 1 (CAP) has measurement null, but lib/cap.rs's comment at CAP says it was measured");
    assert!(out.stderr.contains(RULE), "{}", out.stderr);
    // a comment saying it was not measured, or saying nothing of it, passes
    put(
        &root,
        "lib/cap.rs",
        "/// A GUESS, never measured; nor unmeasured.\npub const CAP: u64 = 4 << 20;\n",
    );
    refs(&root);
    passes(&root);
    put(
        &root,
        "lib/cap.rs",
        "/// A GUESS, not measured.\npub const CAP: u64 = 4 << 20;\n",
    );
    refs(&root);
    passes(&root);
}

#[test]
fn a_null_measurement_beside_a_history_bullet_saying_measured_is_refused() {
    let root = with_value("pm-history", "/// A GUESS.", "null");
    passes(&root);
    let history = "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: the choice.\n- **Rejected**: no cap: one pass kept\n  728 KB, measured 2026-11-27, against `CAP`.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n";
    put(&root, &format!("{DIR}/NEW_RULE/history.md"), history);
    refs(&root);
    refused(&run(&root, &[]), "NEW_RULE/ident.json: value 1 (CAP) has measurement null, but history.md's bullet naming `CAP` says it was measured");
    // a bullet saying measured that names another value, or one naming it that says nothing of a measurement, passes
    let history = "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: `CAP`, a GUESS.\n- **Rejected**: `OTHER` measured 2026-11-27.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n";
    put(&root, &format!("{DIR}/NEW_RULE/history.md"), history);
    refs(&root);
    passes(&root);
}

#[test]
fn a_measurement_must_name_a_recorded_line_of_measurements_jsonl() {
    let root = with_value("pm-line", "/// Measured 2026-11-27: 728 KB a pass.", "2");
    refused(&run(&root, &[]), "NEW_RULE/ident.json: value 1 (CAP) has measurement 2, which names no line of measurements.jsonl holding a date and a command");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements.jsonl"),
        "{\"date\":\"2026-11-27\",\"command\":\"du\"}\nnot json\n",
    );
    refused(&run(&root, &[]), "has measurement 2, which names no line");
    put(&root, &format!("{DIR}/NEW_RULE/measurements.jsonl"), "{\"date\":\"2026-11-27\",\"command\":\"du\"}\n{\"date\":\"2026-11-27\",\"command\":\"ls | wc -l\"}\n");
    passes(&root);
    let root = with_value("pm-form", "/// A GUESS.", "\"line 1\"");
    refused(
        &run(&root, &[]),
        "has measurement \"line 1\", which names no line",
    );
}

#[test]
fn a_value_whose_code_cannot_be_read_is_judged_by_its_history_alone() {
    let root = with_value("pm-missing", "/// A GUESS.", "null");
    put(&root, "lib/cap.rs", "pub const OTHER: u64 = 1;\n");
    refs(&root);
    passes(&root);
    std::fs::remove_file(root.join("lib/cap.rs")).unwrap();
    refs(&root);
    passes(&root);
    let mut v: serde_json::Value = serde_json::from_str(&new_json()).unwrap();
    v["values"] = serde_json::json!([{"name": "CAP", "value": 4, "date": "2026-12-07", "measurement": null, "at": "no colon"}, {"name": "CAP"}, {"measurement": 9}]);
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    refs(&root);
    let out = run(&root, &[]);
    assert!(
        !out.stderr.contains("measurement_recorded"),
        "{}",
        out.stderr
    );
}
