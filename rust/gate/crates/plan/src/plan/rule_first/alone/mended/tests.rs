// A finding that names no harm is ended by the line that says how it was mended, and one with a harm by a second look at it alone.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use karo_os::tempdir::TempDir;
use karo_records::features::review_record;
use serde_json::{json, Value};

use super::super::super::super::record::{record_blocks, record_task};
use super::super::super::super::sections::{block_digest, blocks, digest, task_sections};
use super::super::super::super::tests::run;
use super::super::super::tests::{put, row, world, LINE};
use super::super::{answers_sha, owed, prompt, record, Read};
use super::{names_alone, settle, settle_plan};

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

fn block(id: &str, harm: &str) -> Value {
    json!({"id": id, "summary": "s", "class": "narrowing", "ruling": "NOT LEGITIMATE", "why": "w", "harm": harm})
}

// The verdict of `decisions` on the rule as it stands alone, recorded.
fn judged(dir: &Path, decisions: &[Value]) {
    let sha = answers_sha(LINE.trim_end(), &section(dir));
    let v = json!({"answers_sha256": sha, "process_rule": row(), "decisions": decisions});
    record(dir, "T01", &v, WHO, Read::First).unwrap();
}

// A world whose rule was judged alone on `decisions`.
fn after(decisions: &[Value]) -> (TempDir, PathBuf) {
    let (root, dir) = world();
    // no attempt but those the verdict names
    std::fs::remove_file(root.join("docs/process/A/history.md")).unwrap();
    plan_files(
        &dir,
        &plan("after S3, none else", "S3: a bug", "`make x`: 1"),
    );
    judged(&dir, decisions);
    (root, dir)
}

// The plan with `lines` put at the end of T01's section.
fn say(dir: &Path, lines: &str) {
    plan_files(dir, &format!("{}\n\n{lines}\n", whole_plan(dir).trim_end()));
}

// The MANIFEST of the dispatch `said`, and the file opened last where there is one.
fn bundled(said: &str) -> (String, String) {
    let at = said.split("read ").nth(1).unwrap();
    let manifest = PathBuf::from(at.split(" and the files").next().unwrap());
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    (
        read(&manifest),
        read(&manifest.with_file_name("open-last.md")),
    )
}

// Would catch a second reviewer sent for findings with no harm, the rule cleared with one of them unsaid or said with no how, a line wrapped
// or in a list not read, and the block lost from the rows or its end told as a reviewer's.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round, PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_verdicts_kept.
#[test]
fn a_finding_with_no_harm_is_ended_by_the_line_that_says_how_it_was_mended() {
    let (root, dir) = after(&[block("Attempts", ""), block("Process  change 4", " ")]);
    let decide = || run(&root, &["decide", "999", "T01"]);
    say(
        &dir,
        "**Mended.** Attempts: S12 is named\n\n**Mended.** Process change 4:\n",
    );
    let asked = decide();
    assert_eq!(asked.code, 2);
    let why = "refused - T01 was judged BLOCKED";
    assert!(asked.stderr.contains(why), "{}", asked.stderr);
    assert!(
        asked.stderr.contains("- Process  change 4: s w") && !asked.stderr.contains("- Attempts")
    );
    assert!(owed(&dir, "T01", Some(&section(&dir)), &[]).is_some());

    say(
        &dir,
        "- **Mended.** Process\n  change 4: the figure is given",
    );
    let done = decide();
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stderr.contains("T01 is CLEAR"), "{}", done.stderr);
    assert!(!done.stdout.contains("its process rule alone"));
    assert_eq!(owed(&dir, "T01", Some(&section(&dir)), &[]), None);
    let kept = review_record::value(&dir).unwrap();
    let rows = kept["rule_rounds"].as_array().unwrap();
    assert_eq!((rows.len(), &rows[1]["by"]), (2, &json!("make decide")));
    assert_eq!(rows[1]["blocked"], json!([]));

    // answers changed after that are a reviewer's again, who is told how the rule was cleared
    plan_files(&dir, &whole_plan(&dir).replace("minor", "ongoing"));
    let text = section(&dir);
    assert_eq!(settle(&dir, "T01", &text), Ok(None));
    let (_, last) = bundled(&prompt(&dir, &root.join("out"), "T01", &text).unwrap());
    assert!(last.contains(
        "The verdict: CLEAR.\n\nIt was BLOCKED for the findings below, none of which named a harm"
    ));
}

// Would catch a finding that names a harm passed on a line, its smaller neighbor left unmended before the second look, the reviewer not told
// the harm, and a line that answered an earlier verdict taken for this one's.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round.
#[test]
fn a_finding_with_a_harm_is_a_reviewer_s_again() {
    let (root, dir) = after(&[
        block("Reasons", "the gate lets it by"),
        block("Attempts", ""),
    ]);
    say(&dir, "**Mended.** Reasons: it is right now");
    assert!(settle(&dir, "T01", &section(&dir))
        .unwrap_err()
        .contains("- Attempts: s w"));
    say(&dir, "\n**Mended.** Attempts: S12 is named\n### T01 More\n");
    let text = section(&dir);
    assert_eq!(settle(&dir, "T01", &text), Ok(None));
    let (manifest, last) = bundled(&prompt(&dir, &root.join("out"), "T01", &text).unwrap());
    assert!(last.contains("HARM: the gate lets it by"));
    assert!(manifest.contains("blocked on with a HARM: can that still happen?"));
    judged(&dir, &[block("Attempts", "")]);
    assert!(settle(&dir, "T01", &section(&dir)).is_err());
    say(&dir, "**Mended.** Attempts: and S13");
    assert!(settle(&dir, "T01", &section(&dir)).unwrap().is_some());
}

// Would catch a rule that nobody asked for passed on the mend of another finding, and one the reviewer asked for sent to a second round.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn another_rule_is_settled_only_where_a_finding_asked_for_it() {
    for (id, clear) in [
        ("Attempts", false),
        ("Process rule", true),
        ("No rule", true),
    ] {
        let (_root, dir) = after(&[block(id, "")]);
        let changed = LINE.replace("changes A.one", "serves A.two");
        task_files(&dir, &format!("# Tasks\n\n{changed}"));
        say(&dir, &format!("**Mended.** {id}: it serves A.two"));
        assert_eq!(
            settle(&dir, "T01", &section(&dir)).unwrap().is_some(),
            clear
        );
        let kept = review_record::value(&dir).unwrap();
        let rule = if clear {
            "serves A.two"
        } else {
            "changes A.one"
        };
        assert_eq!(kept["process_rules"]["T01"]["rule"], rule);
    }
}

// Would catch a task whose procedure replaces the plan review sent to a second reviewer all the same.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_task_with_a_procedure_is_settled_too() {
    let (root, dir) = after(&[block("Attempts", "")]);
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One.\n\n## Working checklist\n\n- Read.\n\n## Close-out\n\n- The record: `make procedure-close F=<feature> T=<task>`.\n");
    let line = LINE.replace("[touches", "[procedure: conv] [touches");
    task_files(&dir, &format!("# Tasks\n\n{line}"));
    let decide = || run(&root, &["decide", "999", "T01"]);
    let refused = decide();
    assert_eq!(refused.code, 2);
    assert!(refused.stderr.contains("- Attempts"), "{}", refused.stderr);
    say(&dir, "**Mended.** Attempts: S12 is named");
    assert!(decide().stdout.contains("T01 is CLEAR"));
}

// T01's section, its plan reviewed: no small change, and a note beside its answers.
fn whole(note: &str) -> String {
    let small = "**Wording only.** the wake goes.";
    plan("after S3", "S3: a bug", "`make x`: 1").replace(small, &format!("**D1 - {note}.** y"))
}

// The plan review of T01 on `decisions`, recorded by its section, or by its blocks as `make plan-delta` asks.
fn plan_judged(dir: &Path, by_blocks: bool, decisions: &Value) {
    let text = section(dir);
    let mut v = json!({"decisions": decisions});
    if by_blocks {
        let all = blocks(&text).into_iter();
        let all = all.filter(|(k, ..)| k.starts_with('#'));
        v["blocks"] = all.map(|(k, b, _)| (k, json!(block_digest(&b)))).collect();
        record_blocks(dir, &v, WHO, None).unwrap();
    } else {
        v["section_sha256"] = json!(digest(text.as_bytes()));
        record_task(dir, "T01", &v, WHO, None).unwrap();
    }
}

// Would catch a second plan review sent for findings with no harm, recorded by the section or by its blocks, and the mends of the plan itself
// held against it; the clear row counted as a reviewer's; and a finding with a harm, or a later verdict, passed.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round, PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_plan_review_is_settled_too() {
    for by_blocks in [true, false] {
        let (_root, dir) = world();
        plan_files(&dir, &whole("the wake goes"));
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
        plan_judged(&dir, by_blocks, &json!([block("D1", "")]));
        assert!(settle_plan(&dir, "T01", &section(&dir)).is_err());
        plan_files(&dir, &whole("the wake is said once"));
        say(&dir, "**Mended.** D1: said once");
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
        let rows = kept["block_reviews"].as_array().unwrap();
        assert_eq!(rows.last().unwrap()["declared"], "make decide");
        assert!(rows[0].get("declared").is_none());
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
        plan_judged(&dir, true, &json!([block("Aim 1", "it hides the fault")]));
        say(&dir, "**Mended.** Aim 1: no");
        assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
    }
}

// Would catch a plan review of several tasks at once settled for one of them.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round.
#[test]
fn a_review_of_more_than_the_section_is_judged() {
    let (_root, dir) = world();
    let two = "\n### T02 Roof\n\n**D2 - a roof.** z\n";
    plan_files(&dir, &(whole("a") + two));
    let all = blocks(&whole_plan(&dir)).into_iter();
    let all = all.filter(|(k, ..)| k.starts_with("##"));
    let named: Value = all.map(|(k, b, _)| (k, json!(block_digest(&b)))).collect();
    let v = json!({"blocks": named, "decisions": [block("D2", "")]});
    record_blocks(&dir, &v, WHO, None).unwrap();
    assert_eq!(settle_plan(&dir, "T01", &section(&dir)), Ok(None));
}

// Would catch `make plan-delta` and `make decide` going past a block that a line would end, and either sending a reviewer for it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round.
#[test]
fn both_verbs_settle_a_plan_review() {
    for (by_blocks, verb) in [
        (true, &["delta", "999"][..]),
        (false, &["decide", "999", "T01"]),
    ] {
        let (root, dir) = world();
        std::fs::remove_file(root.join("docs/process/A/history.md")).unwrap();
        plan_files(&dir, &whole("the wake goes"));
        plan_judged(&dir, by_blocks, &json!([block("D1", "")]));
        let asked = run(&root, verb);
        assert!(
            asked.stderr.contains("refused - T01 was judged"),
            "{}",
            asked.stderr
        );
        say(&dir, "**Mended.** D1: so");
        let done = run(&root, verb);
        assert!(done.stdout.contains("T01 is CLEAR"), "{}", done.stderr);
    }
}

// Would catch the second look sent out as a whole review, the harm it is about not given, a block that no round judged passed over, and a first
// round, or one after a CLEAR, told that it is a second.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round.
#[test]
fn a_second_look_is_at_the_harm_alone() {
    let (_root, dir) = world();
    plan_files(&dir, &whole("the wake goes"));
    let text = section(&dir);
    let all: Vec<String> = blocks(&text).into_iter().map(|b| b.0).collect();
    let keys: Vec<(String, Option<String>)> = all
        .into_iter()
        .filter(|k| k.starts_with('#'))
        .map(|k| (k, None))
        .collect();
    let look = |keys: &[(String, Option<String>)]| super::second_look(&dir, keys);
    assert_eq!(look(&keys), "");
    let two = json!([block("D1", "work is lost"), block("D2", "")]);
    plan_judged(&dir, true, &two);
    let said = look(&keys);
    assert!(said.contains("- D1: work is lost\n") && !said.contains("D2"));
    assert!(said.contains("Rule on nothing else"));
    let more = [&keys[..], &[("### T01 New".to_owned(), None)]].concat();
    assert!(look(&more).contains("rest of this page says: ### T01 New."));
    plan_judged(&dir, true, &json!([]));
    assert_eq!(look(&keys), "");
}

// Would catch the reviewer not told what its verdict was taken for, and a landed change's block for a name alone told from one with a harm.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_verdict_is_told_by_its_kinds() {
    let of = |d: &[Value]| json!({"decisions": d});
    let both = of(&[block("D1", "work is lost"), block("Attempts", "")]);
    assert_eq!(
        super::kinds(&both),
        "should not ship: D1\nfix and go on, no harm named, so no later round: Attempts\n"
    );
    assert!(super::kinds(&of(&[block("D1", "")])).starts_with("should not ship: none\n"));
    assert_eq!(super::kinds(&of(&[])), "");
    assert!(names_alone(&of(&[block("Attempts", "")])));
    for d in [&[][..], &[block("Attempts", "x")], &[block("D1", "")]] {
        assert!(!names_alone(&of(d)));
    }
}
