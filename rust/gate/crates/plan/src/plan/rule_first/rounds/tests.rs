// The rows kept of the verdicts on a task's process rule.

use l7r_gate_core::ci::fixtures::{plan_files, whole_plan};
use l7r_records::features::review_record::{value, RULE_ROUNDS};
use serde_json::{json, Value};

use super::super::super::record::{record, record_blocks, record_task};
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::tests::{put, row, world};
use super::accepted;

const WHO: &str = "spec-fidelity";

// The decisions of a verdict that rules `ruling` on the attempts, and against a decision that is no matter of the rule.
fn ruled(ruling: &str) -> Value {
    let one = |id: &str, ruling: &str| json!({"id": id, "summary": "s", "class": "narrowing", "ruling": ruling, "why": "w", "asks_more": true, "left_out": [{"attempt": "S1", "asks_more": true}]});
    json!([one("Attempts", ruling), one("D1", "NOT LEGITIMATE")])
}

// Would catch a block on the rule that is not kept once the same answers are cleared, one told as of other answers, a verdict on another
// decision counted against the rule, and an arbiter's acceptance of a task whose rule nobody judged;
// and the rows lost, or none added, by a verdict on the whole plan.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_verdicts_kept.
#[test]
fn every_verdict_on_the_rule_is_a_row_with_the_answers_it_judged() {
    let (_root, dir) = world();
    let rows = || {
        value(&dir).unwrap()[RULE_ROUNDS]
            .as_array()
            .unwrap()
            .clone()
    };
    let plan = || whole_plan(&dir);
    let task = |ruling: &str| {
        let sha = digest(task_sections(&plan())["T01"].as_bytes());
        let v = json!({"section_sha256": sha, "decisions": ruled(ruling), "process_rule": row()});
        record_task(&dir, "T01", &v, WHO, Some("2026-12-26")).unwrap();
    };
    task("NOT LEGITIMATE");
    task("LEGITIMATE");
    let two = rows();
    assert_eq!(two[0]["blocked"], json!(["Attempts"]));
    assert_eq!(two[1]["blocked"], json!([]));
    assert_eq!(two[0]["answers_sha256"], two[1]["answers_sha256"]);
    assert_eq!(
        (&two[0]["task"], &two[0]["rule"], &two[0]["by"]),
        (&json!("T01"), &json!("changes A.one"), &json!(WHO))
    );
    // the answers mended, and the verdict on the blocks of the plan
    plan_files(
        &dir,
        &plan().replace("Answer**: changes", "Answer**: serves"),
    );
    let named: serde_json::Map<String, Value> = blocks(&plan())
        .into_iter()
        .filter(|(key, ..)| key.contains("T01 Quieter"))
        .map(|(key, body, _)| (key, json!(block_digest(&body))))
        .collect();
    let v = json!({"blocks": named, "decisions": ruled("NOT LEGITIMATE"), "process_rule": row()});
    record_blocks(&dir, &v, WHO, Some("2026-12-26")).unwrap();
    let three = rows();
    assert_eq!(three.len(), 3);
    assert_ne!(three[2]["answers_sha256"], three[0]["answers_sha256"]);
    // the verdict on the whole plan, whose record is written anew
    let v = json!({"plan_sha256": digest(plan().as_bytes()), "decisions": ruled("LEGITIMATE"), "process_rule": row()});
    record(&dir, &v, WHO, Some("2026-12-26")).unwrap();
    let four = rows();
    assert_eq!(four[..3], three[..]);
    assert_eq!(four[3]["answers_sha256"], three[2]["answers_sha256"]);
    assert_eq!((four.len(), &four[3]["blocked"]), (4, &json!([])));
    let mut kept = value(&dir).unwrap();
    let both = ["T01", "T02"].map(str::to_owned);
    accepted(&mut kept, &dir, &both, "2026-12-27");
    let last = kept[RULE_ROUNDS].as_array().unwrap();
    assert_eq!((last.len(), &last[4]["by"]), (5, &json!("round-arbiter")));
}
