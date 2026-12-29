#![expect(clippy::float_cmp, reason = "the fixture's exact epoch values")]

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{
    aside, asked_feature, batch_triggers, blocking, blocking_for, cascade, cascade_state, cited,
    closed, continues, epoch_iso, feature_dir, feature_dir_from, iso_seconds, lapsed, owed,
    plan_tree, pop_owed, pop_ruled, refusal, reversal, round_no, ruled as is_ruled, ruled_anywhere,
    rulings, spec_dirs, trip, trip_as, unit_of, Who, LANE_FEATURE, RULED,
};
use crate::checks::{common_dir, OWED};
use karo_os::iso::epoch;
use karo_os::testkit::memory_clone_at as clone_at;
use karo_text::builder_pool::{self, Tree};
use karo_text::pyjson::py_text;

fn ruled(root: &Path, rows: &[Value]) {
    let body: String = rows.iter().map(|r| r.to_string() + "\n").collect();
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        format!("{body}not json\n{{\"no\": \"trigger\"}}\n"),
    )
    .unwrap();
}

fn owe(root: &Path, map: &Value) {
    std::fs::write(common_dir(root).join(OWED), map.to_string()).unwrap();
}

#[test]
fn the_feature_is_read_in_its_order() {
    let d = clone_at("feature");
    std::fs::create_dir_all(d.join("specs/open/features/414-a")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/415-b")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/415-c")).unwrap();
    assert_eq!(
        asked_feature(&d, "ask:414-round3"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(
        asked_feature(&d, "round:x|plan:414-a#T1@3"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(
        asked_feature(&d, "round:x|spec:414-a#1@3"),
        Some(d.join("specs/open/features/414-a"))
    );
    // a spec review's round names its feature as the review-round guard writes it: its ruling is filed there, so read there
    assert_eq!(
        asked_feature(&d, "round:spec-fidelity|414-a#1@6"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(asked_feature(&d, "ask:415-x"), None);
    assert_eq!(asked_feature(&d, "ask:9x"), None);
    // a subject naming its feature behind a word - the lane's `lane-<feature>-<task>`, the session's `spec-463-T028` - names it too; a lane
    // batch's own number (`lane-24-fixup`, `lane-130-end`) is no feature: only a task after it makes one
    assert_eq!(
        asked_feature(&d, "ask:lane-414-T043"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(
        asked_feature(&d, "ask:spec-414-T028-T029"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(asked_feature(&d, "ask:lane-414-end"), None);
    assert_eq!(asked_feature(&d, "ask:lane-414-t25"), None);
    assert_eq!(asked_feature(&d, "ask:lane-124-fixup"), None);
    // any number of words may stand before it
    for subject in [
        "ask:lane-done-414-T1",
        "ask:glyph-occasions-emit-414-T351",
        "ask:glyph-pass-carried-cell-fix-414-T351",
    ] {
        let (got, want) = (
            asked_feature(&d, subject),
            Some(d.join("specs/open/features/414-a")),
        );
        assert_eq!(got, want, "{subject}");
    }
    assert_eq!(asked_feature(&d, "ask:lane-24-414-fixup"), None);
    // a lane batch's own ask (`ask:lane-254-closing`) is the lane's record, its feature's directory where the tree has one, never the
    // active feature's
    std::fs::create_dir_all(d.join(format!("specs/open/features/{LANE_FEATURE}-lane"))).unwrap();
    let lane = Some(d.join(format!("specs/open/features/{LANE_FEATURE}-lane")));
    for subject in [
        "ask:lane-254-closing",
        "ask:lane-24-414-fixup",
        "ask:lane-T301",
    ] {
        assert_eq!(asked_feature(&d, subject), lane, "{subject}");
    }
    assert_eq!(
        asked_feature(&d, "ask:lane-414-T043"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(asked_feature(&d, "ask:lanes-254"), None);
    assert_eq!(
        feature_dir_from(&d, "ask:lane-254-closing", "", "415-b"),
        lane
    );
    std::fs::remove_dir_all(d.join(format!("specs/open/features/{LANE_FEATURE}-lane"))).unwrap();
    assert_eq!(
        feature_dir_from(&d, "ask:414-q", "", ""),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(
        feature_dir_from(&d, "", "specs/mine/", ""),
        Some(d.join("specs/mine"))
    );
    assert_eq!(
        feature_dir_from(&d, "", "", "/414-a/"),
        Some(d.join("specs/open/features/414-a"))
    );
    assert_eq!(
        feature_dir_from(&d, "ask:999-z", "", "no-such"),
        Some(d.join("specs/open/features/999-x"))
    );
    std::fs::remove_file(d.join(".tooling/feature.json")).unwrap();
    assert_eq!(feature_dir_from(&d, "", "", ""), None);
    std::fs::write(d.join(".tooling/feature.json"), "{}").unwrap();
    assert_eq!(feature_dir_from(&d, "", "", ""), None);
    std::fs::write(d.join(".tooling/feature.json"), "x").unwrap();
    assert_eq!(feature_dir(&d, ""), None);
    assert_eq!(
        spec_dirs(Path::new("/nonexistent"), "4"),
        Vec::<PathBuf>::new()
    );
}

#[test]
fn the_feature_pointers_are_the_test_threads_own() {
    // `feature_dir` reads its two pointers through `karo_text::env`, the test thread's own map, so a session's exported
    // `KARO_FEATURE_DIRECTORY` (a page session's) never reaches a test, and a test that names one sees exactly it
    use karo_text::env::{set, unset};
    let d = clone_at("feature-env");
    std::fs::create_dir_all(d.join("specs/open/features/414-a")).unwrap();
    std::fs::write(d.join(".tooling/feature.json"), "x").unwrap();
    assert_eq!(feature_dir(&d, ""), None);
    set("SPECIFY_FEATURE", "414-a");
    assert_eq!(
        feature_dir(&d, ""),
        Some(d.join("specs/open/features/414-a"))
    );
    set("KARO_FEATURE_DIRECTORY", "specs/mine/");
    assert_eq!(feature_dir(&d, ""), Some(d.join("specs/mine")));
    unset("KARO_FEATURE_DIRECTORY");
    unset("SPECIFY_FEATURE");
    assert_eq!(feature_dir(&d, ""), None);
}

#[test]
fn rulings_and_owed_triggers_read_back() {
    let d = clone_at("rulings");
    assert!(owed(&d).is_empty());
    std::fs::write(common_dir(&d).join(OWED), "[]").unwrap();
    assert!(owed(&d).is_empty());
    ruled(
        &d,
        &[
            json!({"trigger": "round:c|q:1@3", "ruling": "continue"}),
            json!({"trigger": "round:c|q:1@5", "ruling": "continue"}),
            json!({"trigger": "round:c|q:2@3", "ruling": "accept", "content_key": "k1"}),
            json!({"trigger": "round:c|q:3@3", "ruling": "process-fault"}),
            json!({"trigger": 7, "ruling": "continue"}),
        ],
    );
    let r = rulings(&d, "");
    assert_eq!(r.len(), 5);
    assert!(r.contains_key("7"));
    assert!(rulings(&clone_at("no-feature-file"), "ask:1").is_empty());
    let nofeature = clone_at("nofeature");
    std::fs::remove_file(nofeature.join(".tooling/feature.json")).unwrap();
    assert!(rulings(&nofeature, "").is_empty());
    assert_eq!(py_text(&json!("x")), "x");
    assert_eq!(py_text(&json!(3)), "3");
    assert_eq!(continues(&d, "round:c|q:1@", 0), 2);
    assert_eq!(continues(&d, "round:c|q:1@", 3), 1);
    assert_eq!(closed(&d, "round:c|q:2@", None), "accept");
    assert_eq!(closed(&d, "round:c|q:2@", Some("k1")), "accept");
    assert_eq!(closed(&d, "round:c|q:2@", Some("other")), "");
    assert_eq!(closed(&d, "round:c|q:2@", Some("")), "accept");
    assert_eq!(closed(&d, "round:c|q:3@", Some("k")), "process-fault");
    assert_eq!(closed(&d, "round:c|q:9@", None), "");
    assert_eq!(lapsed(&d, "round:c|q:2@", Some("other")), 1);
    assert_eq!(lapsed(&d, "round:c|q:2@", None), 0);
    // a plan round's rulings are read from the feature its prefix names, where `make arbiter-ruled` files them, not the active feature's
    // (the clone's pointer names 999-x)
    std::fs::create_dir_all(d.join("specs/open/features/386-y")).unwrap();
    std::fs::write(
        d.join("specs/open/features/386-y/arbiter.jsonl"),
        "{\"trigger\": \"round:spec-fidelity|plan:386-y#T14@3\", \"ruling\": \"continue\"}\n{\"trigger\": \"round:spec-fidelity|plan:386-y#T15@3\", \"ruling\": \"accept\"}\n",
    )
    .unwrap();
    assert_eq!(continues(&d, "round:spec-fidelity|plan:386-y#T14@", 0), 1);
    assert_eq!(
        closed(&d, "round:spec-fidelity|plan:386-y#T15@", None),
        "accept"
    );
}

#[test]
fn a_held_gate_and_a_batch_are_told_apart() {
    let d = clone_at("blocking");
    owe(
        &d,
        &json!({
            "round:c|q:1@3": {"kind": "round", "unit": "c|q:1", "feature": "999-x"},
            "round:d|q:2@3": {"kind": "round", "unit": "d|q:2", "feature": "999-x"},
            "round:spec-fidelity|999-x#1@6": {"kind": "round", "unit": "s", "feature": "999-x"},
            "round:e|q:5@3": {"kind": "round", "unit": "e|q:5", "feature": "000-other"},
            "reversal:a": {"kind": "reversal", "unit": "x"},
            "cascade@1": {"kind": "cascade", "feature": ""},
            "red-gate@t": {"kind": "red-gate", "feature": "000-other"},
            "red-gate@u": {"kind": "red-gate", "feature": "999-x"},
        }),
    );
    assert_eq!(
        aside(&d),
        [
            "red-gate@t (feature 000-other)",
            "round:e|q:5@3 (feature 000-other)"
        ]
    );
    // a record check's round follows its unit: another feature's holds that unit's dispatch, and is batched where it is named
    owe(
        &d,
        &json!({"round:record-format|q:7@3": {"kind": "round", "unit": "record-format|q:7", "feature": "000-other"}}),
    );
    assert!(aside(&d).is_empty());
    assert_eq!(
        blocking(&d, "record-format|q:7", false),
        ["round:record-format|q:7@3"]
    );
    assert!(batch_triggers(&d, &[]).is_empty());
    let named = ["round:record-format|q:7@3".to_owned()];
    assert_eq!(batch_triggers(&d, &named), named);
    owe(
        &d,
        &json!({
            "round:c|q:1@3": {"kind": "round", "unit": "c|q:1", "feature": "999-x"},
            "round:d|q:2@3": {"kind": "round", "unit": "d|q:2", "feature": "999-x"},
            "round:spec-fidelity|999-x#1@6": {"kind": "round", "unit": "s", "feature": "999-x"},
            "round:e|q:5@3": {"kind": "round", "unit": "e|q:5", "feature": "000-other"},
            "reversal:a": {"kind": "reversal", "unit": "x"},
            "cascade@1": {"kind": "cascade", "feature": ""},
            "red-gate@t": {"kind": "red-gate", "feature": "000-other"},
            "red-gate@u": {"kind": "red-gate", "feature": "999-x"},
        }),
    );
    assert_eq!(
        blocking(&d, "c|q:1", false),
        ["cascade@1", "reversal:a", "round:c|q:1@3"]
    );
    assert_eq!(blocking(&d, "", true), ["red-gate@u"]);
    let batch = batch_triggers(
        &d,
        &[
            "round:x@1".to_owned(),
            "round:spec-fidelity|x".to_owned(),
            "other".to_owned(),
        ],
    );
    assert_eq!(batch, ["round:c|q:1@3", "round:d|q:2@3", "round:x@1"]);
    assert_eq!(refusal(&[], Some(&d)), "");
    let one = refusal(&["cascade@1".to_owned()], Some(&d));
    assert!(
        one.contains("a tripwire is owed its ruling first: make arbiter-bundle")
            && one.contains("TRIGGER=\"cascade@1\"")
    );
    let many = refusal(&batch, Some(&d));
    assert!(many.starts_with("3 round triggers are owed together ("));
    assert!(many.contains("make arbiter-bundle BATCH=1 TRIGGERS=\"round:c|q:1@3\", dispatch"));
    assert!(refusal(&batch, None).starts_with("a tripwire"));
    let lone = refusal(&["reversal:a".to_owned()], None);
    assert!(lone.starts_with("a tripwire"));
    let nofeature = clone_at("orphan");
    std::fs::remove_file(nofeature.join(".tooling/feature.json")).unwrap();
    owe(
        &nofeature,
        &json!({"x": {"kind": "round", "feature": "000-z"}}),
    );
    assert!(aside(&nofeature).is_empty());
    assert_eq!(aside_of_numeric(), "n (feature 3)");
}

fn aside_of_numeric() -> String {
    let d = clone_at("numeric");
    owe(&d, &json!({"n": {"feature": 3}}));
    aside(&d).remove(0)
}

#[test]
fn a_reversal_and_a_cascade_read_as_python_does() {
    let evs = vec![
        json!({"ev": "PreToolUse", "tool": "Edit", "path": "/f", "old": "A"}),
        json!({"ev": "Other", "tool": "Edit", "path": "/f", "old": "Z"}),
        json!({"ev": "PreToolUse", "tool": "Edit", "path": "/g", "old": "B"}),
        json!({"ev": "PreToolUse", "tool": "Edit", "path": "/f"}),
    ];
    assert!(reversal(&evs, "/f", "B", "A"));
    assert!(!reversal(&evs, "/f", "A", "A"));
    assert!(!reversal(&evs, "/f", "B", ""));
    assert!(!reversal(&evs, "/f", "B", "Z"));
    assert!(reversal(&evs, "/f", "B", "None"));
    assert!(cascade(10, 1, 0));
    assert!(!cascade(9, 1, 0));
    assert!(!cascade(10, 20, 0));
    assert!(!cascade(12, 1, 5));
    assert!(cascade(20, 0, 5));
}

#[test]
fn dates_read_as_strptime_and_fromisoformat_do() {
    assert_eq!(epoch("1970-01-02T00:00:01Z"), 86401.0);
    assert_eq!(epoch("2024-02-29T00:00:00Z"), 1_709_164_800.0);
    assert_eq!(epoch("2023-02-29T00:00:00Z"), 0.0);
    assert_eq!(epoch("nope"), 0.0);
    assert_eq!(epoch("2024-13-01T00:00:00Z"), 0.0);
    assert_eq!(epoch("2024-01-01T24:00:00Z"), 0.0);
    assert_eq!(epoch("2024-01-01T00:60:00Z"), 0.0);
    assert_eq!(epoch("2024-00-01T00:00:00Z"), 0.0);
    assert_eq!(epoch("1900-01-01T00:00:00Z"), -2_208_988_800.0);
    assert_eq!(epoch_iso("2024-01-01T00:00:00Z"), 1_704_067_200.0);
    assert_eq!(
        epoch_iso("2024-01-01T00:00:00+05:30"),
        1_704_067_200.0 - 19800.0
    );
    assert_eq!(
        epoch_iso("2024-01-01T00:00:00-0100"),
        1_704_067_200.0 + 3600.0
    );
    assert_eq!(epoch_iso("2024-01-01T00:00:00.5"), 1_704_067_200.5);
    assert_eq!(epoch_iso("2024-01-01"), 1_704_067_200.0);
    assert_eq!(epoch_iso("x"), 0.0);
    assert_eq!(epoch_iso("2024-13-01"), 0.0);
    assert_eq!(iso_seconds("1970-01-01T00:00:00"), Some(0.0));
    assert_eq!(iso_seconds("x"), None);
    assert_eq!(iso_seconds("1970-01-01T00:00:01Z"), Some(1.0));
    assert_eq!(
        epoch_iso("2024-01-01T00:00:00+05"),
        1_704_067_200.0 - 18000.0
    );
}

#[test]
fn names_and_the_cascade_state_are_read_off_triggers() {
    assert_eq!(round_no("round:a|b@7"), 7);
    assert_eq!(round_no("round:a|b"), 0);
    assert_eq!(round_no("x@y"), 0);
    assert_eq!(unit_of("round:a|b@7"), "a|b");
    assert_eq!(unit_of("round:a|b"), "a|b");
    assert_eq!(unit_of("round:x"), "");
    assert_eq!(unit_of("ask:a|b@1"), "");
    let d = clone_at("cascade");
    ruled(
        &d,
        &[
            json!({"trigger": "cascade@1", "ruling": "continue", "dispatches": 12, "utc": "2026-01-02T00:00:00Z"}),
            json!({"trigger": "cascade@2", "ruling": "accept", "utc": "2020-01-02T00:00:00Z"}),
        ],
    );
    // the latest ruling's time, not the last line's
    assert_eq!(
        cascade_state(&d),
        ("cascade@3".to_owned(), epoch("2026-01-02T00:00:00Z"))
    );
    assert_eq!(
        cascade_state(&clone_at("cascade-none")),
        ("cascade@1".to_owned(), 0.0)
    );
}

#[test]
fn a_trigger_is_recorded_once_under_its_lock() {
    let d = clone_at("trip");
    ruled(
        &d,
        &[json!({"trigger": "round:r|s@3", "ruling": "continue"})],
    );
    assert!(!trip(
        &d,
        "round:r|s@3",
        "round",
        "r|s",
        "d",
        &json!(1.5),
        ""
    ));
    assert!(trip(
        &d,
        "cascade@1",
        "cascade",
        "",
        "12 check dispatches over 3 changed lines",
        &json!(1.5),
        ""
    ));
    assert!(!trip(
        &d,
        "cascade@1",
        "cascade",
        "",
        "again",
        &json!(2.5),
        ""
    ));
    assert!(trip(
        &d,
        "ask:spec-q",
        "ask",
        "",
        "why",
        &Value::Null,
        "spec"
    ));
    let all = owed(&d);
    assert_eq!(
        all["cascade@1"],
        json!({"detail": "12 check dispatches over 3 changed lines", "dispatches": 12, "feature": "999-x", "kind": "cascade", "t": 1.5, "unit": ""})
    );
    assert_eq!(all["ask:spec-q"]["review"], json!("spec"));
    assert!(all["ask:spec-q"]["t"].as_f64().unwrap() > 1.0);
    pop_owed(&common_dir(&d), "cascade@1").unwrap();
    assert!(!owed(&d).contains_key("cascade@1"));
    pop_owed(&common_dir(&d), "missing").unwrap();
    assert!(pop_owed(Path::new("/proc/nonexistent/x"), "a").is_err());
    // a trigger no feature resolves is refused at filing, never filed as feature "", which every feature's dispatches would read as their
    // own
    let orphan = clone_at("trip-orphan");
    std::fs::remove_file(orphan.join(".tooling/feature.json")).unwrap();
    assert!(!trip(&orphan, "x", "k", "", "d", &json!(0), ""));
    assert!(!owed(&orphan).contains_key("x"));
    // ...but a reversal resolves its feature from the feature the event log filed its Edit under
    let who = Who { sid: "s", by: "" };
    assert!(trip_as(
        &orphan,
        "reversal:/f",
        "reversal",
        "/f",
        "d",
        who,
        "451-x"
    ));
    assert_eq!(owed(&orphan)["reversal:/f"]["feature"], json!("451-x"));
    assert!(!trip_as(
        &orphan,
        "reversal:/g",
        "reversal",
        "/g",
        "d",
        who,
        ""
    ));
    assert!(!owed(&orphan).contains_key("reversal:/g"));
    std::fs::remove_file(common_dir(&d).join("arbiter-owed.json")).ok();
    assert!(!trip(
        Path::new("/proc/nonexistent-karo"),
        "x",
        "k",
        "",
        "d",
        &json!(0),
        ""
    ));
}

#[test]
fn a_reversal_holds_only_the_dispatches_of_the_session_and_builder_that_put_it_back() {
    // a put-back by one builder holds that builder alone, not every builder in the clone
    let d = clone_at("reversal-who");
    let b1 = Who {
        sid: "s1",
        by: "b1",
    };
    assert!(trip_as(
        &d,
        "reversal:/f",
        "reversal",
        "/f",
        "A -> B -> A",
        b1,
        ""
    ));
    assert!(!trip_as(
        &d,
        "reversal:/f",
        "reversal",
        "/f",
        "again",
        b1,
        ""
    ));
    assert!(trip_as(
        &d,
        "reversal:/g",
        "reversal",
        "/g",
        "A -> B -> A",
        Who { sid: "s1", by: "" },
        ""
    ));
    assert!(trip_as(
        &d,
        "reversal:/h",
        "reversal",
        "/h",
        "A -> B -> A",
        Who::default(),
        ""
    ));
    let rows = owed(&d);
    assert_eq!(
        (
            rows["reversal:/f"]["sid"].as_str(),
            rows["reversal:/f"]["by"].as_str()
        ),
        (Some("s1"), Some("b1"))
    );
    assert!(rows["reversal:/g"].get("by").is_none() && rows["reversal:/h"].get("sid").is_none());
    // its own builder is held; the session's own put-back holds the session; an authorless row holds everyone
    assert_eq!(blocking_for(&d, "", b1), ["reversal:/f", "reversal:/h"]);
    assert_eq!(
        blocking_for(&d, "", Who { sid: "s1", by: "" }),
        ["reversal:/g", "reversal:/h"]
    );
    // another builder of the same session, and another session's builder of the same id, pass
    assert_eq!(
        blocking_for(
            &d,
            "",
            Who {
                sid: "s1",
                by: "b2"
            }
        ),
        ["reversal:/h"]
    );
    assert_eq!(
        blocking_for(
            &d,
            "",
            Who {
                sid: "s2",
                by: "b1"
            }
        ),
        ["reversal:/h"]
    );
    // an asker the call does not know (the gate's read) is held by all of them
    assert_eq!(
        blocking(&d, "", false),
        ["reversal:/f", "reversal:/g", "reversal:/h"]
    );
}

// A refusal's list of triggers past the first few names the file holding them all.
// Asserts GUARD_MESSAGE_TERSE.list_capped.
#[test]
fn a_long_list_of_triggers_names_its_first_few_and_the_file_holding_them_all() {
    let d = clone_at("many-triggers");
    let many: Vec<String> = (1..=12)
        .map(|i| format!("reversal:/c/rust/f{i}.rs"))
        .collect();
    let said = super::refusal_unbatched(&many, &d);
    assert!(said.contains("reversal:/c/rust/f2.rs, and 10 more: `cat "));
    assert!(!said.contains("f3.rs") && said.contains("ARBITER_OK"));
    let kept = said
        .split("more: `cat ")
        .nth(1)
        .unwrap()
        .split('`')
        .next()
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(kept).unwrap(),
        many.join("\n") + "\n"
    );
    assert!(super::refusal(&many, None).contains("f12.rs"));
}

// Rulings are recorded in the coordinator's tree, so a worktree of it - a builder's `b<N>`, the lane's check tree - reads them there beside
// its own file, the home tree's row winning a trigger both hold; the coordinator's tree reads its own once.
#[test]
fn a_worktree_reads_the_rulings_its_coordinator_holds() {
    let git = |at: &Path, args: &[&str]| {
        let said = karo_os::testkit::git::run(&at.to_string_lossy(), args);
        assert!(said.ok(), "git {args:?}: {}", said.err);
    };
    let held = karo_os::tempdir::TempDir::new("arbiter-home-root");
    let top = held.canonicalize().unwrap();
    let clone = top.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    git(
        &clone,
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "base",
        ],
    );
    git(&clone, &["worktree", "add", "-q", "../c-b1"]);
    let tree = top.join("c-b1");
    let row = |trigger: &str, ruling: &str| {
        json!({"trigger": trigger, "ruling": ruling}).to_string() + "\n"
    };
    for (at, body) in [
        (
            &clone,
            row("round:x|q:1@3", "continue") + &row("round:x|q:1@5", "continue"),
        ),
        (
            &tree,
            row("round:x|q:1@4", "continue") + &row("round:x|q:1@5", "accept"),
        ),
    ] {
        std::fs::create_dir_all(at.join("specs/open/features/451-h")).unwrap();
        std::fs::write(at.join("specs/open/features/451-h/arbiter.jsonl"), body).unwrap();
    }
    assert_eq!(super::home_root(&tree), clone);
    assert_eq!(super::home_root(&clone), clone);
    let read = super::rulings_at(&tree, &tree.join("specs/open/features/451-h"));
    assert_eq!(read.len(), 3);
    assert_eq!(read["round:x|q:1@5"]["ruling"], json!("continue"));
    assert_eq!(super::continues_of(&read, "round:x|q:1@", 0), 3);
    assert_eq!(
        super::rulings_at(&clone, &clone.join("specs/open/features/451-h")).len(),
        2
    );
    // through the active feature, as the round guards ask
    std::fs::create_dir_all(tree.join(".tooling")).unwrap();
    std::fs::write(
        tree.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/451-h"}"#,
    )
    .unwrap();
    assert_eq!(continues(&tree, "round:x|q:1@", 0), 3);
    // closed in one tree and open in the other, either way round: the home tree's rulings still count
    let (open, closed) = ("specs/open/features/451-h", "specs/closed/features/451-h");
    for at in [&clone, &tree] {
        std::fs::create_dir_all(at.join("specs/closed/features")).unwrap();
    }
    std::fs::rename(clone.join(open), clone.join(closed)).unwrap();
    assert_eq!(continues(&tree, "round:x|q:1@", 0), 3);
    std::fs::rename(clone.join(closed), clone.join(open)).unwrap();
    std::fs::rename(tree.join(open), tree.join(closed)).unwrap();
    assert_eq!(super::rulings_at(&tree, &tree.join(closed)).len(), 3);
    // a feature the home tree lacks is read in its own tree alone
    std::fs::remove_dir_all(clone.join(open)).unwrap();
    assert_eq!(super::rulings_at(&tree, &tree.join(closed)).len(), 2);
}

// The open tooling fixes: a line not JSON is skipped, a trigger missing or null reads as empty and a number as its text, a later open row
// of the same trigger is its fix, and a `done` or `declined` row closes it.
#[test]
fn open_fixes_read_each_trigger_s_last_open_fix_until_it_is_done() {
    let rows = [
        json!({"fix": "open", "trigger": "t1", "tooling_fix": "first"}),
        json!({"fix": "open", "trigger": "t1", "tooling_fix": "second"}),
        json!({"fix": "open", "tooling_fix": "no trigger"}),
        json!({"fix": "open", "trigger": 7, "tooling_fix": "numbered"}),
        json!({"fix": "open", "trigger": "t2", "tooling_fix": "closed"}),
        json!({"status": "declined", "fix_of": "t2"}),
        json!({"fix": "open", "trigger": "t3", "tooling_fix": ""}),
    ];
    let text: String = rows
        .iter()
        .map(|r| r.to_string() + "\nnot json\n")
        .collect();
    assert_eq!(
        super::open_fixes_in(&text),
        [
            ("t1".to_owned(), "second".to_owned()),
            (String::new(), "no trigger".to_owned()),
            ("7".to_owned(), "numbered".to_owned()),
        ]
    );
}

// A builder's sweep takes its own reversal rows alone - not another builder's, not the session's own (no `by`), not an authorless row, not
// another kind; a call with no builder sweeps nothing.
#[test]
fn a_builder_s_sweep_takes_its_own_reversals_alone() {
    let d = clone_at("reversal-sweep");
    let who = |sid, by| super::Who { sid, by };
    for (file, w) in [
        ("/f", who("s1", "b1")),
        ("/g", who("s1", "b2")),
        ("/h", who("s1", "")),
        ("/i", who("", "")),
    ] {
        assert!(trip_as(
            &d,
            &format!("reversal:{file}"),
            "reversal",
            file,
            "d",
            w,
            ""
        ));
    }
    assert!(trip(&d, "cascade@1", "cascade", "", "d", &json!(0), ""));
    let common = common_dir(&d);
    super::sweep_own(&common, who("s1", "")).unwrap();
    assert_eq!(owed(&d).len(), 5);
    super::sweep_own(&common, who("s2", "b1")).unwrap();
    super::sweep_own(&common, who("s1", "b1")).unwrap();
    let mut left: Vec<String> = owed(&d).keys().cloned().collect();
    left.sort();
    assert_eq!(
        left,
        ["cascade@1", "reversal:/g", "reversal:/h", "reversal:/i"]
    );
    assert!(super::sweep_own(Path::new("/proc/nonexistent/x"), who("s", "b")).is_err());
}

// A trigger ruled in any tree is noted in the common directory, and no tree writes it owed again - in its own feature alone, so another
// feature's trigger of the same name is still owed.
#[test]
fn a_trigger_ruled_in_any_tree_is_never_owed_again_in_its_feature() {
    let d = clone_at("t321-ruled");
    let common = common_dir(&d);
    owe(
        &d,
        &json!({"cascade@1": {"kind": "cascade", "feature": "999-x"}}),
    );
    assert!(!is_ruled(&d, "cascade@1"));
    pop_ruled(&common, "999-x", "cascade@1").unwrap();
    pop_ruled(&common, "999-x", "cascade@1").unwrap();
    assert_eq!(owed(&d), serde_json::Map::new());
    let noted = std::fs::read_to_string(common.join(RULED)).unwrap();
    assert_eq!(noted.lines().count(), 1, "{noted}");
    assert!(ruled_anywhere(&common, "999-x", "cascade@1"));
    assert!(!ruled_anywhere(&common, "998-y", "cascade@1"));
    assert!(is_ruled(&d, "cascade@1"));
    assert!(!trip(&d, "cascade@1", "cascade", "", "d", &json!(1), ""));
    assert!(owed(&d).is_empty());
    std::fs::create_dir_all(d.join("specs/open/features/998-y")).unwrap();
    assert!(trip(&d, "ask:998-y-T01-x", "ask", "", "d", &json!(1), ""));
    // a record that cannot be written is said, the owed row popped all the same
    let held = clone_at("t321-unwritable");
    let c = common_dir(&held);
    std::fs::create_dir_all(c.join(RULED)).unwrap();
    owe(
        &held,
        &json!({"cascade@1": {"kind": "cascade", "feature": "999-x"}}),
    );
    let said = pop_ruled(&c, "999-x", "cascade@1");
    assert!(said.is_err_and(|e| e.starts_with(RULED)));
    assert!(owed(&held).is_empty());
}

// An ask or a plan round naming a task that moved is read in the feature it moved to, its old directory gone; one naming an unmoved task,
// or no task, in the feature it names.
#[test]
fn a_trigger_naming_a_moved_task_is_read_in_its_new_feature() {
    let root = karo_os::tempdir::TempDir::new("arbiter-moved");
    for d in [
        "specs/open/features/489-next",
        "specs/open/features/478-other",
    ] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    std::fs::write(
        root.join(karo_records::features::moved::MAP),
        "477 T241\t489 T7\t2026-12-17\n478 T2\tS118\t2026-12-25\n",
    )
    .unwrap();
    // Catches a task moved to a standalone one, to which the map gives no feature, read in the active feature.
    let home = Some(root.join("specs/open/standalone-tasks"));
    for t in ["ask:478-T2-x", "round:spec-fidelity|plan:478-other#T2@3"] {
        assert_eq!(asked_feature(&root, t), home, "{t}");
    }
    let next = Some(root.join("specs/open/features/489-next"));
    assert_eq!(asked_feature(&root, "ask:477-T241-hour"), next);
    assert_eq!(
        asked_feature(&root, "round:plan-review|plan:477-lane#T241@3"),
        next
    );
    assert_eq!(asked_feature(&root, "ask:477-T5-hour"), None);
    assert_eq!(
        asked_feature(&root, "ask:478-T1-x"),
        Some(root.join("specs/open/features/478-other"))
    );
}

// Catches a standalone task's round read in the active feature: its ruling, filed at the standalone tasks' home, is then never seen, and
// its trigger is filed owed under the active feature (S1547).
#[test]
fn a_standalone_task_s_round_is_read_at_their_home() {
    let d = clone_at("standalone");
    let home = d.join("specs/open/standalone-tasks");
    let plan = "round:spec-fidelity|plan:standalone-tasks#S1539@";
    let trigger = format!("{plan}3");
    for t in [trigger.as_str(), "round:spec-fidelity|standalone-tasks#1@6"] {
        assert_eq!(asked_feature(&d, t), Some(home.clone()), "{t}");
    }
    assert!(trip(
        &d,
        &trigger,
        "round",
        "u",
        "round 3",
        &Value::Null,
        ""
    ));
    assert_eq!(owed(&d)[&trigger]["feature"], "standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    let row = json!({"trigger": trigger, "ruling": "continue"}).to_string();
    std::fs::write(home.join("arbiter.jsonl"), row).unwrap();
    assert_eq!(continues(&d, plan, 0), 1);
}

// The `ask:` triggers a line cites, once each, a closing `.` or `-` not their own.
#[test]
fn a_line_s_cited_triggers_are_read_once_each_in_order() {
    let line =
        "builds ask:lane-414-T043. then ask:b_2 (ask:lane-414-T043), not ask: nor ask:-; ask:end";
    assert_eq!(cited(line), ["ask:lane-414-T043", "ask:b_2", "ask:end"]);
    assert!(cited("no trigger").is_empty());
}

// A builder's reversal row goes once neither it nor its author's transcript was written in six hours.
#[test]
fn an_ended_builder_s_reversal_rows_are_swept_and_a_live_one_s_and_every_other_row_kept() {
    let d = clone_at("sweep-ended");
    let common = common_dir(&d);
    let now = karo_os::iso::now();
    let row = |kind: &str, by: &str, t: f64| json!({"kind": kind, "by": by, "t": t});
    owe(
        &d,
        &json!({
            "ended": row("reversal", "b1", 0.0),
            "no-time": {"kind": "reversal", "by": "b1"},
            "writing": row("reversal", "b2", 0.0),
            "new": row("reversal", "b1", now - 60.0),
            "session": row("reversal", "", 0.0),
            "other": row("cascade", "b1", 0.0),
        }),
    );
    let left = || {
        let mut left: Vec<String> = owed(&d).keys().cloned().collect();
        left.sort();
        left
    };
    let projects = d.join("projects");
    // no transcripts to judge by: no one is ended
    super::sweep_ended(&common, &projects, now).unwrap();
    assert_eq!(left().len(), 6);
    let agents = projects.join("p/s/subagents");
    std::fs::create_dir_all(&agents).unwrap();
    std::fs::write(agents.join("agent-b2.jsonl"), "{}\n").unwrap();
    super::sweep_ended(&common, &projects, now).unwrap();
    assert_eq!(left(), ["new", "other", "session", "writing"]);
    assert!(super::sweep_ended(Path::new("/proc/nonexistent/x"), &projects, now).is_err());
}

// A plan review's trigger, a round's or an ask's, is judged in the builder's tree holding its task, and no other trigger is.
#[test]
fn a_plan_review_s_trigger_names_the_builder_s_tree_that_holds_its_task() {
    let root = clone_at("plan-tree");
    let held = root.join("b1");
    std::fs::create_dir_all(&held).unwrap();
    let entry = |tree: &Path, tasks: &[&str]| Tree {
        tree: tree.to_path_buf(),
        feature: "494-followups".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: "2026-12-19T00:00:00Z".to_owned(),
    };
    let pool = [
        entry(&held, &["T63", "489:T78b"]),
        entry(&root.join("gone"), &["T70"]),
    ];
    builder_pool::write(&common_dir(&root), &pool).unwrap();
    let none = json!({});
    let round = |unit: &str| plan_tree(&root, &format!("round:spec-fidelity|{unit}@3"), &none);
    assert_eq!(round("plan:494-followups#T63"), Some(held.clone()));
    assert_eq!(round("plan:489-other#T78b"), Some(held.clone()));
    // another feature's task of the same id, a task no tree holds, a tree no longer there, and a spec's round
    assert_eq!(round("plan:489-other#T63"), None);
    assert_eq!(round("plan:494-followups#T64"), None);
    assert_eq!(round("plan:494-followups#T70"), None);
    assert_eq!(round("494-followups#1"), None);
    // an ask names its tasks in its subject, its feature and review in its owed row
    let asked = |trigger: &str, review: &str| {
        let row = json!({"feature": "494-followups", "review": review});
        plan_tree(&root, trigger, &row)
    };
    assert_eq!(asked("ask:494-T64-t63-scope", "plan"), Some(held.clone()));
    assert_eq!(asked("ask:494-T64-scope", "plan"), None);
    assert_eq!(asked("ask:494-T63-scope", "spec"), None);
    assert_eq!(asked("cascade:494-T63", "plan"), None);
}
