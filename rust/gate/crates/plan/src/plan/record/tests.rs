// A verdict derived, kept per block, and declined without its reviewer.

use serde_json::{json, Value};

use super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::status::{owed, task_current};
use super::super::tests::{current, feature, git, narrow_bad, narrow_ok, within, PLAN, PLAN_TASKS};
use super::{
    arbiter_accept, derive_verdict, house_style, record, record_blocks, record_task, slim_record,
    Stop,
};
use crate::checks::scratch;

fn read(dir: &std::path::Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(l7r_records::features::review_record::path(&dir)).unwrap(),
    )
    .unwrap()
}

fn refusal<T: std::fmt::Debug>(got: Result<T, Stop>) -> String {
    match got.unwrap_err() {
        Stop::Refused(why) | Stop::Declined(why) => why,
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_malformed_decision_is_refused() {
    for (decision, why) in [
        (
            json!({"id": "P1", "summary": "s", "class": "maybe"}),
            "class must be",
        ),
        (
            json!({"id": "P1", "summary": "s", "class": "narrowing"}),
            "needs a ruling",
        ),
        (
            json!({"id": "P1", "summary": "s", "class": "within", "ruling": "LEGITIMATE"}),
            "carries no ruling",
        ),
        (
            json!({"summary": "s", "class": "within"}),
            "id and a summary",
        ),
    ] {
        assert!(refusal(derive_verdict(&[decision])).contains(why));
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_verdict_is_derived_from_the_rulings() {
    assert_eq!(derive_verdict(&[]), Ok("CLEAR"));
    assert_eq!(derive_verdict(&[within(), narrow_ok()]), Ok("CLEAR"));
    assert_eq!(derive_verdict(&[within(), narrow_bad()]), Ok("BLOCKED"));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn recording_declines_without_the_reviewer_and_refuses_what_it_cannot_trust() {
    let dir = feature(Some(PLAN), None);
    let sf = "spec-fidelity";
    assert!(
        refusal(record(&dir, &current(&[], "CLEAR", PLAN), "main", None))
            .contains("only the `spec-fidelity` subagent")
    );
    assert!(refusal(record(
        &dir,
        &current(&[], "CLEAR", "another plan"),
        sf,
        None
    ))
    .contains("plan changed while it was being reviewed"));
    assert!(refusal(record(
        &dir,
        &current(&[narrow_bad()], "CLEAR", PLAN),
        sf,
        None
    ))
    .contains("says CLEAR but its rulings make it BLOCKED"));
    assert!(refusal(record(
        &dir,
        &json!({"plan_sha256": digest(PLAN.as_bytes())}),
        sf,
        None
    ))
    .contains("decisions must be a list"));
    assert!(refusal(record(
        &feature(None, None),
        &current(&[], "CLEAR", PLAN),
        sf,
        None
    ))
    .contains("no plan.md"));
    assert!(!l7r_records::features::review_record::path(&dir).exists());
    let out = record(
        &dir,
        &json!({"plan_sha256": digest(PLAN.as_bytes()), "decisions": [narrow_bad()]}),
        sf,
        Some("2026-09-13"),
    )
    .unwrap();
    assert!(
        out["verdict"] == "BLOCKED" && out["reviewed"] == "2026-09-13" && out["declared"] == sf
    );
    assert_eq!(owed(&dir).unwrap().0, "plan-review-blocked");
    record(&dir, &current(&[within()], "CLEAR", PLAN), sf, None).unwrap();
    assert_eq!(owed(&dir), None);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_task_section_carries_its_own_decision_verdict() {
    let dir = feature(Some(PLAN_TASKS), None);
    let sf = "spec-fidelity";
    record(&dir, &current(&[within()], "CLEAR", PLAN_TASKS), sf, None).unwrap();
    let secs = task_sections(PLAN_TASKS);
    assert!(
        secs.keys().eq(["T05", "T06"])
            && secs["T05"].starts_with("## T05")
            && !secs["T05"].contains("a well")
    );
    let sha = digest(secs["T05"].as_bytes());
    assert!(matches!(
        record_task(
            &dir,
            "T05",
            &json!({"section_sha256": sha, "decisions": []}),
            "main",
            None
        ),
        Err(Stop::Declined(_))
    ));
    assert!(refusal(record_task(
        &dir,
        "T09",
        &json!({"section_sha256": sha, "decisions": []}),
        sf,
        None
    ))
    .contains("no section naming T09"));
    assert!(refusal(record_task(
        &dir,
        "T05",
        &json!({"section_sha256": "x", "decisions": []}),
        sf,
        None
    ))
    .contains("changed while"));
    assert!(refusal(record_task(
        &dir,
        "T05",
        &json!({"section_sha256": sha}),
        sf,
        None
    ))
    .contains("must be a list"));
    assert_eq!(
        record_task(
            &dir,
            "T05",
            &json!({"section_sha256": sha, "decisions": [within()]}),
            sf,
            None
        )
        .unwrap()["verdict"],
        "CLEAR"
    );
    assert_eq!(
        record_task(
            &dir,
            "T05",
            &json!({"plan_sha256": sha, "decisions": [within()]}),
            sf,
            None
        )
        .unwrap()["verdict"],
        "CLEAR"
    );
    let review = read(&dir);
    assert!(
        task_current(&review, PLAN_TASKS, "T05", None)
            && !task_current(&review, PLAN_TASKS, "T06", None)
    );
    let grown = PLAN_TASKS.replace(
        "- the bath 10 x 8 ft (GUESS)\n",
        "- the bath 10 x 8 ft (GUESS)\n- a second bath for guests\n",
    );
    std::fs::write(dir.join("plan.md"), &grown).unwrap();
    assert_eq!(owed(&dir).unwrap().0, "plan-review-stale");
    record_task(&dir, "T05", &json!({"section_sha256": digest(task_sections(&grown)["T05"].as_bytes()), "decisions": [within()]}), sf, None).unwrap();
    assert_eq!(owed(&dir), None);
    record(&dir, &current(&[within()], "CLEAR", &grown), sf, None).unwrap();
    assert!(read(&dir)["tasks"].get("T05").is_some());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_clear_task_section_records_its_blocks_reviewed() {
    let dir = feature(Some(PLAN_TASKS), None);
    let grown = PLAN_TASKS.replace(
        "- the bath 10 x 8 ft (GUESS)\n",
        "- the bath 10 x 8 ft (GUESS)\n- a second bath\n",
    );
    std::fs::write(dir.join("plan.md"), &grown).unwrap();
    let sha = digest(task_sections(&grown)["T05"].as_bytes());
    let narrowing = json!({"id": "P2", "summary": "a module", "class": "narrowing", "ruling": "NOT LEGITIMATE", "asks_more": true});
    record_task(
        &dir,
        "T05",
        &json!({"section_sha256": sha, "decisions": [narrowing]}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert!(read(&dir).get("blocks").is_none());
    record_task(
        &dir,
        "T05",
        &json!({"section_sha256": sha, "decisions": [within()]}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    let recorded = read(&dir)["blocks"].as_object().unwrap().clone();
    let expect: Vec<String> = blocks(&grown)
        .into_iter()
        .map(|(k, ..)| k)
        .filter(|k| k.contains("T05"))
        .collect();
    assert_eq!(recorded.keys().cloned().collect::<Vec<_>>(), expect);
    assert!(recorded.values().all(|v| v["verdict"] == "CLEAR"));
}

// A BLOCKED section verdict is a round of the review-round guard's count: a row of `block_reviews` naming the section's blocks,
// without which a third dispatch would go unheld. Its blocks' own verdicts stay unrecorded (only a CLEAR is their review), and the
// same entry recorded again is the same round.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged, PLAN_REVIEWED_BEFORE_TICK.recorded_again_one_round.
#[test]
fn a_blocked_task_section_is_a_round_of_its_blocks() {
    let dir = feature(Some(PLAN_TASKS), None);
    let sha = digest(task_sections(PLAN_TASKS)["T05"].as_bytes());
    let narrowing = json!({"id": "P2", "summary": "a module", "class": "narrowing", "ruling": "NOT LEGITIMATE", "asks_more": true});
    let blocked = json!({"section_sha256": sha, "decisions": [narrowing]});
    let sf = "spec-fidelity";
    record_task(&dir, "T05", &blocked, sf, Some("2026-11-25")).unwrap();
    record_task(&dir, "T05", &blocked, sf, Some("2026-11-25")).unwrap();
    // on a later day too, which once counted a round more (S1229)
    record_task(&dir, "T05", &blocked, sf, Some("2026-11-26")).unwrap();
    let expect: Vec<String> = blocks(PLAN_TASKS)
        .into_iter()
        .map(|(k, ..)| k)
        .filter(|k| k.contains("T05"))
        .collect();
    let rows = || {
        read(&dir)["block_reviews"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(rows().len(), 1);
    assert_eq!(rows()[0]["verdict"], "BLOCKED");
    assert_eq!(rows()[0]["tasks"], json!(["T05"]));
    assert_eq!(rows()[0]["blocks"], json!(expect));
    assert!(read(&dir).get("blocks").is_none());
    let again = json!({"section_sha256": sha, "decisions": [narrowing, within()]});
    record_task(&dir, "T05", &again, sf, None).unwrap();
    assert_eq!(rows().len(), 2);
    record_task(
        &dir,
        "T05",
        &json!({"section_sha256": sha, "decisions": [within()]}),
        sf,
        None,
    )
    .unwrap();
    let verdicts: Vec<Value> = rows().iter().map(|r| r["verdict"].clone()).collect();
    assert_eq!(
        verdicts,
        [json!("BLOCKED"), json!("BLOCKED"), json!("CLEAR")]
    );
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_verdict_s_free_text_is_written_in_the_house_style_its_keys_as_given() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let brit = format!("gr{}", "ey");
    let got = house_style(Some(&json!([{"id": format!("D1-{brit}"), "class": "within", "why": format!("a {brit} band, <q>a {brit} quoted</q>"), "n": 3}, format!("{brit}")]))).unwrap();
    assert_eq!(
        got[0],
        json!({"id": "D1-gray", "class": "within", "why": format!("a gray band, <q>a {brit} quoted</q>"), "n": 3})
    );
    assert_eq!(got[1], "gray");
    assert_eq!(house_style(None), None);
}

// A British spelling left in the record fails the style check, so the id, a straight-quoted word (that check holds straight
// quotes only in a prose file) and a nested list are written in the house style, a curly quotation and a code span as given.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_recorded_verdict_is_written_in_the_house_style_its_id_and_straight_quotes_too() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let (brit, en) = (format!("behavio{}", "ur"), '\u{2013}');
    let dir = feature(Some(PLAN), None);
    let decision = json!({"id": format!("D9r residual: the old {brit} {en} kept"), "class": "within",
        "summary": format!("the \"{brit}\" field, \u{201c}{brit}\u{201d} and `{brit}` as given"), "why": [format!("a {brit} row")]});
    record(
        &dir,
        &current(&[decision], "CLEAR", PLAN),
        "spec-fidelity",
        Some("2026-11-20"),
    )
    .unwrap();
    let written =
        std::fs::read_to_string(l7r_records::features::review_record::path(&dir)).unwrap();
    let got = &read(&dir)["decisions"][0];
    assert_eq!(got["id"], "D9r residual: the old behavior - kept");
    assert_eq!(
        got["summary"],
        format!("the \"behavior\" field, \u{201c}{brit}\u{201d} and `{brit}` as given")
    );
    assert_eq!(got["why"][0], "a behavior row");
    assert!(!written.contains(en), "{written}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_block_review_names_each_block_and_a_removal_leaves_the_record() {
    let plan = "# p\n\n## A\n\nx\n\n## B\n\ny\n";
    let dir = feature(Some(plan), None);
    let sf = "spec-fidelity";
    let sha = block_digest("## A\n\nx\n\n");
    assert!(matches!(
        record_blocks(
            &dir,
            &json!({"blocks": {"## A": sha}, "decisions": []}),
            "main",
            None
        ),
        Err(Stop::Declined(_))
    ));
    assert!(
        refusal(record_blocks(&dir, &json!({"blocks": {}}), sf, None))
            .contains("must name each block")
    );
    assert!(refusal(record_blocks(
        &dir,
        &json!({"blocks": {"## Z": "x"}, "decisions": []}),
        sf,
        None
    ))
    .contains("no block '## Z'"));
    assert!(refusal(record_blocks(
        &dir,
        &json!({"blocks": {"## A": "abcdefabcdefabcdef"}, "decisions": []}),
        sf,
        None
    ))
    .contains("its digest is not abcdefabcdef"));
    assert!(refusal(record_blocks(
        &dir,
        &json!({"blocks": {"## A": sha}}),
        sf,
        None
    ))
    .contains("decisions must be a list"));
    let got = record_blocks(
        &dir,
        &json!({"blocks": {"## A": sha}, "decisions": []}),
        sf,
        Some("2026-01-01"),
    )
    .unwrap();
    assert!(got["verdict"] == "CLEAR" && got["blocks"] == json!(["## A"]));
    assert_eq!(read(&dir)["block_reviews"][0]["reviewed"], "2026-01-01");
    let blocked = record_blocks(
        &dir,
        &json!({"blocks": {"(removed) ## A": "removed"}, "decisions": [narrow_bad()]}),
        sf,
        None,
    )
    .unwrap();
    assert_eq!(blocked["verdict"], "BLOCKED");
    assert!(read(&dir)["blocks"].get("## A").is_some());
    // a CLEAR on a removed block's older text leaves the verdict of the block of that key the plan still holds
    record_blocks(
        &dir,
        &json!({"blocks": {"(removed) ## A": "removed"}, "decisions": []}),
        sf,
        None,
    )
    .unwrap();
    assert_eq!(read(&dir)["blocks"]["## A"]["sha256"], sha.as_str());
    std::fs::write(dir.join("plan.md"), "# p\n\n## B\n\ny\n").unwrap();
    record_blocks(
        &dir,
        &json!({"blocks": {"(removed) ## A": "removed"}, "decisions": []}),
        sf,
        None,
    )
    .unwrap();
    assert!(read(&dir)["blocks"].get("## A").is_none());
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn a_changed_decisions_block_owes_the_approach_answered_again() {
    let root = scratch("plan-owes-again");
    let first = "# p\n\n### T05 Decisions\n\n**D1 - x.** first\n";
    let dir = super::super::tests::feature_at(&root, Some(first), None, "243-x");
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n",
    )
    .unwrap();
    let key = "### T05 Decisions";
    let first = block_digest("### T05 Decisions\n\n**D1 - x.** first\n");
    let once = record_blocks(
        &dir,
        &json!({"blocks": {key: first}, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert!(once.get("approach_owed").is_none());
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    let changed = "### T05 Decisions\n\n**D1 - x.** a wholly different rule stated here\n";
    std::fs::write(dir.join("plan.md"), format!("# p\n\n{changed}")).unwrap();
    let again = record_blocks(
        &dir,
        &json!({"blocks": {key: block_digest(changed)}, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert!(again["approach_owed"][0]
        .as_str()
        .unwrap()
        .contains("re-decided:### T05 Decisions"));
    let typo = "### T05 Decisions\n\n**D1 - x.** a wholly different rule stated heer\n";
    std::fs::write(dir.join("plan.md"), format!("# p\n\n{typo}")).unwrap();
    let plan = std::fs::read_to_string(dir.join("plan.md")).unwrap();
    assert!(plan.contains("heer"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "c"]);
    let typod = record_blocks(
        &dir,
        &json!({"blocks": {key: block_digest(typo)}, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    assert!(typod.get("approach_owed").is_none());
    let block = "### T05 Approach (re-answered 2026-10-17T22:10Z)

1. a
";
    let redone = "### T05 Decisions

**D1 - x.** yet another rule altogether and more words

";
    std::fs::write(
        dir.join("plan.md"),
        format!(
            "# p

{redone}{block}"
        ),
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "re-decided with its answer"]);
    let together = json!({"blocks": {key: block_digest(redone), "### T05 Approach (re-answered 2026-10-17T22:10Z)": block_digest(block)}, "decisions": []});
    assert!(record_blocks(&dir, &together, "spec-fidelity", None)
        .unwrap()
        .get("approach_owed")
        .is_none());
}

// A bundle's one Decisions block is each listed task's, so a change to it after its CLEAR owes every one its Approach, and a bundle's one
// re-answered block, reviewed beside it, answers for every one. Red where a heading is read for a single task alone.
// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn a_bundle_s_changed_decisions_block_owes_each_listed_task_its_approach() {
    let root = scratch("plan-owes-bundle");
    let key = "### T05, T06b, S07 Decisions";
    let block = |rule: &str| format!("{key}\n\n**D1 - x.** {rule}\n\n");
    let first = block("first");
    let dir =
        super::super::tests::feature_at(&root, Some(&format!("# p\n\n{first}")), None, "243-x");
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    let list = root.join("docs/process/approach-checklist.md");
    std::fs::write(list, "## A. x\n\n1. one\n").unwrap();
    let review = |blocks: Value| {
        let got = json!({"blocks": blocks, "decisions": []});
        record_blocks(&dir, &got, "spec-fidelity", None).unwrap()
    };
    assert!(review(json!({key: block_digest(&first)}))
        .get("approach_owed")
        .is_none());
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    let changed = block("a wholly different rule stated here");
    std::fs::write(dir.join("plan.md"), format!("# p\n\n{changed}")).unwrap();
    let again = review(json!({key: block_digest(&changed)}));
    let owed: Vec<&str> = again["approach_owed"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(owed.len(), 3);
    for (line, task) in owed.iter().zip(["T05", "T06b", "S07"]) {
        assert!(line.contains(&format!("{key} - {task} owes")));
    }
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "changed"]);
    let redone = block("yet another rule altogether and more words");
    let head = "### T05, T06b Approach (re-answered 2026-10-17T22:10Z)";
    let answer = format!("{head}\n\n1. a\n");
    std::fs::write(dir.join("plan.md"), format!("# p\n\n{redone}{answer}")).unwrap();
    let left = review(json!({key: block_digest(&redone), head: block_digest(&answer)}));
    let left = left["approach_owed"].as_array().unwrap();
    assert_eq!(left.len(), 1);
    assert!(left[0].as_str().unwrap().contains("- S07 owes"));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_arbiter_s_accept_is_the_plan_s_verdict() {
    let plan = "# p\n\n## A\n\nx\n";
    let dir = feature(Some(plan), None);
    let trigger = "round:spec-fidelity|plan:243-x#T01@3";
    assert!(refusal(arbiter_accept(&dir, "not-a-plan-round", None))
        .contains("is not a plan review's round trigger"));
    assert!(matches!(
        arbiter_accept(&dir, trigger, None),
        Err(Stop::Declined(_))
    ));
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!("\n{}\n", json!({"trigger": trigger, "ruling": "continue"})),
    )
    .unwrap();
    assert!(matches!(
        arbiter_accept(&dir, trigger, None),
        Err(Stop::Declined(_))
    ));
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!("{}\n", json!({"trigger": trigger, "ruling": "accept"})),
    )
    .unwrap();
    let named = arbiter_accept(&dir, trigger, Some("2026-01-01")).unwrap();
    assert_eq!(named.blocks, ["## A", "preamble"]);
    let review = read(&dir);
    assert_eq!(review["blocks"]["## A"]["declared"], "round-arbiter");
    assert_eq!(review["block_reviews"][0]["decisions"][0]["id"], trigger);
    assert_eq!(owed(&dir), None);
    let asked = "ask:449-plan";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": asked, "ruling": "process-fault", "review": "plan"})
        ),
    )
    .unwrap();
    std::fs::write(dir.join("plan.md"), "# p\n").unwrap();
    assert_eq!(
        arbiter_accept(&dir, asked, None).unwrap().blocks,
        ["preamble"]
    );
    assert!(read(&dir)["blocks"].get("## A").is_none());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_record_from_before_block_verdicts_is_slimmed_its_verdicts_kept() {
    let review = json!({"plan_text": "# p\n", "verdict": "CLEAR", "reviewed": "2026-01-01", "tasks": {"T1": {"verdict": "CLEAR", "section_text": "x"}}});
    let slim = slim_record(&review);
    assert!(slim.get("plan_text").is_none() && slim["tasks"]["T1"].get("section_text").is_none());
    assert_eq!(slim["blocks"]["preamble"]["reviewed"], "2026-01-01");
    assert_eq!(slim_record(&json!({"blocks": {}})), json!({"blocks": {}}));
}

mod accept;

// Catches a review whose reviewer corrects its verdict and records it again counted as two rounds (S1839's, 2026-12-26, which had its
// second review refused as a third round), BLOCKED or CLEAR, by task or by block; and a second review of the same text counted as none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.recorded_again_one_round.
#[test]
fn a_verdict_its_running_review_records_again_is_one_round() {
    let dir = feature(Some(PLAN_TASKS), None);
    let root = l7r_records::features::lookup::place_of(&dir).0;
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let review_by = |aid: &str| {
        let hold = json!({"feature": "243-x", "task": "T05", "t": l7r_os::iso::now(), "state": "running", "aid": aid});
        let holds = json!({"plan_holds": {"t": hold}});
        std::fs::write(root.join(".git/plan-holds.json"), holds.to_string()).unwrap();
    };
    let sf = "spec-fidelity";
    let sha = digest(task_sections(PLAN_TASKS)["T05"].as_bytes());
    let by_task = |decisions: Value| {
        let review = json!({"section_sha256": sha, "decisions": decisions});
        record_task(&dir, "T05", &review, sf, None).unwrap();
    };
    let verdicts = || -> Vec<String> {
        let all = read(&dir)["block_reviews"].as_array().cloned().unwrap();
        let said = all.iter().map(|r| r["verdict"].as_str().unwrap());
        said.map(str::to_owned).collect()
    };
    review_by("one");
    by_task(json!([narrow_bad()]));
    by_task(json!([narrow_bad(), within()]));
    assert_eq!(verdicts(), ["BLOCKED"]);
    review_by("two");
    by_task(json!([narrow_bad()]));
    assert_eq!(verdicts(), ["BLOCKED", "BLOCKED"]);
    by_task(json!([within()]));
    by_task(json!([within(), within()]));
    assert_eq!(verdicts(), ["BLOCKED", "CLEAR"]);
    let named: serde_json::Map<String, Value> = blocks(PLAN_TASKS)
        .into_iter()
        .filter(|(k, ..)| k.contains("T05"))
        .map(|(k, b, _)| (k, json!(block_digest(&b))))
        .collect();
    review_by("three");
    for _ in 0..2 {
        let review = json!({"blocks": named, "decisions": [within()]});
        record_blocks(&dir, &review, sf, None).unwrap();
    }
    assert_eq!(verdicts(), ["BLOCKED", "CLEAR", "CLEAR"]);
}
