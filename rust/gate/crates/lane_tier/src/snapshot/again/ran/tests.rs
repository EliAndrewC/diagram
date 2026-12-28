// What an attempt's row says it ran at, and what such a run held.

use serde_json::json;

use super::*;
use crate::snapshot::again::ran_at;

// Would catch a tip's or `develop`'s run told as the snapshot's, or a prefix that took another's answer told as run.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn each_attempt_s_row_names_the_commit_it_ran_at() {
    let log = [
        json!({"event": "snapshot", "snapshot": "s"}),
        json!({"event": "run", "snapshot": "s", "prefix": "p", "same": null, "attempt": "/a/check-1-p2.log"}),
        json!({"event": "spared", "snapshot": "s", "change": "x", "attempt": "/a/check-1-p2.log"}),
        json!({"event": "run", "snapshot": "s", "prefix": "q", "same": "p", "attempt": "/a/check-1-p3.log"}),
        json!({"event": "recheck", "snapshot": "s", "staging": "t", "attempt": "/a/check-1-r1-tip.log"}),
        json!({"event": "probe", "develop": "d", "attempt": "/a/check-1-develop.log"}),
        json!({"event": "asked-develop", "snapshot": "s", "develop": "d", "attempt": "/a/check-1-asked.log"}),
        json!({"event": "contested", "snapshot": "s", "change": "c", "attempt": "/a/check-1-c1.log"}),
        json!({"event": "rerun", "snapshot": "s", "prefix": "a case", "attempt": "/a/check-1-again.log"}),
    ];
    let log = log.map(|mut r| {
        r["id"] = json!("check-1");
        r
    });
    let sha = |file: &str| at(&log, "check-1", Path::new(&format!("/a/{file}.log"))).map(|r| r.sha);
    for (file, commit) in [
        ("check-1", "s"),
        ("check-1-p2", "p"),
        ("check-1-p3", "p"),
        ("check-1-r1-tip", "t"),
        ("check-1-develop", "d"),
        ("check-1-asked", "d"),
        ("check-1-c1", "c"),
        ("check-1-again", "s"),
    ] {
        assert_eq!(sha(file).as_deref(), Some(commit), "{file}");
    }
    assert_eq!(sha("check-1-p9"), None);
}

// Would catch a mend applied on the prefix, or one taken out of it, read by the prefix's commit alone.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_run_holds_what_was_applied_on_it_and_not_what_was_taken_out() {
    let row = json!({"event": "run", "prefix": "prefix", "repaired": ["one"], "cured": ["two"], "without": "three"});
    let ran = ran(&row).unwrap();
    let held = |commit: &str| ran.held(Path::new("/"), commit);
    assert!(held("one") && held("two") && !held("three") && !held("four"));
    assert_eq!(
        ran_at(Some(&ran)),
        "at prefix with one and two applied with three taken out"
    );
    assert_eq!(ran_at(None), "at a commit the lane's log does not name");
}
