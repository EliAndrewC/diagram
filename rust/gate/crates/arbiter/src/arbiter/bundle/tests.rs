// The arbiter's bundle end to end, on a scratch record with a check state, an owed record and a feature.

// A root carrying an empty environment, so that a test never reads the session's exports.
fn own(root: &std::path::Path) -> karo_text::env::Rooted {
    karo_text::env::Rooted::with(root.to_path_buf(), &[])
}

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use serde_json::json;

use super::*;
use crate::record::bundle::tests::{args, held as scratch, state};
use karo_gate_core::ci::fixtures::{commit_all, git, put};

fn feature(root: &Path) {
    programs(root);
    put(
        root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/500-f\"}",
    );
    put(root, "specs/open/features/500-f/spec.md", "the spec");
    put(
        root,
        "specs/open/features/500-f/request.md",
        "the GM's words",
    );
    karo_records::features::testkit::review(&root.join("specs/open/features/500-f"), &json!({"block_reviews": [{"blocks": ["### T1 a"], "verdict": "BLOCKED", "reviewed": "d", "decisions": []}, {"blocks": ["### T1 a"], "verdict": "CLEAR", "reviewed": "d", "decisions": []}]}).to_string());
    put(root, "specs/open/features/500-f/plan.md", "the plan");
    task_files(
        &root.join("specs/open/features/500-f"),
        "# Tasks\n\n- [ ] T1 the plan's task\n",
    );
}

fn owed(root: &Path, value: &serde_json::Value) {
    std::fs::write(
        root.join(".git").join("arbiter-owed.json"),
        value.to_string(),
    )
    .unwrap();
}

// What the project adds, by programs of a line each.
fn programs(root: &Path) {
    let files = "grep -q '\"q:0094\"' && echo research/questions/0094-trade.html || :";
    let listed = [
        ("subject-files", files),
        ("round-cause", "printf '## What owes the capped round\\n\\n'; cat"),
        ("question", "printf '## What the project says of it\\n\\n'; cat"),
        ("question-unstated", "in=$(cat); case $in in *'a route'*) case $in in *'\"text\":\"r\"'*'\"text\":'*) echo 'a file given twice' ;; *'\"text\":\"r\"'*) echo 'a route with no result' ;; esac ;; esac"),
    ];
    super::project::tests::lists(root, &listed);
}

fn bundle_cli(root: &Path, extra: &[&str]) -> Reply {
    let r = root.to_string_lossy().into_owned();
    let mut a = vec!["--root", r.as_str()];
    a.extend(extra);
    cli_in(&args(&a), &own(std::path::Path::new(".")))
}

#[test]
fn a_round_trigger_and_its_rounds() {
    let root = scratch("arbiter-bundle-round");
    feature(&root);
    let reply = root.join("r.md");
    put(&root, "r.md", "1. a finding raised about the passage on 0094\nEDIT research/questions/0094-trade.html\n<<<\nAn unmarked claim.\n===\nA marked claim.\n>>>\n");
    state(
        &root,
        &json!({"feature": "500-f", "rounds": {"quote-check|q:0094": 1}, "dispatches": {
            "a": {"check": "quote-check", "subjects": ["q:0094"], "t": 1.0, "state": "returned", "reply": reply.to_string_lossy(), "owed": ["a note changed"]},
            "b": {"check": "record-format", "subjects": ["q:0094"], "t": 2.0, "state": "returned", "reply": reply.to_string_lossy()},
            "c": {"check": "quote-check", "subjects": ["q:0094"], "t": 3.0, "state": "returned", "manifest": "/tmp/m"}
        }}),
    );
    let out = root.join("out");
    let o = out.to_string_lossy().into_owned();
    let refused = bundle_cli(&root, &["round:quote-check|q:0094@2", "--out", &o]);
    assert_eq!(refused.code, 2);
    assert!(refused
        .stderr
        .contains("no reply kept for round 2 (quote-check, bundle /tmp/m)"));
    assert!(!out.exists());
    let r = bundle_cli(
        &root,
        &[
            "round:quote-check|q:0094@2",
            "--out",
            &o,
            "--missing-ok",
            "the reply was pruned",
        ],
    );
    assert_eq!(r.code, 0);
    assert!(r.stdout.ends_with("arbiter-bundle: dispatch `round-arbiter` on that MANIFEST; it records its own ruling (make arbiter-ruled)\n"));
    let text = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    for part in [
        "## Rounds - quote-check on q:0094",
        "The owed round is the counter's round 2",
        "Owed by: a note changed",
        "## The last answered round's EDITs",
        "## What owes the capped round",
        "## The round counter",
        "## Missing from the record (bundled anyway: the reply was pruned)",
        "## The cascade",
        "## The feature",
    ] {
        assert!(text.contains(part));
    }
    assert!(out.join("round-1-quote-check.md").is_file() && out.join("edits.diff").is_file());
    assert_eq!(
        bundle_cli(&root, &["round:quote-check|q:0094@5", "--out", &o]).code,
        2
    );
    let none = bundle_cli(&root, &["round:intro-check|q:0094@1", "--out", &o]);
    assert!(none
        .stderr
        .contains("no dispatch of intro-check on q:0094 in the check state"));
    let default = bundle_cli(
        &root,
        &[
            "round:quote-check|q:0094@2",
            "--missing-ok",
            "the reply was pruned",
        ],
    );
    assert!(default.stdout.starts_with(
        &default_root()
            .join("arbiter-round-quote-check-q-0094-2/MANIFEST.md")
            .to_string_lossy()
            .into_owned()
    ));
}

#[test]
fn an_ask_s_bundle_and_a_busy_out() {
    // the spec rounds read a fixture's transcripts, not this machine's
    let none = scratch("arbiter-no-transcripts");
    super::reviews::TRANSCRIPTS.with(|t| *t.borrow_mut() = Some(none.to_path_buf()));
    let root = scratch("arbiter-bundle-kinds");
    feature(&root);
    owed(
        &root,
        &json!({
            "ask:probe": {"kind": "ask", "detail": "Does ROUND_CAP hold at 12 ft? The plan review rounds, and two knots here.", "unit": ""},
            "reversal:research/questions/0094-trade.html@1": {"kind": "reversal", "detail": "A -> B -> A"}
        }),
    );
    put(&root, "e/route.txt", "the route rolled");
    let o = root.join("out").to_string_lossy().into_owned();
    let ev = root.join("e/route.txt").to_string_lossy().into_owned();
    let ask = bundle_cli(
        &root,
        &[
            "ask:probe",
            "--out",
            &o,
            "--evidence",
            &format!("{ev} /no/such"),
        ],
    );
    assert_eq!(ask.code, 0);
    let text = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    for part in ["## The question\n\nDoes ROUND_CAP", "## The evidence the question cites", "## What the project says of it\n\n{\"texts\":[\"Does ROUND_CAP hold at 12 ft?", "## The plan review's rounds", "## Edits between rounds\n\n`edits.diff` beside this file: the last 20 commits touching specs/open/features/500-f/plan.md"] {
        assert!(text.contains(part));
    }
    put(&root, "busy", "a file where the bundle goes");
    assert_eq!(
        bundle_cli(
            &root,
            &["ask:x", "--out", &root.join("busy").to_string_lossy()]
        )
        .code,
        1
    );
}

// The reversals, a red gate and the review rounds, apart from the ask's test because together they ran over the 0.1 s a test may take.
#[test]
fn reversals_red_gates_and_reviews() {
    // the spec rounds read a fixture's transcripts, not this machine's
    let none = scratch("arbiter-no-transcripts");
    super::reviews::TRANSCRIPTS.with(|t| *t.borrow_mut() = Some(none.to_path_buf()));
    let root = scratch("arbiter-bundle-kinds");
    feature(&root);
    owed(
        &root,
        &json!({
            "ask:probe": {"kind": "ask", "detail": "Does ROUND_CAP hold at 12 ft? The plan review rounds, and two knots here.", "unit": ""},
            "reversal:research/questions/0094-trade.html@1": {"kind": "reversal", "detail": "A -> B -> A"},
            "red-gate@2026-10-19T00:59:47Z": {"kind": "red-gate", "detail": "a second red make done in a row", "unit": ""}
        }),
    );
    let o = root.join("out").to_string_lossy().into_owned();
    let file = root
        .join("research/questions/0094-trade.html")
        .to_string_lossy()
        .into_owned();
    for trigger in [
        "reversal:research/questions/0094-trade.html@1",
        &format!("reversal:{file}@1"),
        "reversal:q:0094@1",
    ] {
        let r = bundle_cli(&root, &[trigger, "--out", &o]);
        assert_eq!(r.code, 0);
    }
    assert!(bundle_cli(&root, &["reversal:no/such.html@1", "--out", &o])
        .stderr
        .contains("a reversal with no check rounds on "));
    assert_eq!(
        bundle_cli(&root, &["red-gate@2026-10-19T00:59:47Z", "--out", &o]).code,
        0
    );
    assert_eq!(
        bundle_cli(&root, &["round:spec-fidelity|plan:500-f#T1@3", "--out", &o]).code,
        0
    );
    assert!(std::fs::read_to_string(root.join("out/MANIFEST.md"))
        .unwrap()
        .contains("## The plan review's rounds"));
    assert_eq!(
        bundle_cli(&root, &["round:spec-fidelity|500-f#1@3", "--out", &o]).code,
        0
    );
    assert!(std::fs::read_to_string(root.join("out/MANIFEST.md"))
        .unwrap()
        .contains("## Rounds - the spec review of 500-f"));
    put(&root, ".git/review-verdicts/building-review--x.json", "{}");
    owed(
        &root,
        &json!({"round:building-review|building-review--x@3": {"kind": "round", "unit": "building-review|building-review--x"}}),
    );
    assert_eq!(
        bundle_cli(
            &root,
            &["round:building-review|building-review--x@3", "--out", &o]
        )
        .code,
        0
    );
    assert!(std::fs::read_to_string(root.join("out/MANIFEST.md"))
        .unwrap()
        .contains("## The earlier rounds (from the verdict record"));
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds: a batch holds the active feature's rounds and says how many others it leaves.
#[test]
fn a_batch_and_the_command_line() {
    let root = scratch("arbiter-bundle-batch");
    feature(&root);
    let reply = root.join("r.md");
    put(&root, "r.md", "clean - 0 findings\n");
    state(
        &root,
        &json!({"feature": "500-f", "rounds": {"quote-check|q:0094": 2}, "dispatches": {
            "a": {"check": "quote-check", "subjects": ["q:0094"], "t": 1.0, "state": "returned", "reply": reply.to_string_lossy()},
            "b": {"check": "quote-check", "subjects": ["q:0094"], "t": 2.0, "state": "returned", "reply": reply.to_string_lossy()}
        }}),
    );
    let o = root.join("out").to_string_lossy().into_owned();
    assert!(bundle_cli(&root, &["--batch", "--out", &o])
        .stderr
        .contains("no round trigger is owed a ruling"));
    owed(
        &root,
        &json!({"round:quote-check|q:0094@3": {"kind": "round", "unit": "quote-check|q:0094"}, "round:building-review|building-review--x@3": {"kind": "round", "unit": "building-review|building-review--x", "feature": "999-other"},
            "round:quote-check|q:0095@3": {"kind": "round", "unit": "quote-check|q:0095", "feature": "999-other"}}),
    );
    let batch = bundle_cli(&root, &["--batch", "--out", &o]);
    assert_eq!(batch.code, 0);
    let text = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    assert!(
        text.contains(
            "- `round:quote-check|q:0094@3` - its bundle: `round-quote-check-q-0094-3/MANIFEST.md`"
        ) && text.contains("Left out - owed in another feature")
            && text.contains(
                "\n1 round trigger(s) of other features' or page queues' pages are left out"
            )
            && !text.contains("q:0095")
    );
    // with none of its own owed, the batch says whose are
    owed(
        &root,
        &json!({"round:quote-check|q:0095@3": {"kind": "round", "unit": "quote-check|q:0095", "feature": "999-other"}}),
    );
    assert!(bundle_cli(&root, &["--batch", "--out", &o])
        .stderr
        .contains(
            "nothing to batch; 1 owed by other features' pages or left to a running page queue - name one no queue is ruling: TRIGGERS="
        ));
    // the reply form asks `reviewer` of the batch and of each exception, as `make arbiter-ruled BATCH=1` refuses a round's accept
    // without it
    let asked = text
        .matches("\"reviewer\": \"upheld|overturned (a round's accept)\"")
        .count();
    assert_eq!(asked, 2);
    assert!(bundle_cli(
        &root,
        &[
            "--batch",
            "--triggers",
            "round:quote-check|q:0094@9",
            "--out",
            &o
        ]
    )
    .stderr
    .contains("a named round is not its unit's next"));
    owed(
        &root,
        &json!({"round:intro-check|q:0094@1": {"kind": "round", "unit": "intro-check|q:0094"}}),
    );
    assert!(bundle_cli(&root, &["--batch", "--out", &o])
        .stderr
        .contains("round:intro-check|q:0094@1: no dispatch of intro-check"));
    assert_eq!(bundle_cli(&root, &["--batch"]).code, 2);
    put(&root, "busy", "x");
    owed(
        &root,
        &json!({"round:quote-check|q:0094@3": {"kind": "round", "unit": "quote-check|q:0094"}}),
    );
    assert_eq!(
        bundle_cli(
            &root,
            &["--batch", "--out", &root.join("busy/sub").to_string_lossy()]
        )
        .code,
        1
    );
    assert_eq!(bundle_cli(&root, &["round-3@449-T065-plan"]).code, 2);
    assert_eq!(bundle_cli(&root, &[]).code, 2);
    for short in ["gone", "a b"] {
        let refused = bundle_cli(&root, &["ask:x", "--missing-ok", short]);
        assert_eq!(refused.code, 2, "{short}");
        assert!(refused.stderr.contains("two words and eight characters"));
    }
    assert_eq!(bundle_cli(&root, &["--bogus"]).code, 2);
    assert_eq!(bundle_cli(&root, &["--check-ask", "which word?"]).code, 0);
    put(&root, "e/r.txt", "r");
    let e = root.join("e/r.txt").to_string_lossy().into_owned();
    let e = format!("{e} {e} /no/such");
    let ask = bundle_cli(&root, &["--check-ask", "is a route fit?", "--evidence", &e]);
    assert!(ask.code == 2 && ask.stderr == "arbiter-ask: a route with no result\n");
    assert_eq!(
        crate::arbiter::cli(&args(&[
            "bundle",
            "--root",
            &root.to_string_lossy(),
            "--check-ask",
            "x"
        ]))
        .code,
        0
    );
    assert_eq!(batch_dir("Round:A--B"), "round-a-b");
}

#[test]
fn the_rare_paths_of_the_arbiters_bundle() {
    let root = scratch("arbiter-bundle-rare");
    feature(&root);
    state(
        &root,
        &json!({"feature": "other", "dispatches": {"a": {"check": "quote-check", "subjects": ["q:0094"], "t": 1.0}}}),
    );
    let o = root.join("out").to_string_lossy().into_owned();
    let missing = bundle_cli(&root, &["round:quote-check|q:0094@1", "--out", &o]);
    assert!(missing
        .stderr
        .contains("no reply kept for round 1 (quote-check, bundle ?)"));
    owed(
        &root,
        &json!({"reversal:x@1": {"kind": "reversal", "unit": "no/such/thing.txt"}, "reversal:y@1": {"kind": "reversal", "unit": "q:0777"}}),
    );
    assert!(bundle_cli(&root, &["reversal:x@1", "--out", &o])
        .stderr
        .contains("a reversal with no check rounds on no/such/thing.txt"));
    assert!(bundle_cli(&root, &["reversal:y@1", "--out", &o])
        .stderr
        .contains("a reversal with no check rounds on q:0777 and no history of ?"));
    let plain = crate::checks::scratch("arbiter-bundle-plain");
    assert!(rounds_section(&plain, &plain, "c", "s", "t")
        .unwrap()
        .kept
        .is_empty());
    assert_eq!(counted(&own(&plain), "u"), 0);
    assert_eq!(counted(&own(&root), "quote-check|q:0094"), 0);
    put(&root, ".tooling/feature.json", "{}");
    assert_eq!(counted(&own(&root), "quote-check|q:0094"), 0);
    feature(&root);
    owed(
        &root,
        &json!({"round:quote-check|q:0094@1": {"kind": "round", "unit": "quote-check|q:0094"}}),
    );
    let spec = root.join("specs/open/features/500-f/spec.md");
    std::fs::set_permissions(&spec, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    let failed = bundle_cli(
        &root,
        &["--batch", "--out", &o, "--missing-ok", "a probe asked"],
    );
    std::fs::set_permissions(&spec, std::os::unix::fs::PermissionsExt::from_mode(0o644)).unwrap();
    assert_eq!(failed.code, 1);
}

#[test]
fn a_trigger_naming_a_feature_or_task_it_cannot_resolve_is_refused_naming_the_form() {
    // a feature named by its path, not its directory name, must not be bundled: it would then be ruled in the active feature's log,
    // whose accept clears that feature's blocks
    let root = scratch("arbiter-bundle-form");
    feature(&root);
    let o = root.join("out").to_string_lossy().into_owned();
    for (trigger, said) in [
        (
            "round:spec-fidelity|plan:specs/open/features/500-f#T1@3",
            "names no feature",
        ),
        (
            "round:spec-fidelity|plan:500-f#T377@3",
            "names no task of 500-f",
        ),
        (
            "round:spec-fidelity|specs/open/features/500-f#1@3",
            "names no feature",
        ),
        (
            "ask:501-elsewhere",
            "names feature 501, which 0 directories",
        ),
    ] {
        let r = bundle_cli(&root, &[trigger, "--out", &o]);
        assert_eq!(r.code, 2, "{trigger}: {}", r.stderr);
        assert!(r.stderr.contains(said), "{trigger}: {}", r.stderr);
        let form = [
            "`round:spec-fidelity|plan:<NNN-slug>#<Tnn>@<n>`",
            "`round:spec-fidelity|<NNN-slug>#<pass>@<n>`",
            "`ask:<NNN>-<slug>`",
        ]
        .iter()
        .any(|f| r.stderr.contains(f));
        assert!(form, "{trigger}: {}", r.stderr);
    }
    // a batch's named round is checked too, and an owed ask's REVIEW=plan task
    let r = bundle_cli(
        &root,
        &[
            "--batch",
            "--triggers",
            "round:spec-fidelity|plan:specs/open/features/500-f#T1@3",
            "--out",
            &o,
        ],
    );
    assert!(r.stderr.contains("names no feature"), "{}", r.stderr);
    owed(
        &root,
        &json!({"ask:500-T9-q": {"kind": "ask", "unit": "", "feature": "500-f", "review": "plan"}}),
    );
    let r = bundle_cli(&root, &["ask:500-T9-q", "--out", &o]);
    assert!(
        r.stderr.contains("names T9, no task of 500-f"),
        "{}",
        r.stderr
    );
}

// A red-gate trigger no guard owes is refused, naming the owed ones. The id is easily taken from a Phase line, seconds off the one the
// tripwire keyed, and a ruling on it discharges nothing, so that the next landing is refused for the real one.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds: a ruled trigger is not bundled again.
#[test]
fn a_red_gate_trigger_no_guard_owes_is_refused_naming_the_owed_ones() {
    let root = scratch("arbiter-bundle-unowed-red");
    feature(&root);
    let o = root.join("out").to_string_lossy().into_owned();
    let none = bundle_cli(&root, &["red-gate@2026-11-27T09:39:16Z", "--out", &o]);
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("no red-gate trigger is owed now"));
    owed(
        &root,
        &json!({
            "red-gate@2026-11-27T09:39:13Z": {"kind": "red-gate", "detail": "a second red make done in a row", "unit": ""},
            "ask:probe": {"kind": "ask", "detail": "a question", "unit": ""}
        }),
    );
    let wrong = bundle_cli(&root, &["red-gate@2026-11-27T09:39:16Z", "--out", &o]);
    assert_eq!(wrong.code, 2);
    assert!(wrong
        .stderr
        .contains("red-gate@2026-11-27T09:39:16Z is owed by no guard"));
    assert!(wrong
        .stderr
        .contains("make arbiter-bundle TRIGGER=red-gate@2026-11-27T09:39:13Z"));
    assert!(!wrong.stderr.contains("ask:probe"));
    assert!(!root.join("out").exists());
    let right = bundle_cli(&root, &["red-gate@2026-11-27T09:39:13Z", "--out", &o]);
    assert_eq!(right.code, 0);
    // ruled, the trigger is popped from the owed record: a second bundle of it says it is ruled
    owed(&root, &json!({}));
    put(
        &root,
        "specs/open/features/500-f/arbiter.jsonl",
        &format!(
            "{}\n",
            json!({"trigger": "red-gate@2026-11-27T09:39:13Z", "ruling": "continue"})
        ),
    );
    let again = bundle_cli(&root, &["red-gate@2026-11-27T09:39:13Z", "--out", &o]);
    assert_eq!(again.code, 2);
    assert!(again.stderr.contains("is already ruled"));
}

// Where no feature resolves (no owed row naming one, no active feature), the bundle still reads the feature that a round trigger's
// unit names (`trigger_feature_dir`), the fallback behind `home::resolve`.
#[test]
fn a_round_trigger_naming_a_feature_is_bundled_there_with_no_active_feature() {
    let root = scratch("arbiter-bundle-unit-feature");
    feature(&root);
    put(&root, ".tooling/feature.json", "{}");
    put(&root, ".git/review-verdicts/500-f.json", "{}");
    owed(
        &root,
        &json!({"round:building-review|500-f@3": {"kind": "round", "unit": "building-review|500-f"}}),
    );
    let o = root.join("out").to_string_lossy().into_owned();
    let r = bundle_cli(&root, &["round:building-review|500-f@3", "--out", &o]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let manifest = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    assert!(manifest.contains("from specs/open/features/500-f"),);
}

// A plan round's trigger naming a task that the map moved is read in the feature it moved to, its old directory gone; a spec round's,
// which names no task, in the directory it names.
#[test]
fn a_plan_round_naming_a_moved_task_is_read_in_its_new_feature() {
    let root = karo_os::tempdir::TempDir::new("bundle-moved");
    for d in [
        "specs/open/features/489-next",
        "specs/open/features/413-money",
    ] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    put(
        &root,
        karo_records::features::moved::MAP,
        "477 T241\t489 T7\t2026-12-17\n477 T9\t777 T1\t2026-12-17\n477 T8\tS118\t2026-12-25\n",
    );
    assert_eq!(
        trigger_feature_dir(&root, "round:plan-review|plan:477-lane#T8@3"),
        Some(root.join("specs/open/standalone-tasks"))
    );
    assert_eq!(
        trigger_feature_dir(&root, "round:plan-review|plan:477-lane#T241@3"),
        Some(root.join("specs/open/features/489-next"))
    );
    assert_eq!(
        trigger_feature_dir(&root, "round:spec-fidelity|413-money#1@6"),
        Some(root.join("specs/open/features/413-money"))
    );
    assert_eq!(
        trigger_feature_dir(&root, "round:plan-review|plan:477-lane#T5@3"),
        None
    );
    // moved to a number no directory holds: no directory, not guessed
    assert_eq!(
        trigger_feature_dir(&root, "round:plan-review|plan:477-lane#T9@3"),
        None
    );
}

// The ruling ask:501-T32-third-plan-round: a builder's staged edit was left out, so a changed plan section was recorded CLEAR unread.
#[test]
fn a_staged_edit_and_an_unstaged_one_are_both_in_the_edits_between_rounds() {
    let root = scratch("arbiter-bundle-staged");
    put(&root, "plan.md", "the plan\n");
    put(&root, "notes.md", "the notes\n");
    git(&root, &["add", "-A"]);
    commit_all(&root, "the plan");
    put(&root, "plan.md", "the plan, a decision reversed\n");
    git(&root, &["add", "-A"]);
    put(&root, "notes.md", "the notes, longer\n");
    let files = ["plan.md".to_owned(), "notes.md".to_owned()];
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    edits_part(&root, &out, &files, &mut Vec::new()).unwrap();
    let edits = std::fs::read_to_string(out.join("edits.diff")).unwrap();
    for line in ["+the plan, a decision reversed", "+the notes, longer"] {
        assert!(edits.contains(line), "{line}\n{edits}");
    }
}

// The edits a capped plan review's bundle shows are those of the file its task's section stands in. Would catch a bundle that looks in
// plan.md alone: a standalone task's had no edits, its home having no plan.md, and a feature's task file showed the plan's.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped: the capped round is ruled on with its own task's edits.
#[test]
fn a_plan_review_shows_the_edits_of_its_tasks_own_file() {
    let root = scratch("arbiter-bundle-own");
    let task = |id: &str| format!("---\nid: {id}\ntitle: t\ntype: Hook\n---\n\nwhy\n");
    let home = "specs/open/standalone-tasks";
    let feature = "specs/open/features/483-p";
    for d in [home.to_owned(), format!("{feature}/tasks/closed")] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    put(&root, &format!("{home}/S7.md"), &task("S7"));
    put(&root, &format!("{feature}/plan.md"), "# plan\n");
    let done = format!("{feature}/tasks/closed/F483.T02.md");
    put(&root, &done, &task("F483.T02"));
    let shown = |d: &str, task: Option<&str>, given: &[&str]| {
        let mut files: Vec<String> = given.iter().map(|f| (*f).to_owned()).collect();
        with_plan(&root, &root.join(d), task, &mut Vec::new(), &mut files);
        files
    };
    for subject in ["S7", "S7-rule"] {
        assert_eq!(shown(home, Some(subject), &[]), [format!("{home}/S7.md")]);
    }
    assert_eq!(shown(feature, Some("T02"), &[]), [done]);
    // a task that is a section of the plan, and files the session named itself
    let plan = [format!("{feature}/plan.md")];
    assert_eq!(shown(feature, Some("T01"), &[]), plan);
    assert_eq!(shown(home, Some("S7"), &["a.md"]), ["a.md"]);
}
