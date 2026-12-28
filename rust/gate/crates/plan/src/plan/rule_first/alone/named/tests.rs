// A block for earlier attempts left out: what its verdict must say of them, and when naming them settles it with no review.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use l7r_os::tempdir::TempDir;
use l7r_records::features::review_record;
use serde_json::{json, Value};

use super::super::super::super::record::{record_blocks, record_task, Stop};
use super::super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::super::tests::run;
use super::super::super::tests::{put, row, world, LINE};
use super::super::{answers_sha, owed, prompt, record, Read};
use super::{settle, settle_plan};

const WHO: &str = "spec-fidelity";

// T01's section: its answers 2, 3 and 4 as given, the others always the same.
fn plan(two: &str, three: &str, four: &str) -> String {
    let two = &format!("`make rule-history`: {two}");
    let past = "none on record: `make rule-history`";
    let said = ["`A.one`", two, three, four, "no", "minor", past];
    let one = |(n, a): (usize, &&str)| {
        let n = n + 1;
        format!("{n}. **q**\n   - **SETTLED BY**: S7\n   - **Answer**: {a}\n")
    };
    let all: String = said.iter().enumerate().map(one).collect();
    format!("# Plan\n\n### T01 Quieter\n\n#### T01 Decisions\n\n**Wording only.** the wake goes.\n\n### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n{all}\n**Changed what was done**: none\n")
}

fn section(dir: &Path) -> String {
    task_sections(&whole_plan(&dir))["T01"].clone()
}

fn block(id: &str, left: &Value) -> Value {
    json!({"id": id, "summary": "s", "class": "narrowing", "ruling": "NOT LEGITIMATE", "why": "w", "asks_more": true, "left_out": left})
}

// The verdict of `decisions` on the answers as they stand, recorded.
fn judged(dir: &Path, decisions: &[Value]) -> Result<Value, Stop> {
    let sha = answers_sha(LINE.trim_end(), &section(dir));
    let v = json!({"answers_sha256": sha, "process_rule": row(), "decisions": decisions});
    record(dir, "T01", &v, WHO, Read::First)
}

// A world whose answers were judged on `decisions`.
fn after(decisions: &[Value]) -> (TempDir, PathBuf) {
    let (root, dir) = world();
    // no attempt but those the verdict names
    std::fs::remove_file(root.join("docs/process/A/history.md")).unwrap();
    plan_files(
        &dir,
        &plan("after S3, none else", "S3: a bug", "`make x`: 1"),
    );
    judged(&dir, decisions).unwrap();
    (root, dir)
}

fn two_left() -> Value {
    json!([{"attempt": "S12 (2026-12-01)", "asks_more": false}, {"attempt": "F400.T02", "asks_more": false}])
}

fn now(dir: &Path, two: &str, three: &str, four: &str) -> Result<Option<String>, String> {
    plan_files(dir, &plan(two, three, four));
    settle(dir, "T01", &section(dir))
}

// The MANIFEST of the dispatch on `text`, and the file opened last.
fn bundled(root: &Path, dir: &Path, text: &str) -> (String, String) {
    let said = prompt(dir, &root.join("out"), "T01", text).unwrap();
    let at = said.split("read ").nth(1).unwrap();
    let manifest = PathBuf::from(at.split(" and the files").next().unwrap());
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    (
        read(&manifest),
        read(&manifest.with_file_name("open-last.md")),
    )
}

// Would catch a second reviewer sent for attempts that ask nothing more, once they are named; the rule cleared with one still unnamed; and
// the block lost from the rows, or its end told as a reviewer's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review, PROCESS_CHANGE_NAMES_ITS_RULE.rule_verdicts_kept.
#[test]
fn naming_attempts_that_ask_nothing_more_settles_the_block() {
    let (root, dir) = after(&[block("Attempts", &two_left())]);
    let why = settle(&dir, "T01", &section(&dir)).unwrap_err();
    assert!(why.contains("S12 (2026-12-01), F400.T02, with why"));
    let why = now(&dir, "after S3 and S12", "S3: a bug", "`make x`: 1").unwrap_err();
    assert!(why.contains("attempts, F400.T02, with why"));
    let decide = || run(&root, &["decide", "999", "T01"]);
    let asked = decide();
    assert_eq!(asked.code, 2);
    let why = "refused - T01 was judged";
    assert!(asked.stderr.contains(why), "{}", asked.stderr);

    let named = plan(
        "after S3, S12 and\n     400 T02",
        "S3: a bug; S12: loose",
        "`make x`: 1",
    );
    plan_files(&dir, &named);
    assert!(owed(&dir, "T01", Some(&section(&dir)), &[]).is_some());
    let done = decide();
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stderr.contains("T01 is CLEAR"));
    assert!(!done.stdout.contains("its process rule alone"));
    assert_eq!(owed(&dir, "T01", Some(&section(&dir)), &[]), None);
    let kept = review_record::value(&dir).unwrap();
    let rows = kept["rule_rounds"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["left_out"], two_left());
    assert_eq!(rows[1]["by"], "make decide");
    assert_eq!(rows[1]["blocked"], json!([]));
    assert!(rows[1].get("left_out").is_none());

    // answers changed after that are a reviewer's again, who is told how the rule was cleared
    plan_files(&dir, &named.replace("minor", "ongoing"));
    let text = section(&dir);
    assert_eq!(settle(&dir, "T01", &text), Ok(None));
    assert!(owed(&dir, "T01", Some(&text), &[]).is_some());
    let (_, last) = bundled(&root, &dir, &text);
    assert!(last.contains("The verdict: CLEAR.\n\nIt was BLOCKED for its answers alone, as below"));
}

// Would catch the rule cleared unread where a reviewer must judge: an attempt that asks more of the work, a block for anything else beside
// it, an attempt disputed, one taken out, another answer or the rule itself changed, and nothing changed at all.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn any_other_block_and_any_other_change_is_judged() {
    let (two, three, four) = ("after S3, S12, 400 T02", "S3: a bug", "`make x`: 1");
    let mut more = two_left();
    more[1]["asks_more"] = json!(true);
    let left = block("Attempts", &two_left());
    for decisions in [
        vec![block("Attempts", &more)],
        vec![left.clone(), block("Reasons", &json!(null))],
        vec![json!({"id": "Process rule", "summary": "s", "class": "within"})],
    ] {
        let (_root, dir) = after(&decisions);
        assert_eq!(now(&dir, two, three, four), Ok(None));
    }
    let (_root, dir) = after(std::slice::from_ref(&left));
    for (two, three, four) in [
        (
            "after S3 and S12. Then another\n     trouble: 400 T02",
            three,
            four,
        ),
        (
            "after S3 and S12\n     - 400 T02 is another trouble",
            three,
            four,
        ),
        ("after S12, 400 T02", three, four),
        ("after S12, 400 T02. S3 is another trouble", three, four),
        (two, "a bug", four),
        (two, three, "`make y`: 2"),
    ] {
        assert_eq!(now(&dir, two, three, four), Ok(None), "{two} {three}");
    }
    let changed = LINE.replace("changes A.one", "serves A.two");
    task_files(&dir, &format!("# Tasks\n\n{changed}"));
    assert_eq!(now(&dir, two, three, four), Ok(None));
    // the very answers that were judged, which name them already
    task_files(&dir, &format!("# Tasks\n\n{LINE}"));
    judged(&dir, &[left]).unwrap();
    assert_eq!(now(&dir, two, three, four), Ok(None));
}

// Would catch a block that does not say whether the attempt asks more of the work, or names none that can be looked for in the answers;
// and a reviewer not told of the form.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_block_for_an_attempt_says_whether_it_asks_more() {
    let dated = json!([{"attempt": "2026-12-01", "asks_more": false}]);
    let (root, dir) = after(&[block("Attempts", &dated)]);
    let done = now(
        &dir,
        "S3, and that of 2026-12-01",
        "S3: a bug",
        "`make x`: 1",
    );
    assert!(done.unwrap().is_some());
    for left in [
        json!(null),
        json!([]),
        json!([{"attempt": "S12"}]),
        json!([{"attempt": "the first", "asks_more": false}]),
    ] {
        let said = judged(&dir, &[block("Attempts", &left)]);
        assert!(matches!(said, Err(Stop::Refused(w)) if w.contains(super::FORM)));
    }
    let text = section(&dir).replace("minor", "ongoing");
    let (manifest, _) = bundled(&root, &dir, &text);
    assert!(manifest.contains(super::FORM));
}

// Would catch a task whose procedure replaces the plan review sent to a second reviewer all the same.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_task_with_a_procedure_is_settled_too() {
    let (root, dir) = after(&[block("Attempts", &two_left())]);
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One.\n\n## Working checklist\n\n- Read.\n\n## Close-out\n\n- The record: `make procedure-close F=<feature> T=<task>`.\n");
    let line = LINE.replace("[touches", "[procedure: conv] [touches");
    task_files(&dir, &format!("# Tasks\n\n{line}"));
    let decide = || run(&root, &["decide", "999", "T01"]);
    let refused = decide();
    assert_eq!(refused.code, 2);
    assert!(refused.stderr.contains("F400.T02"), "{}", refused.stderr);
    plan_files(
        &dir,
        &plan("after S3, S12, 400 T02", "S3: a bug", "`make x`: 1"),
    );
    assert!(decide().stdout.contains("T01 is CLEAR"));
}

// T01's section, its plan reviewed: no small change, and a note beside its answers.
fn whole(two: &str, note: &str) -> String {
    let small = "**Wording only.** the wake goes.";
    plan(two, "S3: a bug", "`make x`: 1").replace(small, &format!("**D1 - {note}.** y"))
}

// The plan review of T01 on `decisions`, recorded by its section, or by its blocks as `make plan-delta` asks.
fn plan_judged(dir: &Path, by_blocks: bool, decisions: &Value) -> Value {
    let text = section(dir);
    let mut v = json!({"process_rule": row(), "decisions": decisions});
    if by_blocks {
        let all = blocks(&text).into_iter();
        let all = all.filter(|(k, ..)| k.starts_with('#'));
        v["blocks"] = all.map(|(k, b, _)| (k, json!(block_digest(&b)))).collect();
        record_blocks(dir, &v, WHO, None).unwrap()
    } else {
        v["section_sha256"] = json!(digest(text.as_bytes()));
        record_task(dir, "T01", &v, WHO, None).unwrap()
    }
}

// Would catch a second plan review sent for attempts that ask nothing more, recorded by the section or by its blocks; the block cleared with
// one unnamed, with the rest of the section changed or after a later verdict on something else; and the clear verdict not standing.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_plan_review_that_blocks_for_nothing_else_is_settled_too() {
    let left = json!([block("Attempts", &two_left())]);
    let named = whole("after S3, S12 and 400 T02", "the wake goes");
    for by_blocks in [true, false] {
        let (root, dir) = world();
        plan_files(&dir, &whole("after S3, none else", "the wake goes"));
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
        plan_judged(&dir, by_blocks, &left);
        let why = settle_plan(&dir, "T01", &section(&dir)).unwrap_err();
        assert!(why.contains("S12 (2026-12-01), F400.T02, with why"));
        plan_files(&dir, &named.replace("the wake goes", "the wake stays"));
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));

        plan_files(&dir, &named);
        let done = settle_plan(&dir, "T01", &section(&dir)).unwrap();
        assert!(done.unwrap().contains("T01 is CLEAR"));
        let kept = review_record::value(&dir).unwrap();
        for (key, body, _) in blocks(&section(&dir)) {
            if key.starts_with('#') {
                let of = &kept["blocks"][&key];
                assert_eq!(of["verdict"], "CLEAR", "{key}");
                assert_eq!(of["sha256"], json!(block_digest(&body)));
            }
        }
        assert_eq!(kept["rule_rounds"][1]["by"], "make decide");
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
        // a verdict since then on something else is the one that stands
        plan_judged(&dir, true, &json!([block("Aim 1", &json!(null))]));
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
        drop(root);
    }
}

// Would catch a plan review of several tasks at once settled for one of them, and one whose answers were not in what was judged.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_review_of_more_than_the_section_is_judged() {
    let (_root, dir) = world();
    let two = "\n### T02 Roof\n\n**D2 - a roof.** z\n";
    plan_files(&dir, &(whole("after S3", "a") + two));
    let left = json!([block("Attempts", &two_left())]);
    let of = |keep: &dyn Fn(&str) -> bool| {
        let all = blocks(&whole_plan(&dir)).into_iter();
        let all = all.filter(|(k, ..)| k.starts_with('#') && keep(k));
        let named: Value = all.map(|(k, b, _)| (k, json!(block_digest(&b)))).collect();
        let v = json!({"blocks": named, "process_rule": row(), "decisions": left});
        record_blocks(&dir, &v, WHO, None).unwrap();
        settle_plan(&dir, "T01", &section(&dir))
    };
    assert_eq!(of(&|k| k != "# Plan"), Ok(None));
    assert_eq!(of(&|k| k == "### T01 Quieter"), Ok(None));
}

// Would catch `make plan-delta` and `make decide` going past a block that naming the attempts settles, and either sending a reviewer for it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn both_verbs_settle_a_plan_review() {
    let (root, dir) = world();
    // no attempt but those the verdict names
    std::fs::remove_file(root.join("docs/process/A/history.md")).unwrap();
    plan_files(&dir, &whole("after S3, none else", "the wake goes"));
    let left = json!([block("Attempts", &two_left())]);
    plan_judged(&dir, true, &left);
    let keys: Vec<String> = blocks(&section(&dir)).into_iter().map(|b| b.0).collect();
    let settled =
        |keys: &[String]| super::super::super::super::settled_in(&dir, &whole_plan(&dir), keys);
    assert_eq!(settled(&[]), Ok(String::new()));
    assert!(settled(&keys).unwrap_err().contains("Name in answer 2"));
    let asked = run(&root, &["delta", "999"]);
    assert!(asked
        .stderr
        .contains("plan-delta: refused - T01 was judged"));
    plan_files(&dir, &whole("after S3, S12 and 400 T02", "the wake goes"));
    let done = run(&root, &["delta", "999"]);
    assert!(done.stdout.contains("T01 is CLEAR"), "{}", done.stderr);
    plan_files(&dir, &whole("after S3, none else", "the wake goes"));
    plan_judged(&dir, false, &left);
    let decide = || run(&root, &["decide", "999", "T01"]);
    let asked = decide();
    assert!(asked.stderr.contains("decide: refused - T01 was judged"));
    plan_files(&dir, &whole("after S3, S12 and 400 T02", "the wake goes"));
    let done = decide();
    assert!(done.stdout.contains("T01 is CLEAR"), "{}", done.stderr);
}

// A decision refused for the words of `answers` alone.
fn worded(id: &str, answers: &[&str]) -> Value {
    let mut d = block(id, &json!(null));
    d["asks_more"] = json!(false);
    d["answers"] = json!(answers);
    d
}

// [`whole`] with a list on the lane answered beside it, and the same list copied there for another task.
fn with_lane(two: &str, note: &str, lane: &str) -> String {
    let list = |whose: &str, a: &str| {
        format!("\n### T01 Questions: Lane, changed (docs/process/question-lists/lane.md){whose}\n\n1. **q**\n   - **Answer**: {a}\n2. **q**\n   - **Answer**: the runner\n")
    };
    whole(two, note) + &list("", lane) + &list(", for T07", "its own")
}

// Would catch a second plan review sent for answers whose words alone were wrong, once they are mended; the section cleared with one of them
// as it was, or respelled alone; and its end told as a reviewer's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_block_for_answers_alone_is_settled_once_they_change() {
    let refused = json!([
        worded("Lane 1", &["Lane 1"]),
        worded("Process change 4", &["Process change 4"]),
        block("Attempts", &two_left()),
    ]);
    for by_blocks in [true, false] {
        let (_root, dir) = world();
        plan_files(&dir, &with_lane("after S3", "a", "it waits on nothing"));
        plan_judged(&dir, by_blocks, &refused);
        let settled = || settle_plan(&dir, "T01", &section(&dir));
        let why = settled().unwrap_err();
        assert!(why.contains("S12 (2026-12-01), F400.T02, with why"));
        assert!(why.contains("Mend as the verdict says: Lane 1, Process change 4."));
        let two = "after S3, S12 and 400 T02";
        plan_files(&dir, &with_lane(two, "a", "It waits, on nothing."));
        let why = settled().unwrap_err();
        assert!(why.contains("Lane 1, Process change 4.") && !why.contains("Name in answer 2"));
        let mended = with_lane(two, "a", "it waits on the runner's own tick");
        plan_files(&dir, &mended);
        assert!(settled().unwrap_err().contains("says: Process change 4."));
        plan_files(&dir, &mended.replace("`make x`: 1", "`make x`: 9 a day"));
        let done = settled().unwrap().unwrap();
        assert!(done.contains("T01 is CLEAR"));
        assert!(done.contains("F400.T02; Lane 1, Process change 4 changed"));
        let kept = review_record::value(&dir).unwrap();
        let of = &kept["blocks"]["### T01 Quieter"];
        assert_eq!(
            (&of["verdict"], &of["declared"]),
            (&json!("CLEAR"), &json!("make decide"))
        );
        assert_eq!(settled(), Ok(None));
    }
}

// Would catch a section cleared unread where a reviewer must judge: a refused decision that asks more of the work, an answer disputed or taken
// out, and any change but to the answers named - another answer, the same number of another list or of its copy, a decision, or the rule on
// the task's line.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_change_beside_the_answers_named_is_judged() {
    let (_root, dir) = world();
    let now = |text: &str| {
        plan_files(&dir, text);
        settle_plan(&dir, "T01", &section(&dir))
    };
    let was = with_lane("after S3", "a", "nothing");
    let mended = with_lane("after S3", "a", "the runner's tick");
    let judged = |decisions: &Value| {
        plan_files(&dir, &was);
        plan_judged(&dir, true, decisions);
    };
    judged(&json!([
        worded("Lane 1", &["Lane 1"]),
        block("D1", &json!(null))
    ]));
    assert_eq!(now(&mended), Ok(None));
    judged(&json!([worded("Lane 1", &["Lane 1"])]));
    let taken_out = mended.split("\n### T01 Questions: Lane").next().unwrap();
    for text in [
        &with_lane("after S3", "a", "disputed: the verdict misread it"),
        taken_out,
        &with_lane("after S3", "b", "the runner's tick"),
        &with_lane("after S3, S12", "a", "the runner's tick"),
        &mended.replace("`make x`: 1", "`make x`: 9"),
        &mended.replace("S3: a bug", "S3: too loose"),
        &mended.replace("its own", "its other"),
        &mended.replace("Answer**: the runner\n", "Answer**: the watchdog\n"),
    ] {
        assert_eq!(now(text), Ok(None), "{text}");
    }
    let line = LINE.replace("changes A.one", "serves A.two");
    task_files(&dir, &format!("# Tasks\n\n{line}"));
    assert_eq!(now(&mended), Ok(None));
    task_files(&dir, &format!("# Tasks\n\n{LINE}"));
    assert!(now(&mended).unwrap().is_some());
}

// Would catch a rule judged alone sent to a second reviewer for the words of a reason, or cleared with the answer as it was.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_reason_in_a_rule_judged_alone_is_settled_too() {
    let (_root, dir) = after(&[worded("Reasons", &["Process change 3"])]);
    let two = "after S3, none else";
    let why = settle(&dir, "T01", &section(&dir)).unwrap_err();
    assert!(why.contains("says: Process change 3."));
    assert_eq!(now(&dir, two, "too loose", "`make y`: 2"), Ok(None));
    let done = now(&dir, two, "not recorded, by its entry", "`make x`: 1");
    assert!(done.unwrap().unwrap().contains("Process change 3 changed"));
    // the row so cleared keeps what refused it, which a second run must not ask to have mended again
    assert_eq!(settle(&dir, "T01", &section(&dir)), Ok(None));
    let again = now(&dir, two, "not recorded, by its entry", "`make z`: 3");
    assert_eq!(again, Ok(None));
}

// Would catch a refused decision that does not say whether it asks more of the work, or names no answer that is there; and a reviewer not told
// of the form.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_refused_decision_says_whether_it_asks_more() {
    let (root, dir) = world();
    plan_files(&dir, &with_lane("after S3", "a", "nothing"));
    let mut silent = worded("Lane 1", &["Lane 1"]);
    silent.as_object_mut().unwrap().remove("asks_more");
    for bad in [
        silent,
        worded("Lane 1", &[]),
        worded("Lane 1", &["Lane"]),
        worded("Lane 1", &["Lane 0"]),
        worded("Lane 9", &["Lane 9"]),
        worded("Hook 1", &["Lane 1", "Hook 1"]),
    ] {
        let sha = digest(section(&dir).as_bytes());
        let v = json!({"section_sha256": sha, "process_rule": row(), "decisions": [bad]});
        let said = record_task(&dir, "T01", &v, WHO, None);
        assert!(matches!(said, Err(Stop::Refused(w)) if w.contains(super::MORE)));
    }
    let (manifest, _) = bundled(&root, &dir, &section(&dir));
    assert!(manifest.contains(super::MORE));
    // a list of another task's, and one of this task's that was not judged
    let other = "\n### T02 Roof\n\n**D2 - a roof.** z\n\n### T02 Questions: Hook, a new hook (docs/process/question-lists/hooks.md)\n\n1. **q**\n   - **Answer**: x\n";
    plan_files(&dir, &(with_lane("after S3", "a", "nothing") + other));
    let hook = json!([worded("Hook 1", &["Hook 1"])]);
    let sha = digest(section(&dir).as_bytes());
    let v = json!({"section_sha256": sha, "process_rule": row(), "decisions": hook});
    assert!(record_task(&dir, "T01", &v, WHO, None).is_err());
    let text = whole_plan(&dir);
    let mut own = blocks(&text)
        .into_iter()
        .filter(|b| b.0 == "### T01 Quieter");
    let (key, body, _) = own.next().unwrap();
    let mut named = json!({});
    named[key] = json!(block_digest(&body));
    let v = json!({"blocks": named, "process_rule": row(), "decisions": [worded("Lane 1", &["Lane 1"])]});
    assert!(record_blocks(&dir, &v, WHO, None).is_err());
}
