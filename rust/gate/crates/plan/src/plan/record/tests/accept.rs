// The round arbiter's accept on one task's plan round is that task's verdict and no other's: it clears no block outside the task's
// section, and it does write the task's own verdict, the one the tick, the push and `karo-gate plan decided` read.

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_os::tempdir::Held;

use serde_json::{json, Value};

use super::super::super::history::History;
use super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::status::{block_status, delta_keys, owed_for, task_current};
use super::super::super::task::task_refusal;
use super::super::super::tests::{feature, git, narrow_bad};
use super::super::nit::arbiter_nit;
use super::super::{arbiter_accept, record_blocks, record_task};
use super::read;

const BEFORE: &str = "# plan\n\n## Shared\n\nthe shared rule.\n\n## T01 the bath\n\n- one tub\n\n### T01 Approach (checklist part A)\n\n1. **The goal.** a bath\n\n## T02 the wells\n\n- a well\n";
// The shared block, T01's and T02's each changed since their CLEAR review.
const AFTER: &str = "# plan\n\n## Shared\n\nthe shared rule, changed.\n\n## T01 the bath\n\n- one tub, by the door\n\n### T01 Approach (checklist part A)\n\n1. **The goal.** a bath\n\n## T02 the wells\n\n- a well, deeper\n";

// Every block of BEFORE reviewed CLEAR, then AFTER written, T01's section reviewed BLOCKED and `trigger` accepted.
fn accepted_on(trigger: &str, review: &str) -> (Held<PathBuf>, Value) {
    let dir = feature(Some(BEFORE), None);
    // the history a verdict is read in is asked of a git held in memory
    git(dir.ancestors().nth(4).unwrap(), &["init", "-q"]);
    let all: serde_json::Map<String, Value> = blocks(BEFORE)
        .into_iter()
        .map(|(k, b, _)| (k, json!(block_digest(&b))))
        .collect();
    record_blocks(
        &dir,
        &json!({"blocks": all, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    plan_files(&dir, AFTER);
    let section = &task_sections(AFTER)["T01"];
    let blocked =
        json!({"section_sha256": digest(section.as_bytes()), "decisions": [narrow_bad()]});
    assert_eq!(
        record_task(&dir, "T01", &blocked, "spec-fidelity", None).unwrap()["verdict"],
        "BLOCKED"
    );
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": review})
        ),
    )
    .unwrap();
    let got = arbiter_accept(&dir, trigger, Some("2026-11-21")).unwrap();
    (dir, json!({"blocks": got.blocks, "tasks": got.tasks}))
}

fn owed_now(dir: &Path) -> Vec<String> {
    let plan = whole_plan(&dir);
    let (owed, blocked) = block_status(&read(dir), &plan, &BTreeSet::new(), None, "");
    owed.into_iter().chain(blocked).collect()
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn an_accept_on_one_task_s_round_clears_that_task_s_blocks_alone() {
    for (trigger, review) in [
        ("ask:243-T01-third-round", "plan"),
        ("round:spec-fidelity|plan:243-x#T01@3", ""),
        ("round:spec-fidelity|plan:243-x#T01-r640@3", ""),
    ] {
        let (dir, got) = accepted_on(trigger, review);
        assert_eq!(got["blocks"], json!(["## T01 the bath"]), "{trigger}");
        assert_eq!(
            owed_now(&dir),
            ["## Shared", "## T02 the wells"],
            "{trigger}: a second task's changed block and a shared one are not the question's"
        );
        let review = read(&dir);
        assert!(review["blocks"]["## Shared"]["declared"] != "round-arbiter");
        assert_eq!(
            review["block_reviews"].as_array().unwrap().last().unwrap()["tasks"],
            json!(["T01"])
        );
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn an_accepted_task_reads_as_decided_where_its_blocks_cannot_carry_it() {
    let (dir, got) = accepted_on("ask:243-T01-third-round", "plan");
    let root = dir.ancestors().nth(4).unwrap();
    // the store the tick, the push, `plan decided` and the builder-stop guard read: the accept, not the reviewer's BLOCKED
    let entry = &read(&dir)["tasks"]["T01"];
    assert_eq!(entry["verdict"], "CLEAR");
    assert_eq!(task_refusal(root, "243", "T01"), "");
    assert_eq!(got["tasks"], json!(["T01"]));
    assert_eq!(entry["declared"], "round-arbiter");
    assert_eq!(
        entry["section_sha256"],
        digest(task_sections(AFTER)["T01"].as_bytes())
    );
    assert_eq!(entry["decisions"][0]["id"], "ask:243-T01-third-round");
    // the reviewer's BLOCKED entry is kept beside the accept, never lost
    assert_eq!(entry["accepted_over"]["verdict"], "BLOCKED");
    assert_eq!(entry["accepted_over"]["declared"], "spec-fidelity");
    // the shared block is still owed, but a tick of T01 asks its own blocks alone
    assert_eq!(owed_for(&dir, &["T01"]), None);
    let history = History::new(&dir.join("plan.md"), "HEAD");
    assert!(delta_keys(&dir, &history).contains(&"## Shared".to_owned()));
    assert!(task_current(&read(&dir), AFTER, "T01", None));
    // the other task is not decided by T01's accept
    assert!(!task_refusal(root, "243", "T02").is_empty());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_question_names_its_scope_and_an_archived_section_clears_nothing() {
    // two tasks named: both sections, and each its verdict
    let (dir, got) = accepted_on("ask:243-plan-T01-T02", "plan");
    assert_eq!(
        got["blocks"],
        json!(["## T01 the bath", "## T02 the wells"])
    );
    assert_eq!(got["tasks"], json!(["T01", "T02"]));
    assert_eq!(owed_now(&dir), ["## Shared"]);
    // a task whose section is archived: nothing recorded, never the whole plan
    let dir = feature(Some(AFTER), None);
    std::fs::write(
        dir.join("plan-done.md"),
        "# done\n\n## T07 the gate\n\n- done\n",
    )
    .unwrap();
    let trigger = "ask:243-T07-third-round";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    let got = arbiter_accept(&dir, trigger, None).unwrap();
    assert!(got.blocks.is_empty() && got.tasks.is_empty() && !got.whole);
    assert!(
        !karo_records::features::review_record::path(&dir).exists()
            || read(&dir).get("tasks").is_none()
    );
    // a task of this feature with no section anywhere is judged by the plan-stage review, as `plan decided` reads it: the whole
    // plan
    task_files(&dir, "# Tasks\n\n- [ ] T01 a\n- [ ] T02 b\n- [ ] T09 c\n");
    let trigger = "ask:243-T09-third-round";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    let got = arbiter_accept(&dir, trigger, None).unwrap();
    assert!(got.whole && got.tasks.is_empty());
    assert_eq!(got.blocks.len(), blocks(AFTER).len());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_task_this_feature_does_not_hold_clears_nothing() {
    // A trigger filed in one feature's log can name a task of another. Such a task, in neither tasks.md nor tasks-done.md, is no
    // question about this plan: read as the whole plan's, its accept would clear blocks nobody asked about.
    let dir = feature(Some(AFTER), None);
    for trigger in [
        "ask:243-T377-third-round",
        "round:spec-fidelity|plan:243-x#T377@3",
    ] {
        std::fs::write(
            dir.join("arbiter.jsonl"),
            format!(
                "{}\n",
                json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
            ),
        )
        .unwrap();
        let got = arbiter_accept(&dir, trigger, None).unwrap();
        assert!(
            got.blocks.is_empty() && got.tasks.is_empty() && !got.whole,
            "{trigger}: {got:?}"
        );
        assert!(!karo_records::features::review_record::path(&dir).exists());
    }
    // ...and a task archived in tasks-done.md is still this feature's
    std::fs::write(
        dir.join("tasks-done.md"),
        "# Done\n\n- [x] T377 the archived one\n",
    )
    .unwrap();
    let trigger = "ask:243-T377-third-round";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    let got = arbiter_accept(&dir, trigger, None).unwrap();
    assert!(got.whole, "{got:?}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_task_named_in_lowercase_is_that_task() {
    // A task id is read in either case: "t01" is T01. Read as naming no task, the trigger would be the whole plan's, and its accept
    // would mark every other task's blocks CLEAR.
    let (dir, got) = accepted_on("ask:243-t01-plan-round3", "plan");
    assert_eq!(got["blocks"], json!(["## T01 the bath"]));
    assert_eq!(got["tasks"], json!(["T01"]));
    assert_eq!(owed_now(&dir), ["## Shared", "## T02 the wells"]);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_removed_block_is_dropped_only_for_the_task_the_question_names() {
    let dir = feature(Some(BEFORE), None);
    let mut all: serde_json::Map<String, Value> = blocks(BEFORE)
        .into_iter()
        .map(|(k, b, _)| (k, json!(block_digest(&b))))
        .collect();
    let plan = format!("{BEFORE}\n### T01 old notes\n\nx\n\n### T02 old notes\n\ny\n");
    plan_files(&dir, &plan);
    for (k, b, _) in blocks(&plan) {
        all.insert(k, json!(block_digest(&b)));
    }
    record_blocks(
        &dir,
        &json!({"blocks": all, "decisions": []}),
        "spec-fidelity",
        None,
    )
    .unwrap();
    plan_files(&dir, BEFORE);
    let trigger = "ask:243-T01-third-round";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    arbiter_accept(&dir, trigger, None).unwrap();
    let have = read(&dir)["blocks"].clone();
    assert!(have.get("### T01 old notes").is_none());
    assert!(have.get("### T02 old notes").is_some());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_task_only_a_heading_names_is_read_as_its_section_and_a_second_accept_keeps_the_reviewer_s() {
    // T03 has no heading of its own: its section is the first heading that names it, as `task_sections` reads it
    let plan = "# plan\n\n## About T03\n\n- shared by T03\n\n## Other\n\n- other\n";
    let dir = feature(Some(plan), None);
    let trigger = "ask:243-T03-third-round";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    let got = arbiter_accept(&dir, trigger, None).unwrap();
    assert_eq!(got.blocks, ["## About T03"]);
    assert_eq!(got.tasks, ["T03"]);
    assert!(read(&dir)["tasks"]["T03"].get("accepted_over").is_none());
    // an accept over the reviewer's BLOCKED, then a second accept: the reviewer's entry is carried forward, never the first accept's
    let (dir, _) = accepted_on("ask:243-T01-third-round", "plan");
    let again = "ask:243-T01-fourth-round";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": again, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    arbiter_accept(&dir, again, None).unwrap();
    let entry = &read(&dir)["tasks"]["T01"];
    assert_eq!(entry["decisions"][0]["id"], again);
    assert_eq!(entry["accepted_over"]["declared"], "spec-fidelity");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_range_of_tasks_is_every_task_in_it() {
    // A range `T<a>-T<b>` names every task from a to b, not its two ends alone, so an accept on it leaves no section between them
    // owed.
    assert_eq!(
        super::super::task_ids("427-plan-T07-T11"),
        ["T07", "T08", "T09", "T10", "T11"]
    );
    assert_eq!(
        super::super::task_ids("t9-t11-and-T10"),
        ["T9", "T10", "T11"]
    );
    // backward, past RANGE_MAX or ending on a lettered id: its two ends alone
    assert_eq!(super::super::task_ids("T11-T07"), ["T11", "T07"]);
    assert_eq!(super::super::task_ids("T1-T500"), ["T1", "T500"]);
    assert_eq!(super::super::task_ids("T07-T09a"), ["T07", "T09a"]);
    assert_eq!(super::super::task_ids("T07a-T09"), ["T07a", "T09"]);
    let plan =
        "# plan\n\n## T01 a\n\n- a\n\n## T02 b\n\n- b\n\n## T03 c\n\n- c\n\n## T04 d\n\n- d\n";
    let dir = feature(Some(plan), None);
    let trigger = "ask:243-plan-T01-T03";
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!(
            "{}\n",
            json!({"trigger": trigger, "ruling": "accept", "review": "plan"})
        ),
    )
    .unwrap();
    let got = arbiter_accept(&dir, trigger, None).unwrap();
    assert_eq!(got.tasks, ["T01", "T02", "T03"]);
    assert_eq!(got.blocks, ["## T01 a", "## T02 b", "## T03 c"]);
}

// Catches the nit an accept asked for leaving its task undecided, so the hand-in refuses (532 T78), and an edit beside the nit
// taken in under it.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn an_accept_s_nit_is_recorded_again_and_covers_no_other_edit() {
    let trigger = "round:spec-fidelity|plan:243-x#T01@3";
    let (dir, _) = accepted_on(trigger, "");
    let root = dir.ancestors().nth(4).unwrap();
    // unedited: each verdict stands, nothing is recorded again
    assert_eq!(
        arbiter_nit(&dir, trigger, "one tub", "a single tub"),
        Ok(Vec::new())
    );
    // NEW stands at another place too ("the"), and the fix is undone at its own alone
    let fixed = AFTER.replace("by the door", "beside the door");
    plan_files(&dir, &fixed);
    assert!(!task_refusal(root, "243", "T01").is_empty());
    assert_eq!(
        arbiter_nit(&dir, trigger, "by", "beside"),
        Ok(vec!["T01's plan verdict".to_owned()])
    );
    assert_eq!(task_refusal(root, "243", "T01"), "");
    assert_eq!(read(&dir)["tasks"]["T01"]["declared"], "round-arbiter");
    // the fix with another edit beside it is refused, and records nothing
    let more = AFTER
        .replace("by the door", "near the door")
        .replace("a bath", "two baths");
    plan_files(&dir, &more);
    let refused = arbiter_nit(&dir, trigger, "beside", "near").unwrap_err();
    assert!(
        refused.contains("T01's plan verdict") && refused.contains("more than the fix"),
        "{refused}"
    );
    assert!(!task_refusal(root, "243", "T01").is_empty());
}

// Catches a section with no record, or a task the plan has no section of, taken as one to record.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn a_nit_with_no_verdict_to_take_it_into_records_nothing() {
    let dir = feature(Some(AFTER), None);
    let trigger = "round:spec-fidelity|plan:243-x#T01-T09@3";
    assert_eq!(arbiter_nit(&dir, trigger, "one", "two"), Ok(Vec::new()));
}
