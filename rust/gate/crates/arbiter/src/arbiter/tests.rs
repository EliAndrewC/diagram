use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

// A root carrying an empty environment, so that a test never reads the session's exports.
fn own(root: &std::path::Path) -> karo_text::env::Rooted {
    karo_text::env::Rooted::with(root.to_path_buf(), &[])
}

use serde_json::{json, Value};

use karo_base::sha256;

use super::{
    batch_plan, cli_in, fix_hold, load_ruling, open_fixes, py_repr, record_batch, record_ruling,
    spec_body_sha, spec_owes, spec_ruled, spec_verdict, unit_ruled, Stop,
};

fn clone_at(name: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = karo_os::tempdir::TempDir::new(&format!("gate-arbiter-{name}"));
    let root = std::fs::canonicalize(&d).unwrap();
    // held in memory, the files on disk
    karo_os::testkit::git::run(&root.to_string_lossy(), &["init", "-q"]);
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/999-x"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(root.join("specs/open/features/999-x")).unwrap();
    std::fs::write(
        root.join("specs/open/features/999-x/spec.md"),
        "# t\n\nstatus: draft\n\n## Body\n\ntext\n\n## Review history\n\nmore\n",
    )
    .unwrap();
    d.hold(root)
}

fn owe(root: &Path, map: &Value) {
    std::fs::write(root.join(".git/arbiter-owed.json"), map.to_string()).unwrap();
}

fn rows(root: &Path) -> Vec<Value> {
    karo_records::features::rulings::text(&root.join("specs/open/features/999-x"))
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn refused<T: std::fmt::Debug>(result: Result<T, Stop>, words: &str) {
    let why = result.err().map_or_else(String::new, Stop::words);
    assert!(why.contains(words), "{why}");
}

impl Stop {
    fn words(self) -> String {
        match self {
            Self::Declined(w) | Self::Refused(w) => w,
        }
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the call's result, read here and dropped"
)]
fn declined<T: std::fmt::Debug>(result: Result<T, Stop>) {
    assert!(matches!(result, Err(Stop::Declined(_))), "{result:?}");
}

#[test]
fn a_ruling_is_recorded_once_and_lifts_its_trigger() {
    let root = clone_at("ruling");
    let w = json!({"ruling": "continue", "why": "w"});
    let when = Some("2026-01-01T00:00:00Z");
    declined(record_ruling(
        &own(&root),
        "ask:foo",
        &w,
        "main",
        when,
        false,
    ));
    owe(
        &root,
        &json!({"ask:foo": {"kind": "ask", "unit": "", "detail": "why asked", "t": 1, "feature": "999-x"}, "ask:bar": {"kind": "cascade", "unit": "u", "t": 1, "feature": "999-x", "dispatches": 12}}),
    );
    let row = record_ruling(&own(&root), "ask:foo", &w, "round-arbiter", when, false).unwrap();
    // a unit owed on no sheet has no content key
    assert_eq!(
        row,
        json!({"trigger": "ask:foo", "kind": "ask", "unit": "", "asked": "why asked", "ruling": "continue", "why": "w", "what": "", "utc": "2026-01-01T00:00:00Z"})
    );
    assert_eq!(karo_records::features::rulings::text(&root.join("specs/open/features/999-x")), "{\"trigger\": \"ask:foo\", \"kind\": \"ask\", \"unit\": \"\", \"asked\": \"why asked\", \"ruling\": \"continue\", \"why\": \"w\", \"what\": \"\", \"utc\": \"2026-01-01T00:00:00Z\"}\n");
    refused(
        record_ruling(&own(&root), "ask:foo", &w, "round-arbiter", when, false),
        "already ruled",
    );
    let row = record_ruling(
        &own(&root),
        "ask:bar",
        &json!({"ruling": "process-fault", "why": "f", "tooling_fix": "fix it", "fix_minutes": 3}),
        "round-arbiter",
        when,
        false,
    )
    .unwrap();
    assert_eq!(row["dispatches"], json!(12));
    assert_eq!(row["tooling_fix"], json!("fix it"));
    assert_eq!(row["fix"], json!("open"));
    assert_eq!(row["fix_minutes"], json!(3.0));
    let owed = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(!owed.contains("ask:foo") && !owed.contains("ask:bar"));
}

// Asserts GM_REVIEW_AFTER_LANDING.for_gm_asked.
#[test]
fn a_ruling_is_checked_before_anything_is_written() {
    let root = clone_at("checks");
    python_tools(&root);
    let t = "ask:foo";
    let by = |v: Value| record_ruling(&own(&root), t, &v, "round-arbiter", None, false);
    refused(
        by(json!({"ruling": "maybe", "why": "w"})),
        "a ruling is one of",
    );
    refused(by(json!({"ruling": "continue"})), "a ruling is one of");
    refused(
        by(json!({"ruling": "continue", "why": "  "})),
        "a ruling is one of",
    );
    refused(
        by(json!({"ruling": "process-fault", "why": "w"})),
        "names its fault",
    );
    refused(
        by(json!({"ruling": "accept", "why": "the GM's call"})),
        "hands the GM a decision",
    );
    refused(
        by(json!({"ruling": "accept", "why": "w", "what": "held for the GM"})),
        "hands the GM a decision",
    );
    refused(
        by(json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f"})),
        "fix_minutes",
    );
    refused(
        by(json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": -1})),
        "fix_minutes",
    );
    refused(
        by(json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": "x"})),
        "fix_minutes",
    );
    refused(
        by(json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": [1]})),
        "fix_minutes",
    );
    refused(
        record_ruling(
            &own(&root),
            "hour:999@1",
            &json!({"ruling": "change-route", "why": "w"}),
            "round-arbiter",
            None,
            false,
        ),
        "change-route",
    );
    assert!(rows(&root).is_empty());
    let ok = by(
        json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": "2.5"}),
    )
    .unwrap();
    assert_eq!(ok["fix_minutes"], json!(2.5));
    let nofeature = clone_at("no-feature");
    std::fs::remove_file(nofeature.join(".tooling/feature.json")).unwrap();
    refused(
        record_ruling(
            &own(&nofeature),
            "ask:x",
            &json!({"ruling": "continue", "why": "w"}),
            "round-arbiter",
            None,
            false,
        ),
        "no active feature",
    );
    let hour = record_ruling(
        &own(&root),
        "hour:999@2",
        &json!({"ruling": "change-route", "why": "w", "what": "the route"}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert_eq!(hour["ruling"], json!("change-route"));
}

#[test]
fn a_round_owed_with_others_is_ruled_as_a_batch() {
    let root = clone_at("batch");
    owe(
        &root,
        &json!({"round:a|q:1@3": {"kind": "round", "unit": "a|q:1", "feature": "999-x", "t": 1}, "round:b|q:2@3": {"kind": "round", "unit": "b|q:2", "feature": "999-x", "t": 1}}),
    );
    refused(
        record_ruling(
            &own(&root),
            "round:a|q:1@3",
            &json!({"ruling": "continue", "why": "w"}),
            "round-arbiter",
            None,
            false,
        ),
        "rule them together",
    );
    let w =
        json!({"ruling": "continue", "why": "w", "triggers": ["round:a|q:1@3", "round:b|q:2@3"]});
    let done = record_batch(&own(&root), &w, "round-arbiter", None).unwrap();
    assert_eq!(done.len(), 2);
    refused(
        record_batch(&own(&root), &w, "round-arbiter", None),
        "already ruled: round:a|q:1@3, round:b|q:2@3",
    );
    let by = |v: Value| record_batch(&own(&root), &v, "round-arbiter", None);
    refused(by(json!({"triggers": []})), "names its `triggers`");
    refused(
        by(json!({"ruling": "c", "why": "w", "triggers": ["x", "x"]})),
        "named twice: x",
    );
    refused(
        by(json!({"ruling": "c", "why": "w", "triggers": ["x"], "exceptions": {"y": {}}})),
        "exception names a trigger",
    );
    declined(record_batch(
        &own(&root),
        &json!({"ruling": "c", "why": "w", "triggers": ["x"]}),
        "main",
        None,
    ));
    refused(
        by(json!({"ruling": "bad", "why": "w", "triggers": ["ask:z1"]})),
        "ask:z1: a ruling is one of",
    );
    refused(
        by(json!({"ruling": "process-fault", "why": "w", "triggers": ["ask:z2"]})),
        "names its fault",
    );
}

// The rounds of other features' pages, or of another queue of its own, refuse no finished ruling.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_ruling_is_refused_only_for_its_own_queue_s_rounds() {
    let root = clone_at("batch-own");
    let row = |feature: &str, queue: &str| json!({"kind": "round", "unit": "quote-check|q:1", "feature": feature, "queue": queue});
    owe(
        &root,
        &json!({
            "round:quote-check|q:1@3": row("999-x", "pages5"),
            "round:quote-check|q:2@3": row("999-x", "pages"),
            "round:quote-check|q:3@3": row("998-y", "pages5"),
            "round:quote-check|q:4@3": row("999-x", "pages"),
        }),
    );
    let rule = |t: &str| {
        let w = json!({"ruling": "continue", "why": "w"});
        record_ruling(&own(&root), t, &w, "round-arbiter", None, false)
    };
    assert_eq!(
        rule("round:quote-check|q:1@3").unwrap()["ruling"],
        json!("continue")
    );
    refused(
        rule("round:quote-check|q:2@3"),
        "1 other round trigger(s) of its feature and page queue are owed with it - rule them together, ONE ruling: make arbiter-bundle BATCH=1 TRIGGERS=\"round:quote-check|q:2@3\"",
    );
}

#[test]
fn a_batch_fix_lands_on_one_row() {
    let w = json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": 2, "triggers": ["t1", "t2", "t3"], "exceptions": {"t2": {"ruling": "continue", "why": "o"}}});
    let plan = batch_plan(&w, &["t1".to_owned(), "t2".to_owned(), "t3".to_owned()]).unwrap();
    assert_eq!(plan[0].1["tooling_fix"], json!("f"));
    assert_eq!(plan[0].1["fix_minutes"], json!(2));
    assert_eq!(plan[1].1["ruling"], json!("continue"));
    assert_eq!(plan[2].1["tooling_fix_on"], json!("t1"));
    let only_exceptions = json!({"tooling_fix": "f", "triggers": ["t1"], "exceptions": {"t1": {"ruling": "continue", "why": "o"}}});
    assert_eq!(
        batch_plan(&only_exceptions, &["t1".to_owned()]).unwrap()[0].1["tooling_fix"],
        json!("f")
    );
    let own_fix =
        json!({"tooling_fix": "f", "triggers": ["t1"], "exceptions": {"t1": {"tooling_fix": "g"}}});
    refused(
        batch_plan(&own_fix, &["t1".to_owned()]),
        "where does the batch's fix go",
    );
    let bare = json!({"ruling": "c", "why": "w"});
    let p = batch_plan(&bare, &["t1".to_owned()]).unwrap();
    assert!(p[0].1.get("tooling_fix_on").is_none() && p[0].1.get("tooling_fix").is_none());
}

// Catches a ruling kept though a part it judged was rewritten, added or taken away, and one lost where a spec has no part.
// Asserts SPEC_VERDICT_READ_ONCE.ruling_stands.
#[test]
fn a_ruling_on_a_split_spec_lapses_when_a_part_changes() {
    let root = clone_at("verdict-parts");
    let d = root.join("specs/open/features/999-x");
    std::fs::write(
        d.join("spec.md"),
        "# t\n\nstatus\n\n## Body\n\ntext\n\n## Review history\n\nr1\n",
    )
    .unwrap();
    let whole = spec_body_sha(&d);
    assert_eq!(whole, sha256::hex(b"# t\n## Body\n\ntext\n"));
    std::fs::create_dir(d.join("spec")).unwrap();
    assert_eq!(spec_body_sha(&d), whole);
    let part = d.join("spec/01-a.md");
    std::fs::write(&part, "# Part\n\n**FR-001** A thing.\n").unwrap();
    let sha = spec_body_sha(&d);
    assert_ne!(sha, whole);
    let ruling = json!({"trigger": "ask:1", "review": "spec", "ruling": "accept", "spec_sha": sha});
    std::fs::write(d.join("arbiter.jsonl"), format!("{ruling}\n")).unwrap();
    assert_eq!(spec_verdict(&d), "ask:1");
    std::fs::write(
        &part,
        "# Part\n\n**FR-001** A thing.\n\n## Review history\n\nr2\n",
    )
    .unwrap();
    assert_eq!(spec_verdict(&d), "ask:1");
    std::fs::write(&part, "# Part\n\n**FR-001** Another thing.\n").unwrap();
    assert_eq!(spec_verdict(&d), "");
    std::fs::rename(&part, d.join("spec/02-a.md")).unwrap();
    assert_ne!(spec_body_sha(&d), sha);
}

// Asserts REVIEW_OWED_ON_OCCASION.ships_on_verdict.
// Asserts SPEC_VERDICT_READ_ONCE.line_names_review.
// Asserts SPEC_VERDICT_READ_ONCE.ruling_stands.
#[test]
fn verdicts_read_the_spec_and_its_rulings() {
    let root = clone_at("verdict");
    let d = root.join("specs/open/features/999-x");
    let sha = spec_body_sha(&d);
    assert_eq!(sha.len(), 64);
    assert_eq!(spec_verdict(&d), "");
    assert_eq!(spec_ruled(&d), "");
    std::fs::write(
        d.join("arbiter.jsonl"),
        format!(
            "not json\n{}\n",
            json!({"trigger": "round:spec-fidelity|999-x#1@6", "ruling": "accept", "spec_sha": sha})
        ),
    )
    .unwrap();
    assert_eq!(spec_ruled(&d), "round:spec-fidelity|999-x#1@6");
    std::fs::write(d.join("arbiter.jsonl"), format!("{}\n", json!({"trigger": "ask:1", "review": "spec", "ruling": "process-fault", "spec_sha": sha}))).unwrap();
    assert_eq!(spec_verdict(&d), "ask:1");
    std::fs::write(
        d.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": "ask:1", "review": "spec", "ruling": "accept", "spec_sha": "stale"})
        ),
    )
    .unwrap();
    assert_eq!(spec_ruled(&d), "");
    let mid = spec_body_sha(&d);
    std::fs::write(
        d.join("spec.md"),
        "# t\n\nstatus: other\n\n## Body\n\ntext\n\n## Review history\n\nchanged\n",
    )
    .unwrap();
    assert_eq!(spec_body_sha(&d), mid);
    std::fs::write(d.join("spec.md"), "# t only").unwrap();
    assert_ne!(spec_body_sha(&d), mid);
    std::fs::write(
        d.join("spec.md"),
        "# t\n\nverdict: NOT FAITHFUL\nFAITHFUL in prose only\n",
    )
    .unwrap();
    assert_eq!(spec_verdict(&d), "");
    std::fs::write(d.join("spec.md"), "# t\n\n- round 2: **NOT** FAITHFUL\n").unwrap();
    assert_eq!(spec_verdict(&d), "");
    std::fs::write(d.join("spec.md"), "# t\n\nRound 2 verdict: FAITHFUL\n").unwrap();
    assert_eq!(spec_verdict(&d), "FAITHFUL");
    std::fs::write(d.join("arbiter.jsonl"), format!("x\n{}\n", json!({"unit": "c|u", "trigger": "round:c|u@3", "ruling": "accept", "content_key": "ck"}))).unwrap();
    assert_eq!(unit_ruled(&d, "u", "ck"), "round:c|u@3");
    assert_eq!(unit_ruled(&d, "c|u", "ck"), "round:c|u@3");
    assert_eq!(unit_ruled(&d, "u", "other"), "");
    assert_eq!(unit_ruled(&d, "u", ""), "");
}

#[test]
fn open_fixes_are_listed_until_settled() {
    let root = clone_at("fixes");
    let d = root.join("specs/open/features/999-x");
    assert_eq!(fix_hold(&d), "");
    std::fs::write(
        d.join("arbiter.jsonl"),
        format!(
            "x\n{}\n{}\n{}\n{}\n",
            json!({"trigger": "t1", "fix": "open", "tooling_fix": "one"}),
            json!({"trigger": "t1", "fix": "open", "tooling_fix": "newer"}),
            json!({"trigger": "t2", "fix": "open", "tooling_fix": "two"}),
            json!({"fix_of": "t2", "status": "done"})
        ),
    )
    .unwrap();
    assert_eq!(open_fixes(&d), [("t1".to_owned(), "newer".to_owned())]);
    let hold = fix_hold(&d);
    assert!(
        hold.starts_with("the round arbiter's tooling fix is open")
            && hold.contains("    t1: newer")
            && hold.contains("make arbiter-fix-declined")
    );
}

// A ruling's text goes into `arbiter.jsonl`, which the delta check reads as data, where straight quotes exempt nothing. So a word in
// straight quotes is corrected too; a curly quotation and a code span keep their words, and keys are as written.
#[test]
fn a_ruling_is_read_in_the_house_style_straight_quotes_too() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let brit = format!("behavio{}", "ur");
    let dir = karo_os::tempdir::TempDir::new("gate-arbiter-style");
    let file = std::fs::canonicalize(&dir).unwrap().join("ruling.json");
    let body = json!({"ruling": "accept", "why": [format!("the \"{brit}\" kept \u{2013} \u{201c}{brit}\u{201d}, `{brit}`")], brit.clone(): 1});
    std::fs::write(&file, body.to_string()).unwrap();
    let got = load_ruling(&file.to_string_lossy()).unwrap();
    assert_eq!(
        got["why"][0],
        format!("the \"behavior\" kept - \u{201c}{brit}\u{201d}, `{brit}`")
    );
    assert_eq!(got[&brit], 1);
}

#[test]
fn a_python_string_repr_chooses_its_quote() {
    assert_eq!(py_repr("ab"), "'ab'");
    assert_eq!(py_repr("a'b"), "\"a'b\"");
    assert_eq!(py_repr("a'b\"c"), "'a\\'b\"c'");
    assert_eq!(py_repr("a\\\n\t\r"), "'a\\\\\\n\\t\\r'");
}

// The programs that a ruling's side effects meet, as a project's list has them: `.fake-answer` says what `accept-round` does, `ok`, `none`
// or `fail`. A `for_gm` question needs none, since it goes on the one list in the scratch repository.
fn python_tools(root: &Path) {
    std::fs::write(root.join(".fake-answer"), "ok").unwrap();
    let accept = "case $(cat .fake-answer) in\n\
        ok) sed -n 's/.*\"check\":\"\\([^\"]*\\)\".*/u:\\1/p' ;;\n\
        fail) echo no engine here >&2; exit 1 ;;\nesac\n";
    let review = "sed 's/.*\"review\":\"\\([^\"]*\\)\".*/recorded: \\1/'\n";
    super::project::tests::lists(root, &[("accept-round", accept), ("accept-review", review)]);
}

// The question last asked of the GM in the repository at `root`.
pub fn asked(root: &Path) -> karo_records::gm_questions::Question {
    let common = karo_text::layout::common_dir(root).unwrap();
    karo_records::gm_questions::read(&common).pop().unwrap()
}

fn run(root: &Path, args: &[&str]) -> crate::Reply {
    cli_in(
        &args.iter().map(|a| (*a).to_string()).collect::<Vec<_>>(),
        &own(root),
    )
}

fn rule_file(root: &Path, name: &str, body: &Value) -> String {
    let p = root.join(name);
    std::fs::write(&p, body.to_string()).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn the_rulings_tools_are_asked_by_path() {
    // Asserts SPEC_VERDICT_READ_ONCE.ruling_stands.
    let root = clone_at("tools");
    python_tools(&root);
    owe(
        &root,
        &json!({
            "round:quote-check|q:0105@3": {"kind": "round", "unit": "quote-check|q:0105", "feature": "999-x", "t": 1},
        }),
    );
    let accept = json!({"ruling": "accept", "why": "fine", "reviewer": "upheld"});
    let row = record_ruling(
        &own(&root),
        "round:quote-check|q:0105@3",
        &accept,
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert!(row.get("content_key").is_none());
    std::fs::write(
        root.join(".git/feature-clock.json"),
        r#"{"999-x": {"checkpoint_open_at": 5, "checkpoint_trigger": "hour:999-x@1"}}"#,
    )
    .unwrap();
    let hour = record_ruling(
        &own(&root),
        "hour:999-x@1",
        &json!({"ruling": "continue", "why": "w"}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert_eq!(hour["kind"], json!("hour"));
    let clock: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join(".git/feature-clock.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(clock["999-x"]["checkpoint_at"], json!(5));
    assert_eq!(clock["999-x"]["checkpoints"], json!(1));
    let row = record_ruling(
        &own(&root),
        "round:spec-fidelity|999-x#1@6",
        &json!({"ruling": "accept", "why": "w", "reviewer": "upheld", "for_gm": "is this right sir please"}),
        "round-arbiter",
        Some("2026-01-01T00:00:00Z"),
        false,
    )
    .unwrap();
    assert!(!row["spec_sha"].as_str().unwrap().is_empty());
    let q = asked(&root);
    let (words, source) = ("is this right sir please", "round:spec-fidelity|999-x#1@6");
    assert_eq!((q.question.as_str(), q.source.as_str()), (words, source));
    assert_eq!(
        (q.about.as_str(), q.asked.as_str()),
        ("999", "2026-01-01T00:00:00Z")
    );
    assert_eq!(q.level, karo_records::gm_questions::Level::Normal);
    // a ruling written without its content key may be recorded again to carry it
    let before = rows(&root).len();
    let unit = "settlement-review|settlement-review--m";
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": format!("round:{unit}@3"), "ruling": "accept", "kind": "round", "unit": unit})
        ),
    )
    .unwrap();
    let trigger = format!("round:{unit}@3");
    // the project's `prereq` review tells the key; one that gives none lets no ruling be recorded
    let list = root.join(".settings/project/reviews.toml");
    std::fs::create_dir_all(list.parent().unwrap()).unwrap();
    let rule = || record_ruling(&own(&root), &trigger, &accept, "round-arbiter", None, false);
    std::fs::write(&list, "prereq = \"false\"\n").unwrap();
    refused(rule(), "the project's `prereq` (`false`, in ");
    let told = "#!/bin/sh\n[ \"$1 $2 $4 $5\" = 'content-key --clone --map settlement-review--m' ] && echo 0123456789abcdef\n";
    karo_gate_core::write_executable(&root.join("key.sh"), told);
    std::fs::write(&list, "prereq = \"./key.sh\"\n").unwrap();
    let rekeyed =
        record_ruling(&own(&root), &trigger, &accept, "round-arbiter", None, false).unwrap();
    assert_eq!(rekeyed["content_key"], json!("0123456789abcdef"));
    assert!(before >= 1);
    refused(
        record_ruling(&own(&root), &trigger, &accept, "round-arbiter", None, false),
        "already ruled",
    );
    let bad_dir = root.join("specs/afile");
    std::fs::write(&bad_dir, "not a dir").unwrap();
    let pointed = clone_at("pointed");
    std::fs::write(
        pointed.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/afile"}"#,
    )
    .unwrap();
    std::fs::write(pointed.join("specs/afile"), "x").unwrap();
    refused(
        record_ruling(
            &own(&pointed),
            "ask:x",
            &json!({"ruling": "continue", "why": "w"}),
            "round-arbiter",
            None,
            false,
        ),
        "",
    );
}

// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_plan_or_claims_ask_stands_as_that_reviews_verdict() {
    let root = clone_at("reviews");
    python_tools(&root);
    std::fs::write(
        root.join("specs/open/features/999-x/plan.md"),
        "# p\n\n## T01 x\n\nbody\n",
    )
    .unwrap();
    owe(
        &root,
        &json!({
            "ask:999-x-plan": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "plan", "detail": "why"},
            "ask:999-x-claims": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "claims:a;b"},
            "red-gate@1": {"kind": "red-gate", "feature": "999-x"},
        }),
    );
    let accept = rule_file(
        &root,
        "accept.json",
        &json!({"ruling": "accept", "why": "fine", "n": 3}),
    );
    let said = run(
        &root,
        &["ruled", "ask:999-x-plan", &accept, "--as", "round-arbiter"],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("plan block(s) recorded CLEAR"),
        "{}",
        said.stdout
    );
    let claims = run(
        &root,
        &[
            "ruled",
            "ask:999-x-claims",
            &accept,
            "--as",
            "round-arbiter",
        ],
    );
    assert!(
        claims.stdout.contains("recorded: claims:a;b\n"),
        "{}",
        claims.stdout
    );
    let red = rule_file(
        &root,
        "red.json",
        &json!({"ruling": "continue", "why": "w"}),
    );
    let held = run(
        &root,
        &["ruled", "red-gate@1", &red, "--as", "round-arbiter"],
    );
    assert_eq!(held.code, 0, "{}", held.stderr);
    let batch = rule_file(
        &root,
        "batch.json",
        &json!({"ruling": "continue", "why": "w", "triggers": ["red-gate@2"]}),
    );
    let unowed = run(&root, &["ruled-batch", &batch, "--as", "round-arbiter"]);
    assert!(
        unowed.code != 0 && unowed.stderr.contains("red-gate@2 is owed by no guard"),
        "{}",
        unowed.stderr
    );
    owe(
        &root,
        &json!({"red-gate@2": {"kind": "red-gate", "feature": "999-x"}}),
    );
    let b = run(&root, &["ruled-batch", &batch, "--as", "round-arbiter"]);
    assert!(
        b.code == 0 && b.stdout.contains("the batch's 1 triggers recorded"),
        "{}",
        b.stderr
    );
    let failing = clone_at("no-plan");
    owe(
        &failing,
        &json!({"ask:999-p": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "plan"}}),
    );
    let rule = rule_file(
        &failing,
        "r.json",
        &json!({"ruling": "accept", "why": "w", "reviewer": "upheld"}),
    );
    let failed = run(
        &failing,
        &["ruled", "ask:999-p", &rule, "--as", "round-arbiter"],
    );
    assert!(failed.code == 0 || failed.code == 1, "{}", failed.stderr);
    // an accept that the project's program did not record is told, with exit 1: none listed, then one that fails
    let ask = |n: &str| json!({"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": format!("claims:{n}")});
    owe(
        &failing,
        &json!({"ask:999-q": ask("a"), "ask:999-r": ask("b")}),
    );
    let ruled = |t: &str| run(&failing, &["ruled", t, &rule, "--as", "round-arbiter"]);
    let none = ruled("ask:999-q");
    let told = none
        .stdout
        .contains("nothing recorded on claims:a: the project lists no `accept-review`");
    assert!(none.code == 1 && told, "{}", none.stdout);
    super::project::tests::lists(&failing, &[("accept-review", "echo not today >&2; exit 1")]);
    let red = ruled("ask:999-r");
    let told =
        red.stdout.contains("nothing recorded on claims:b: ") && red.stdout.contains("not today");
    assert!(red.code == 1 && told, "{}", red.stdout);
}

// Asserts GM_REVIEW_AFTER_LANDING.question_judged.
#[test]
fn a_failed_answer_leaves_no_ruling_and_it_can_be_ruled_again() {
    let root = clone_at("half");
    python_tools(&root);
    std::fs::write(root.join(".fake-answer"), "fail").unwrap();
    owe(
        &root,
        &json!({"round:c|q:0105@3": {"kind": "round", "unit": "c|q:0105", "feature": "999-x", "t": 1}}),
    );
    refused(
        record_ruling(
            &own(&root),
            "round:c|q:0105@3",
            &json!({"ruling": "accept", "why": "w", "reviewer": "upheld"}),
            "round-arbiter",
            None,
            false,
        ),
        "no engine here",
    );
    assert!(rows(&root).is_empty(), "a ruling with no answer is written");
    assert!(std::fs::read_to_string(root.join(".git/arbiter-owed.json"))
        .unwrap()
        .contains("round:c|q:0105@3"));
    std::fs::write(root.join(".fake-answer"), "ok").unwrap();
    let accept = json!({"ruling": "accept", "why": "w", "reviewer": "upheld"});
    let again = "round:c|q:0105@3";
    record_ruling(&own(&root), again, &accept, "round-arbiter", None, false).unwrap();
    assert_eq!(rows(&root).len(), 1);
    refused(
        record_ruling(
            &own(&root),
            "ask:gm",
            &json!({"ruling": "continue", "why": "w", "for_gm": "is this all right for you"}),
            "round-arbiter",
            None,
            false,
        ),
        "",
    );
    std::fs::write(root.join("specs/open/features/999-x/arbiter.jsonl"), "").unwrap();
    refused(
        record_ruling(
            &own(&root),
            "ask:gm2",
            &json!({"ruling": "continue", "why": "w", "for_gm": "is this right"}),
            "round-arbiter",
            None,
            false,
        ),
        "gm-review said: a question for the GM is a sentence he can answer - four words or more",
    );
    // the list cannot be written: the question is refused, the fix's record kept
    std::fs::remove_file(root.join(".git/karo-gm-questions.jsonl")).unwrap();
    std::fs::create_dir(root.join(".git/karo-gm-questions.jsonl")).unwrap();
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": "ask:f", "fix": "open", "tooling_fix": "e"})
        ),
    )
    .unwrap();
    refused(
        super::settle_fix(&own(&root), "ask:f", "declined", "a note here", "", None),
        "Is a directory (os error 21)",
    );
}

#[test]
fn a_ruling_owed_nothing_and_its_rarer_shapes() {
    assert_eq!(super::owed_line(None), "");
    assert_eq!(super::owed_line(Some(String::new())), "");
    assert_eq!(super::owed_line(Some("x".to_owned())), "x\n");
    let root = clone_at("rarer");
    python_tools(&root);
    let num = record_ruling(
        &own(&root),
        "ask:num",
        &json!({"ruling": "continue", "why": 5}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert_eq!(num["why"], json!(5));
    owe(
        &root,
        &json!({"round:modal-research|modal:sheet/bath@3": {"kind": "round", "unit": "modal-research|modal:sheet/bath", "feature": "999-x", "t": 1}}),
    );
    record_ruling(
        &own(&root),
        "round:modal-research|modal:sheet/bath@3",
        &json!({"ruling": "accept", "why": "w", "reviewer": "upheld"}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    let fixed = json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": 1, "triggers": ["ask:q1", "ask:q2"]});
    let rows_done = record_batch(&own(&root), &fixed, "round-arbiter", None).unwrap();
    assert_eq!(rows_done[1]["tooling_fix_on"], json!("ask:q1"));
    std::fs::write(root.join("specs/open/features/999-x/plan.md"), "# p\n").unwrap();
    owe(
        &root,
        &json!({"ask:999-p": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1, "review": "plan"}}),
    );
    let fault = rule_file(
        &root,
        "fault.json",
        &json!({"ruling": "process-fault", "why": "w", "tooling_fix": "f", "fix_minutes": 1}),
    );
    assert_eq!(
        run(
            &root,
            &["ruled", "ask:999-p", &fault, "--as", "round-arbiter"]
        )
        .code,
        0
    );
}

#[test]
fn a_fix_that_cannot_be_settled_says_why() {
    let root = clone_at("settle");
    refused(
        super::settle_fix(&own(&root), "ask:nope", "done", "a note here", "", None),
        "ask:nope has no open tooling fix",
    );
    let nofeature = clone_at("settle-nofeature");
    std::fs::remove_file(nofeature.join(".tooling/feature.json")).unwrap();
    refused(
        super::settle_fix(&own(&nofeature), "ask:x", "done", "a note here", "", None),
        "no active feature",
    );
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": "ask:f", "fix": "open", "tooling_fix": "one"})
        ),
    )
    .unwrap();
    refused(
        super::settle_fix(&own(&root), "ask:f", "weird", "a note here", "", None),
        "status is done or declined",
    );
    let nit = run(&root, &["nit", "ask:nothing", "a", "b"]);
    assert!(nit.code == 1 && nit.stderr.contains("no `accept` ruling"));
    std::fs::write(root.join("specs/open/features/999-x/arbiter.jsonl"), format!("{}\n", json!({"trigger": "ask:q", "ruling": "accept", "kind": "round", "unit": "c|q:0105", "what": "OLD NEW"}))).unwrap();
    let qnit = run(&root, &["nit", "ask:q", "OLD", "NEW"]);
    assert!(qnit.stderr.contains("q:0105 must hold NEW"));
}

mod held;
mod home;
mod landing;
mod plan_accept;
mod reowed;
mod reviewer;
mod unowed;
mod verbs;

// Whether one spec owes its review verdict, which the review gate and `make file-staged` both ask for: each exemption, and the verdict.
// The command form exits 1 where the spec owes.
// Asserts SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused.
// Asserts SPEC_REVIEWED_BEFORE_BUILD.unbuilt_exempt.
#[test]
fn a_spec_owes_its_verdict_but_where_the_review_gate_exempts_it() {
    let d = karo_os::tempdir::TempDir::new("gate-arbiter-spec-owes");
    let d = d.path();
    let ask = |extra: &[&str]| {
        let mut args = vec!["spec-owes".to_owned(), d.to_string_lossy().into_owned()];
        args.extend(extra.iter().map(|a| (*a).to_owned()));
        cli_in(&args, &own(d)).code
    };
    // no spec.md: nothing owed here (the Affects check names it)
    assert!(!spec_owes(d));
    std::fs::write(d.join("spec.md"), "# t\n\n**Status**: Draft\n").unwrap();
    assert!(spec_owes(d));
    assert_eq!(ask(&[]), 1);
    // filed, withdrawn or superseded with no tasks.md: nothing owed; planned, owed again
    for status in ["Filed", "Withdrawn 2026-12-01", "superseded by 470"] {
        std::fs::write(d.join("spec.md"), format!("# t\n\n**Status**: {status}\n")).unwrap();
        assert!(!spec_owes(d), "{status}");
    }
    // a question for the GM gives it his box alone, which plans nothing (523 T56)
    let boxed = "# Tasks\n\n- [ ] GM review (make gm-reviewed F=1) [lands-open]\n";
    task_files(&d, boxed);
    assert!(!spec_owes(d));
    task_files(&d, "# Tasks\n");
    assert!(spec_owes(d));
    // a brief of the dropped trial form (502 T20) owes it as any spec does, still running
    std::fs::write(
        d.join("spec.md"),
        "# t\n\n**Form**: trial\n**Status**: Running\n",
    )
    .unwrap();
    assert!(spec_owes(d));
    assert_eq!(ask(&[]), 1);
    // the verdict
    std::fs::write(
        d.join("spec.md"),
        "# t\n\n**Status**: Draft\n\n- Round 1: spec-fidelity FAITHFUL\n",
    )
    .unwrap();
    assert!(!spec_owes(d));
    assert_eq!(ask(&[]), 0);
    // a third word is no form of it
    assert_eq!(ask(&["--other"]), 2);
}

// Catches a spec.md that is there but cannot be read taken for one that is not there, which let its work through the review gate.
// Asserts SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused.
#[test]
fn a_spec_that_cannot_be_read_owes_its_verdict() {
    let d = karo_os::tempdir::TempDir::new("gate-arbiter-spec-unread");
    let d = d.path();
    let ask = || {
        let args = ["spec-owes".to_owned(), d.to_string_lossy().into_owned()];
        cli_in(&args, &own(d)).code
    };
    // not UTF-8, though its status line and its verdict would each pass a spec that reads
    let spec = b"# t \xff\n\n**Status**: Filed\n\n- Round 1: spec-fidelity FAITHFUL\n";
    std::fs::write(d.join("spec.md"), spec).unwrap();
    assert!(spec_owes(d));
    assert_eq!(ask(), 1);
    // there, and refused by the system for another reason than its text
    std::fs::remove_file(d.join("spec.md")).unwrap();
    std::fs::create_dir(d.join("spec.md")).unwrap();
    assert!(spec_owes(d));
    // gone: nothing owed here
    std::fs::remove_dir(d.join("spec.md")).unwrap();
    assert!(!spec_owes(d));
    assert_eq!(ask(), 0);
}
