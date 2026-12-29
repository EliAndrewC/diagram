// The process rule of work that no plan review reads: when it is owed, how it is asked, and what settles it.

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::record::Stop;
use super::super::super::tests::{repo_at, run};
use super::super::tests::{put, row, world, LINE};
use super::{later, mended, owed, prompt, shapes_process, standing, Read};
use karo_records::features::review_record::{self, RULE_CHECK, RULE_ROUNDS, SECONDS};

// The first read's verdict recorded.
fn record(dir: &Path, task: &str, v: &Value, who: &str) -> Result<Value, Stop> {
    super::record(dir, task, v, who, Read::First)
}

// A section of one form that no plan review reads and whose rule is judged before the work goes on.
const SMALL: &str = "### T01 Quieter\n\n#### T01 Decisions\n\n**Wording only.** the wake goes, since it asks nothing.\n";

// A filing checklist, answered.
const CHECKLIST: &str = "### T01 Quieter\n\n### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";

// The questions on a process change, answered.
fn answers() -> String {
    let one =
        |n: usize| format!("{n}. **q**\n   - **Answer**: `make rule-history` shows 400 T01\n");
    let six: String = (1..7).map(one).collect();
    let all = format!("{six}7. **q**\n   - **Answer**: none on record: `make rule-history`\n");
    format!(
        "\n### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n{all}\n**Changed what was done**: none\n"
    )
}

fn small() -> (TempDir, PathBuf) {
    let (root, dir) = world();
    plan_files(&dir, &format!("# Plan\n\n{SMALL}"));
    (root, dir)
}

fn is_owed(dir: &Path, section: &str, changed: &[&str]) -> Option<String> {
    let changed: Vec<String> = changed.iter().map(|p| (*p).to_owned()).collect();
    owed(dir, "T01", Some(section), &changed)
}

// Would catch a process change that skips the plan review landing unjudged, or a reviewed one; map work, or work that says it
// bears on no rule, asked though nothing it changed can bear on one; and that answer believed of work that lands code, or
// rewrites a card, a reviewer's criterion or a page somebody is told to follow.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn only_a_process_change_that_no_review_reads_owes_it() {
    karo_project::testkit::shop();
    let (_root, dir) = small();
    let said = is_owed(&dir, SMALL, &[]).unwrap();
    assert!(said.contains("is not judged yet") && said.contains("make decide F=999 T=T01"),);
    let reviewed = is_owed(&dir, "### T01 Quieter\n\n**D1 - x.** y\n", &[]);
    assert!(reviewed.unwrap().contains("apart from any plan review"));
    let lines = |line: &str| task_files(&dir, &format!("# Tasks\n\n{line}"));
    lines("- [ ] T01 [kind: local/map] a roof\n");
    assert_eq!(is_owed(&dir, SMALL, &["docs/process/A/CLAUDE.md"]), None);
    lines("- [ ] T01 [kind: local/tooling] [rule: none: a file split alone] x\n");
    assert_eq!(is_owed(&dir, SMALL, &["docs/process/A/history.md"]), None);
    assert!(is_owed(&dir, SMALL, &["docs/process/A/CLAUDE.md"]).is_some());
    assert!(is_owed(&dir, SMALL, &["scripts/x.mk"]).is_some());
    let answer = "### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n   - **Answer**: serves A.one\n";
    assert!(is_owed(&dir, &format!("{SMALL}{answer}"), &[]).is_some());
    for (path, shapes) in [
        (".claude/agents/builder.md", true),
        ("docs/process/tooling-checklist.md", true),
        ("docs/process/question-lists/aim.md", true),
        ("docs/process/procedures/conv.md", true),
        ("docs/instructions/builder/common.md", true),
        ("CLAUDE.md", true),
        ("rust/guard/a.rs", true),
        (".settings/knobs.json", true),
        ("docs/process/A_RULE/CLAUDE.md", true),
        ("docs/process/A_RULE/criteria.md", true),
        ("docs/process/A_RULE/ident.json", true),
        ("docs/process/reviews/spec-fidelity-mode-2.md", true),
        ("docs/process/when-a-fix-fails.md", true),
        ("docs/process/worktrees/part-1.md", true),
        ("research/STYLE.md", true),
        ("docs/process/A_RULE/self-assessment.md", true),
        ("docs/process/A_RULE/not-foreseen.md", true),
        ("tests/soak/CLAUDE.md", true),
        ("docs/process/A_RULE/why.md", false),
        ("docs/process/A_RULE/history.md", false),
        ("docs/process/A_RULE/history/02.md", false),
        ("docs/process/A_RULE/measurements.jsonl", false),
        ("docs/process/A_RULE/assessments/1.md", false),
        ("tests/fixtures/a/reply.md", false),
        ("docs/process/A_RULE/refs.json", false),
        ("docs/process/reviewer-notes/part-1.md", false),
        ("docs/process/coverage.jsonl", false),
        ("docs/records/perf-log.md", false),
        ("research/farms/a.md", false),
        (karo_project::here().file("attempts-log").unwrap(), false),
        ("research/STYLE.md", true),
        ("docs/process/audits/CLAUDE.md", false),
        ("docs/process/A/measurements/CLAUDE.md", false),
        ("docs/process/A/history.md", false),
        ("specs/open/features/999-x/plan.md", false),
    ] {
        assert_eq!(shapes_process(path), shapes, "{path}");
    }
}

// Would catch the rule asked of a builder at a tier where no builder asks for a review.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn past_the_builder_s_tier_nothing_is_asked() {
    let root = repo_at("develop-to-main");
    let dir = root.join("specs/open/features/999-x");
    task_files(&dir, &format!("# Tasks\n\n{LINE}"));
    plan_files(&dir, SMALL);
    assert_eq!(is_owed(&dir, SMALL, &[]), None);
}

fn verdict(dir: &Path, ruling: &str) -> Value {
    let section = super::super::super::sections::task_sections(&whole_plan(&dir));
    let sha = super::answers_sha(
        LINE.trim_end(),
        section.get("T01").map_or("", String::as_str),
    );
    json!({"answers_sha256": sha, "process_rule": row(), "decisions": [{"id": "Process rule", "summary": "s", "class": "narrowing", "ruling": ruling, "why": "w"}]})
}

// Would catch a verdict that settles nothing, a BLOCKED one that lets the work by, one that stands for answers changed since, one with no
// ruling, one by another agent, and one with no search of its own.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_clear_verdict_on_these_answers_settles_it() {
    let (_root, dir) = small();
    let who = "spec-fidelity";
    let clear = verdict(&dir, "LEGITIMATE");
    let of = |v: &Value, who: &str| record(&dir, "T01", v, who);
    assert!(matches!(of(&clear, "main"), Err(Stop::Declined(_))));
    for (key, value, why) in [
        ("decisions", json!([]), "must hold the ruling"),
        ("answers_sha256", json!("x"), "does not match"),
        ("process_rule", json!([]), "no row of it"),
    ] {
        let mut bad = clear.clone();
        bad[key] = value;
        assert!(matches!(of(&bad, who), Err(Stop::Refused(w)) if w.contains(why)),);
    }
    of(&verdict(&dir, "NOT LEGITIMATE"), who).unwrap();
    assert!(is_owed(&dir, SMALL, &[])
        .unwrap()
        .contains("was judged BLOCKED"));
    of(&clear, who).unwrap();
    assert_eq!(is_owed(&dir, SMALL, &[]), None);
    let changed = LINE.replace("changes A.one", "serves A.two");
    task_files(&dir, &format!("# Tasks\n\n{changed}"));
    assert!(is_owed(&dir, SMALL, &[])
        .unwrap()
        .contains("is not judged yet"));
}

// Would catch a CLEAR verdict lost, and a third review asked, because a newer task's section came to stand behind the one judged or left it:
// the blank line between them is no answer, nor the line an archived section leaves. Would catch too a changed answer let by, and the verdicts given before this was so lost.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_section_that_comes_to_stand_behind_the_answers_voids_no_verdict() {
    let (_root, dir) = small();
    let last = format!("# Plan\n\n{SMALL}{}", answers());
    let followed = format!("{last}\n### T02 Newer\n\ntext\n");
    let archived = format!("{last}\n<!-- plan-archive: T02 is in plan-done.md -->\n");
    let section = |plan: &str| super::super::super::sections::task_sections(plan)["T01"].clone();
    assert_eq!(section(&followed), format!("{}\n", section(&last)));
    for (judged, asked) in [
        (&last, &followed),
        (&followed, &last),
        (&followed, &archived),
    ] {
        plan_files(&dir, judged);
        record(&dir, "T01", &verdict(&dir, "LEGITIMATE"), "spec-fidelity").unwrap();
        assert_eq!(is_owed(&dir, &section(asked), &[]), None);
        let changed = section(asked).replace("shows 400", "shows none, 400");
        assert!(is_owed(&dir, &changed, &[]).is_some());
    }
    let sha = |text: &str| super::digest(format!("changes A.one\n{text}").as_bytes());
    let line = LINE.trim_end();
    let before = super::split(&section(&followed)).1;
    assert_eq!(super::answers_sha(line, &section(&followed)), sha(&before));
    assert_eq!(super::answers_sha(line, SMALL), sha(""));
}

// Would catch `make decide` telling a builder that nothing is owed, for a small change and for a task whose procedure replaces the review;
// the dispatch asking for a whole review; and its verdict refused by the command it names.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn decide_asks_for_the_rule_alone_and_its_command_records_it() {
    let (root, dir) = small();
    let open = run(&root, &["decide", "999", "T01"]);
    assert!(
        open.code == 2
            && open
                .stderr
                .contains("holds none of the questions on a process change")
    );
    plan_files(&dir, &format!("# Plan\n\n{SMALL}{}", answers()));
    let said = run(&root, &["decide", "999", "T01"]);
    assert!(said.stdout.contains("(its process rule alone, 529 FR-010)"),);
    let file = root.join("v.json");
    std::fs::write(&file, verdict(&dir, "LEGITIMATE").to_string()).unwrap();
    let words = [
        "record-rule",
        "999",
        "T01",
        &file.to_string_lossy(),
        "--as",
        "spec-fidelity",
    ];
    let done = run(&root, &words);
    assert!(
        done.stdout
            .contains("CLEAR recorded for the process rule of 999-x T01"),
        "{}",
        done.stderr
    );
    let again = run(&root, &["decide", "999", "T01"]);
    assert!(again.stdout.contains("no plan review is owed"),);
    // a task whose procedure replaces the review: its verdict stands for the same answers, and is asked for on others
    put(&root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One.\n\n## Working checklist\n\n- Read.\n\n## Close-out\n\n- The record: `make procedure-close F=<feature> T=<task>`.\n");
    let line = LINE.replace("[touches", "[procedure: conv] [touches");
    task_files(&dir, &format!("# Tasks\n\n{line}"));
    let plan = format!("# Plan\n\n### T01 Quieter\n\nx\n{}", answers());
    plan_files(&dir, &plan);
    let stands = run(&root, &["decide", "999", "T01"]);
    assert!(stands.stdout.contains("replaces the plan review"),);
    task_files(
        &dir,
        &format!(
            "# Tasks\n\n{}",
            line.replace("changes A.one", "serves A.two")
        ),
    );
    let asked = run(&root, &["decide", "999", "T01"]);
    assert!(asked.stdout.contains("(its process rule alone"),);
    plan_files(&dir, &plan.replace("6. **q**", "6. q"));
    let open = run(&root, &["decide", "999", "T01"]);
    assert!(open.code == 2 && open.stderr.contains("6 taken out of the list"));
    plan_files(&dir, &plan);
    std::fs::remove_file(dir.join("request.md")).unwrap();
    let none = run(&root, &["decide", "999", "T01"]);
    assert!(
        none.code == 1 && none.stderr.contains("request.md is missing"),
        "{}",
        none.stderr
    );
}

// Would catch a second round given to a reviewer who is not told of the first, or who is sent to search again; a verdict of such a round
// refused for its want of a search; the search passed over where a rule is named that the verdict before never met, or where that verdict
// kept none; a first round told of a verdict; and a rule refused that was written with its way.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review, PROCESS_CHANGE_NAMES_ITS_RULE.verdict_shows_the_search.
#[test]
fn a_later_round_judges_the_answers_to_the_verdict_before() {
    let (root, dir) = small();
    let asked = || {
        let section = whole_plan(&dir);
        let said = prompt(&dir, &root.join("out"), "T01", &section).unwrap();
        let at = said.split("read ").nth(1).unwrap();
        let manifest = PathBuf::from(at.split(" and the files").next().unwrap());
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        (
            read(&manifest),
            read(&manifest.with_file_name("open-last.md")),
        )
    };
    let (first, last) = asked();
    assert!(first.contains("THE PROCESS RULE COMES FIRST") && !last.contains("when last judged"));
    assert!(first.contains("\"process_rule\": [...]"));
    let blocked = verdict(&dir, "NOT LEGITIMATE");
    record(&dir, "T01", &blocked, "spec-fidelity").unwrap();
    plan_files(&dir, &format!("# Plan\n\n{SMALL}{}", answers()));
    let (again, last) = asked();
    assert!(again.contains("OF T01 WAS JUDGED BEFORE") && !again.contains("COMES FIRST"));
    assert!(!again.contains("\"process_rule\": [...]"));
    assert!(
        last.contains("The verdict: BLOCKED.\n\n- Process rule (narrowing, NOT LEGITIMATE): s w\n")
    );
    assert!(last.contains("it judged: changes A.one") && last.contains("the wake goes, since"));
    // the second verdict needs no search of its own
    let mut clear = verdict(&dir, "LEGITIMATE");
    clear.as_object_mut().unwrap().remove("process_rule");
    let kept = record(&dir, "T01", &clear, "spec-fidelity").unwrap();
    assert_eq!(kept["process_rule"], row());
    // the reviewer may write the rule it found as a task does
    let mut said = verdict(&dir, "LEGITIMATE");
    said["process_rule"][0]["rule"] = json!("changes A.one");
    record(&dir, "T01", &said, "spec-fidelity").unwrap();
    // a rule the verdict before never met is searched for
    let changed = LINE.replace("changes A.one", "serves A.two");
    task_files(&dir, &format!("# Tasks\n\n{changed}"));
    let (new, last) = asked();
    assert!(new.contains("COMES FIRST") && last.contains("The verdict: CLEAR."));
    // and so is any where the verdict before kept no search
    assert!(!later(&json!({"rule": "changes A.one"}), LINE));
    assert!(later(
        &json!({"process_rule": []}),
        "- [ ] T01 [rule: none: a split] x"
    ));
}

// Would catch a small change, or one of documents alone with its filing checklist, held for a reviewer again, and one let through with its rule unnamed or its six questions unanswered, which its
// later judge would then have nothing to read of.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look.
#[test]
fn a_small_change_or_a_checklist_waits_for_its_answers_and_for_no_reviewer() {
    waits_for_answers_alone(&SMALL.replace("Wording only", "Small change"));
    waits_for_answers_alone(CHECKLIST);
}

fn waits_for_answers_alone(quick: &str) {
    let (_root, dir) = small();
    let said = is_owed(&dir, quick, &["scripts/x.mk"]).unwrap();
    assert!(said.contains("are not answered: make decide"), "{said}");
    let whole = format!("{quick}{}", answers());
    assert_eq!(is_owed(&dir, &whole, &["scripts/x.mk"]), None);
    let lines = |line: &str| task_files(&dir, &format!("# Tasks\n\n{line}"));
    lines("- [ ] T01 [kind: local/tooling] [rule: none: a file split alone] x\n");
    assert_eq!(is_owed(&dir, quick, &["scripts/x.mk"]), None);
    lines("- [ ] T01 [kind: local/tooling] x\n");
    assert!(is_owed(&dir, &whole, &["scripts/x.mk"]).is_some());
}

// Would catch an arbiter's accept that the hand-in never reads, as on S1154 (2026-12-26), whichever way its trigger names the task; one that
// clears the plan's blocks with it where the question was the rule's; one that stands for answers changed since; the reviewer's verdict or
// its search lost under it; and one written for a task whose rule was never judged alone.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn the_arbiter_s_accept_is_the_verdict_the_hand_in_reads() {
    for (trigger, plan_too) in [
        ("round:spec-fidelity|plan:999-x#T01-rule@3", false),
        ("ask:999-T01-attempts", true),
    ] {
        let (_root, dir) = small();
        let rule = |ruling: &str| json!({"trigger": trigger, "ruling": ruling, "review": "plan"});
        let accept = || super::super::super::record::arbiter_accept(&dir, trigger, None).unwrap();
        std::fs::write(dir.join("arbiter.jsonl"), rule("accept").to_string()).unwrap();
        assert!(accept().rules.is_empty() && accept().rules_said().is_empty());
        let blocked = verdict(&dir, "NOT LEGITIMATE");
        record(&dir, "T01", &blocked, "spec-fidelity").unwrap();
        assert!(is_owed(&dir, SMALL, &[]).is_some());
        let got = accept();
        assert_eq!(got.rules, ["T01"]);
        assert!(got
            .rules_said()
            .contains("the process rule of T01 recorded CLEAR"));
        assert_eq!(!got.tasks.is_empty(), plan_too);
        assert_eq!(is_owed(&dir, SMALL, &[]), None);
        let kept = karo_records::features::review_record::value(&dir).unwrap();
        let now = &kept["process_rules"]["T01"];
        assert_eq!(now["declared"], "round-arbiter");
        assert_eq!(now["accepted_over"]["verdict"], "BLOCKED");
        assert_eq!(now["process_rule"], row());
        let rows = kept["rule_rounds"].as_array().unwrap();
        let last = rows.last().unwrap();
        assert_eq!(
            (&last["by"], &last["task"]),
            (&json!("round-arbiter"), &json!("T01"))
        );
        assert_eq!(
            (
                &rows[rows.len() - 2]["alone"],
                &rows[rows.len() - 2]["verdict"]
            ),
            (&json!(true), &json!("BLOCKED"))
        );
        // CLEAR already on these answers: nothing to write
        assert!(accept().rules.is_empty());
        let changed = LINE.replace("changes A.one", "serves A.two");
        task_files(&dir, &format!("# Tasks\n\n{changed}"));
        assert!(is_owed(&dir, SMALL, &[]).is_some());
    }
}

// Would catch the accept on the rule of a task with no section, whose procedure stands in its place, read as the whole plan's.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
#[test]
fn an_accept_on_the_rule_of_a_task_with_no_section_clears_no_other_block() {
    let (_root, dir) = small();
    plan_files(&dir, "# Plan\n\n## Shared\n\nx\n");
    record(
        &dir,
        "T01",
        &verdict(&dir, "NOT LEGITIMATE"),
        "spec-fidelity",
    )
    .unwrap();
    let trigger = "ask:999-T01-attempts";
    let row = json!({"trigger": trigger, "ruling": "accept", "review": "plan"});
    std::fs::write(dir.join("arbiter.jsonl"), row.to_string()).unwrap();
    let got = super::super::super::record::arbiter_accept(&dir, trigger, None).unwrap();
    assert!(got.rules == ["T01"] && got.blocks.is_empty() && !got.whole);
}

// A tooling task under `task`, its answers whole and its plan reviewed: no line lets it skip the review.
fn reviewed(task: &str) -> (TempDir, PathBuf, String) {
    let plan = format!(
        "# Plan\n\n### T01 Quieter\n\n#### T01 Decisions\n\nThe wake goes.\n{}",
        answers()
    );
    let (tmp, dir) = world();
    plan_files(&dir, &plan.replace("T01", task));
    task_files(&dir, &format!("# Tasks\n\n{}", LINE.replace("T01", task)));
    let section = super::super::super::sections::task_sections(&whole_plan(&dir))[task].clone();
    (tmp, dir, section)
}

// A verdict on `task`'s rule on its answers as they stand, blocking or not.
fn on(task: &str, section: &str, blocks: bool) -> Value {
    let line = LINE.replace("T01", task);
    let mut found = row();
    found[0]["task"] = json!(task);
    let ruling = if blocks {
        "NOT LEGITIMATE"
    } else {
        "LEGITIMATE"
    };
    json!({"answers_sha256": super::answers_sha(line.trim_end(), section), "process_rule": found, "decisions": [{"id": "Reasons", "summary": "s", "class": "narrowing", "ruling": ruling, "why": format!("{ruling} here")}]})
}

// Would catch a rule left unjudged because the task has a plan review, one asked for again though an older plan review cleared it on these very
// answers, and a second read asked of a task whose number was not drawn.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn a_task_with_a_plan_review_owes_its_rule_a_verdict_of_its_own() {
    let (_tmp, dir, section) = reviewed("T01");
    let owes = || owed(&dir, "T01", Some(&section), &[]);
    assert!(owes().unwrap().contains("is not judged yet"));
    let asked = prompt(&dir, &dir, "T01", &section).unwrap();
    assert!(asked.starts_with("AGENT: rule-check\n") && !asked.contains("MODEL"));
    record(&dir, "T01", &on("T01", &section, false), RULE_CHECK).unwrap();
    assert_eq!(owes(), None);

    let (_tmp, dir, section) = reviewed("T01");
    let sha = on("T01", &section, false)["answers_sha256"].clone();
    let kept = |blocked: &Value| {
        let rows = json!([{"task": "T01", "by": "spec-fidelity", "answers_sha256": sha, "blocked": blocked}]);
        let now = json!({RULE_ROUNDS: rows});
        let to = review_record::path(&dir);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, now.to_string()).unwrap();
        owed(&dir, "T01", Some(&section), &[])
    };
    assert_eq!(kept(&json!([])), None);
    assert!(kept(&json!(["Reasons"])).is_some());
}

// Would catch every change held for a verdict again, one of the five let by with none, a change let by with its answers unwritten, and a block
// got before the lot, or under a drawn number, escaped by it; and the setting read by nobody.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged.
#[test]
fn one_change_in_five_is_judged_and_the_others_owe_their_answers() {
    let lot = |dir: &Path, n: &str| {
        let set = json!({"review-tier": {"state": "builder"}, "rule-judged-one-in": {"state": n}});
        karo_os::testkit::knobs::write(&dir.join("../../../.."), &set.to_string());
    };
    let owes = |task: &str, n: &str| {
        let (_tmp, dir, section) = reviewed(task);
        lot(&dir, n);
        let bare = section.split("#### ").next().unwrap_or_default();
        let whole = owed(&dir, task, Some(&section), &[]);
        (whole.is_some(), owed(&dir, task, Some(bare), &[]).is_some())
    };
    assert_eq!(owes("T03", "5"), (false, true));
    assert_eq!(owes("T10", "5"), (true, true));
    assert_eq!(owes("T03", "1"), (true, true));
    let (_tmp, dir, section) = reviewed("T03");
    record(&dir, "T03", &on("T03", &section, true), RULE_CHECK).unwrap();
    lot(&dir, "5");
    assert!(owed(&dir, "T03", Some(&section), &[]).is_some());
}

// Would catch a drawn task let by with one verdict, a second verdict that replaces the first or counts as a round of it, a block by Opus that
// Sonnet's clear verdict hides, one not told to the next round, a second read asked for twice, and one still asked for past the hundredth.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn one_change_in_five_is_read_twice_and_either_block_holds_it() {
    let (_tmp, dir, section) = reviewed("T10");
    let owes = |s: &str| owed(&dir, "T10", Some(s), &[]);
    let asked = prompt(&dir, &dir, "T10", &section).unwrap();
    let both =
        asked.contains("AGENT: rule-check\n") && asked.contains("AGENT: rule-check MODEL: opus\n");
    assert!(both, "{asked}");
    let manifests: std::collections::BTreeSet<&str> = asked
        .split_whitespace()
        .filter(|w| w.ends_with("MANIFEST.md"))
        .collect();
    assert_eq!(manifests.len(), 2, "each read has its own bundle");
    let told: String = manifests
        .iter()
        .map(|m| std::fs::read_to_string(m).unwrap())
        .collect();
    assert!(told.contains("RULE=1") && told.contains("RULE=2"));

    record(&dir, "T10", &on("T10", &section, false), RULE_CHECK).unwrap();
    assert!(owes(&section).unwrap().contains("not read by Opus yet"));
    let left = prompt(&dir, &dir, "T10", &section).unwrap();
    assert!(left.starts_with("AGENT: rule-check MODEL: opus\n"));
    super::record(
        &dir,
        "T10",
        &on("T10", &section, true),
        RULE_CHECK,
        Read::Second,
    )
    .unwrap();
    let now = review_record::value(&dir).unwrap();
    assert_eq!(now["process_rules"]["T10"]["verdict"], "CLEAR");
    assert_eq!(now[SECONDS]["T10"]["verdict"], "BLOCKED");
    assert_eq!(now[RULE_ROUNDS].as_array().map(Vec::len), Some(1));
    assert!(owes(&section).unwrap().contains("was judged BLOCKED"));

    // the next round is the first agent's alone, told of what Opus blocked on
    let mended = section.replace("400 T10", "400 T20");
    assert_ne!(mended, section);
    plan_files(&dir, &format!("# Plan\n\n{mended}"));
    let next = prompt(&dir, &dir, "T10", &mended).unwrap();
    assert!(!next.contains("MODEL"), "{next}");
    let at = next.split_whitespace().find(|w| w.ends_with("MANIFEST.md"));
    let last = std::fs::read_to_string(Path::new(at.unwrap()).with_file_name("open-last.md"));
    assert!(last.unwrap().contains("NOT LEGITIMATE here"));

    let hundred: serde_json::Map<String, Value> =
        (0..100).map(|n| (format!("S{n}"), json!({}))).collect();
    let past = review_record::path(&dir);
    std::fs::write(past, json!({SECONDS: hundred}).to_string()).unwrap();
    assert!(!prompt(&dir, &dir, "T10", &section)
        .unwrap()
        .contains("MODEL"));
}

// Would catch Opus's block of answers that `make decide` cleared passed over, what that clearing mended asked for with it, and a second read's
// verdict recorded as the first's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart, PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review.
#[test]
fn a_second_read_holds_answers_that_make_decide_cleared() {
    let (_tmp, dir, section) = reviewed("T10");
    let mut worded = on("T10", &section, true);
    worded["decisions"][0]["harm"] = json!("");
    record(&dir, "T10", &worded, RULE_CHECK).unwrap();
    let mended = format!(
        "{}\n\n**Mended.** Reasons: it is right now\n",
        section.trim_end()
    );
    plan_files(&dir, &format!("# Plan\n\n{mended}"));
    let mended = super::super::super::sections::task_sections(&whole_plan(&dir))["T10"].clone();
    assert!(mended::settle(&dir, "T10", &mended).unwrap().is_some());
    let asked = prompt(&dir, &dir, "T10", &mended).unwrap();
    let only = asked.starts_with("AGENT: rule-check MODEL: opus\n");
    assert!(only, "{asked}");
    let at = asked
        .split_whitespace()
        .find(|w| w.ends_with("MANIFEST.md"));
    let told = std::fs::read_to_string(at.unwrap()).unwrap();
    assert!(told.contains("\"read\": 2, \"decisions\""), "{told}");

    let mut second = on("T10", &mended, true);
    second["read"] = json!(2);
    second["decisions"][0]["harm"] = json!("the gate lets it by");
    let dropped = record(&dir, "T10", &second, RULE_CHECK);
    assert!(matches!(dropped, Err(Stop::Refused(w)) if w.contains("RULE=2")));
    super::record(&dir, "T10", &second, RULE_CHECK, Read::Second).unwrap();
    let owes = owed(&dir, "T10", Some(&mended), &[]).unwrap();
    assert!(owes.contains("was judged BLOCKED"), "{owes}");
    // what the second names is a harm, and nothing of the mended block is asked beside it
    assert_eq!(mended::settle(&dir, "T10", &mended), Ok(None));
    let row = standing(&review_record::value(&dir).unwrap(), "T10").unwrap();
    assert_eq!(row["decisions"].as_array().map(Vec::len), Some(1));
}

// Would catch a moved task drawn for a second read by its new number, though its rule was judged under one that was not, or let off by it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn a_moved_task_is_drawn_by_the_number_it_was_judged_under() {
    let drawn = |task: &str, first: &str| {
        let (_tmp, dir, section) = reviewed(task);
        record(&dir, task, &on(task, &section, false), RULE_CHECK).unwrap();
        let mut now = review_record::value(&dir).unwrap();
        now[RULE_ROUNDS][0]["moved_from"] = json!([first, "S7"]);
        std::fs::write(review_record::path(&dir), now.to_string()).unwrap();
        owed(&dir, task, Some(&section), &[]).is_some()
    };
    assert!(!drawn("T10", "905 T03"));
    assert!(drawn("T03", "901 T10"));
    // its plan alone reviewed, the name stands there
    let record = json!({"tasks": {"T03": {"moved_from": {"task": "901 T10"}}}});
    assert_eq!(super::drawn_by(&record, "T03"), "T10");
}

// Would catch the rule of a task built inside another asked for by its tick and printed by no `make decide`, its verdict looked for in its own
// stub, and one asked for where its host waits for no verdict, or once it is closed.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn a_task_built_inside_another_is_judged_by_its_host_s_section() {
    let (_tmp, dir, _) = reviewed("T01");
    let inner = LINE.replace("T01", "T02");
    task_files(&dir, &format!("# Tasks\n\n{LINE}{inner}"));
    let built = "Built here: T02 - the same wake";
    let plan =
        whole_plan(&dir).replace("The wake goes.\n", &format!("The wake goes.\n\n{built}\n"));
    plan_files(&dir, &plan);
    let owes = || owed(&dir, "T02", None, &[]);
    let why = owes().unwrap();
    let named = why.starts_with("T02 ") && why.contains("make decide F=999 T=T01");
    assert!(named, "{why}");
    let host = super::answered_in(&dir, "T02");
    assert!(host.contains(built), "{host}");
    let asked = prompt(&dir, &dir, "T02", &host).unwrap();
    let at = asked
        .split_whitespace()
        .find(|w| w.ends_with("MANIFEST.md"));
    let at = Path::new(at.unwrap());
    let told = std::fs::read_to_string(at).unwrap();
    let own = told.contains("TASK=T02 RULE=1") && told.contains("\"task\": \"T02\"");
    assert!(own, "{told}");
    let last = std::fs::read_to_string(at.with_file_name("open-last.md")).unwrap();
    assert!(last.contains("400 T01"), "{last}");
    record(&dir, "T02", &on("T02", &host, false), RULE_CHECK).unwrap();
    assert_eq!(owes(), None);

    let small = plan.replace("The wake goes.\n", "**Small change.** the wake goes.\n\n");
    plan_files(&dir, &small.replace("400 T01", "400 T07"));
    assert_eq!(owes(), None);
}

// Would catch `make decide` silent on the rule of a task built inside the section it reads, or asking it of one closed there already.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart.
#[test]
fn decide_dispatches_the_rule_of_each_task_built_inside_the_section() {
    let (root, dir) = small();
    let page = "(docs/process/tooling-checklist.md)";
    let inner = answers()
        .replace(page, &format!("{page}, for T02"))
        .replace("400 T01", "400 T01 and 999 T01");
    let built = "Built here: T02 - the same wake";
    plan_files(
        &dir,
        &format!("# Plan\n\n{SMALL}\n{built}\n{}{inner}", answers()),
    );
    let asks = |second: &str| {
        task_files(&dir, &format!("# Tasks\n\n{LINE}{second}"));
        let said = run(&root, &["decide", "999", "T01"]);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let of = |t: &str| {
            said.stdout
                .contains(&format!("task {t} (its process rule alone"))
        };
        (of("T01"), of("T02"))
    };
    let open = LINE.replace("T01", "T02");
    assert_eq!(asks(&open), (true, true));
    let closed = format!(
        "{} built inside T01\n",
        open.trim_end().replace("[ ]", "[x]")
    );
    assert_eq!(asks(&closed), (true, false));
}
