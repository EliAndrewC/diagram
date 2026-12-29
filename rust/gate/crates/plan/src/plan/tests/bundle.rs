// A bundle's one plan section: `make decide T=a,b,c` reads it and prints one MODE 4 dispatch judging every task in it, its one verdict is
// recorded under each task, and the tick, `plan decided` and the builder-stop guard read it as each task's.

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use serde_json::{json, Value};

use super::super::tick_gate;
use super::{feature_at, repo, run, write_json};

const BUNDLE: &str = "# plan\n\n**D1 - a decision.** Each tub by a door.\n\n### T05, T06, T07 (bundle)\n\n- **Approach**: three small fixes, one pass.\n\n### T05, T06, T07 Approach (checklist part A)\n\n1. **The goal.** T05: the bath; T06: the well; T07: the gate.\n6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.\n\n### T08 the next\n\n- a lane\n";
const BOXES: &str =
    "# Tasks\n\n- [ ] T05 the bath\n- [ ] T06 the well\n- [ ] T07 the gate\n- [ ] T08 the lane\n";

fn bundle_feature(plan: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let root = repo();
    let dir = feature_at(&root, Some(plan), None, "375-x");
    task_files(&dir, BOXES);
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    (root, dir)
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn decide_on_a_bundle_prints_one_dispatch_judging_every_task() {
    let (root, _dir) = bundle_feature(BUNDLE);
    let decided = run(&root, &["decide", "375", "T05,T06,T07"]);
    assert_eq!(decided.code, 0, "{}", decided.stderr);
    let prompts = decided.stdout.matches("MODE 4: PLAN REVIEW").count();
    assert_eq!(prompts, 1, "{}", decided.stdout);
    assert!(
        decided
            .stdout
            .contains("BUNDLE (451 T141): this one section is the plan of T05, T06, T07"),
        "{}",
        decided.stdout
    );
    assert!(
        decided.stdout.contains("judge every task in it"),
        "{}",
        decided.stdout
    );
    let spaced = run(&root, &["decide", "375", "T05 T06 T07"]);
    assert_eq!(spaced.code, 0, "{}", spaced.stderr);
    let sha_lead = run(&root, &["section-sha", "375", "T05"]).stdout;
    let sha_bundle = run(&root, &["section-sha", "375", "T05,T06,T07"]).stdout;
    assert_eq!(sha_lead, sha_bundle);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn an_empty_task_word_names_itself_in_the_no_section_refusal() {
    // no member is missing, yet no section is the lead's: the refusal names the word as given
    let (root, _dir) = bundle_feature(BUNDLE);
    let refused = run(&root, &["section-sha", "375", ""]);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    let named = refused
        .stderr
        .contains("no plan section names  in feature 375");
    assert!(named, "{}", refused.stderr);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn decide_refuses_a_bundle_whose_members_do_not_share_its_section() {
    let apart = BUNDLE.replace(
        "### T08 the next",
        "### T06 (<why: the finding>)\n\n- the template\n\n### T08 the next",
    );
    let (root, _dir) = bundle_feature(&apart);
    let refused = run(&root, &["decide", "375", "T05,T06,T07"]);
    assert_eq!(refused.code, 2);
    assert!(
        refused.stderr.contains("T06's section is not the bundle's"),
        "{}",
        refused.stderr
    );
    assert!(
        refused.stderr.contains("delete T06's own headings"),
        "{}",
        refused.stderr
    );
    let (root, _dir) = bundle_feature(BUNDLE);
    let short = run(&root, &["decide", "375", "T05,T06"]);
    assert_eq!(short.code, 2);
    assert!(
        short
            .stderr
            .contains("the bundle's heading lists T05, T06, T07: make decide F=375 T=T05,T06,T07"),
        "{}",
        short.stderr
    );
    let none = run(&root, &["decide", "375", "T08,T09"]);
    assert_eq!(none.code, 2);
    assert!(
        none.stderr.contains("no plan section names T09"),
        "{}",
        none.stderr
    );
    // Catches a ticked task's repair told nothing of where its section goes, which no page tells its builder.
    let own =
        "writes a section of its own, `### T09 repair r<m> (<why>)`, never in the archived one";
    assert!(none.stderr.contains(own), "{}", none.stderr);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_bundle_s_one_verdict_is_each_task_s() {
    // the plan reviewed at its stage while each task held its own template; the builder then made them one bundle section
    let templates = "# plan\n\n**D1 - a decision.** Each tub by a door.\n\n### T05 (<why>)\n\n- a\n\n### T06 (<why>)\n\n- b\n\n### T07 (<why>)\n\n- c\n\n### T08 the next\n\n- a lane\n";
    let (root, dir) = bundle_feature(templates);
    let whole = json!({"plan_sha256": super::super::sections::digest(templates.as_bytes()), "decisions": [], "verdict": "CLEAR"});
    let staged = write_json(&root, "p.json", &whole);
    let at_stage = run(&root, &["record", "375", &staged, "--as", "spec-fidelity"]);
    assert_eq!(at_stage.code, 0, "{}", at_stage.stderr);
    plan_files(&dir, BUNDLE);
    let tree = root.display().to_string();
    let (open, _) = tick_gate(&dir, &root, None, "T07");
    assert!(!open, "the bundle's blocks are owed before its review");
    let before = run(&root, &["decided", &tree, "375-x", "T06"]);
    assert_eq!(before.code, 1, "{}", before.stdout);
    let sha = run(&root, &["section-sha", "375", "T05,T06,T07"])
        .stdout
        .trim()
        .to_owned();
    let src = write_json(
        &root,
        "v.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    let recorded = run(
        &root,
        &["record-task", "375", "T05", &src, "--as", "spec-fidelity"],
    );
    assert_eq!(recorded.code, 0, "{}", recorded.stderr);
    let review: Value = serde_json::from_str(
        &std::fs::read_to_string(karo_records::features::review_record::path(&dir)).unwrap(),
    )
    .unwrap();
    for t in ["T05", "T06", "T07"] {
        let verdict = review["tasks"][t]["verdict"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_eq!(verdict, "CLEAR", "{t}");
        let at = review["tasks"][t]["section_sha256"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_eq!(at, sha, "{t}");
        let stop = run(&root, &["decided", &tree, "375-x", t]);
        assert_eq!(stop.code, 0, "{t}: {}", stop.stdout);
        let (ticks, why) = tick_gate(&dir, &root, None, t);
        assert!(ticks, "{t}: {why}");
    }
    assert!(review["tasks"].get("T08").is_none());
    // the mark's task, the bundle's first: the checks' wait reads its verdict
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/375-x\"}",
    )
    .unwrap();
    std::fs::write(
        root.join(".git/active-task"),
        "{\"feature\": \"375-x\", \"task\": \"T05\", \"tasks\": [\"T05\", \"T06\", \"T07\"]}\n",
    )
    .unwrap();
    let waits = run(&root, &["decided", &tree]);
    assert_eq!(waits.code, 0, "{}", waits.stdout);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
#[test]
fn a_bundle_s_approach_block_answers_for_each_task() {
    let (root, dir) = bundle_feature(BUNDLE);
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "# Checklist\n\n## A. At task start\n\n1. **The goal.** x\n",
    )
    .unwrap();
    for t in ["T05", "T06", "T07"] {
        let why = super::super::approach::refusal(&dir, &root, t);
        assert_eq!(why, None, "{t}");
    }
    let missing = super::super::approach::refusal(&dir, &root, "T08").unwrap_or_default();
    assert!(missing.contains("no `### T08 Approach` block"), "{missing}");
}

// `make decide` asks a section's Approach of each task it says was built inside it, as the tick does, so the review reads it whole.
// Asserts TASK_APPROACH_ANSWERED.where_section_owed.
#[test]
fn decide_asks_the_approach_for_each_task_built_inside_the_section() {
    let line = "Built here: T08 - the lane\n\n### T05, T06, T07 Approach";
    let plan = BUNDLE
        .replace("### T05, T06, T07 Approach", line)
        .replace("\n### T08 the next\n\n- a lane\n", "");
    let (root, dir) = bundle_feature(&plan);
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    let list = "# Checklist\n\n## A. At task start\n\n1. **The goal.** x\n";
    std::fs::write(root.join("docs/process/approach-checklist.md"), list).unwrap();
    let refused = run(&root, &["decide", "375", "T05,T06,T07"]);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    let said = "T08 is built inside T05's section, whose Approach block does not name T08";
    assert!(refused.stderr.contains(said), "{}", refused.stderr);
    let named = plan.replace("T07: the gate.", "T07: the gate; T08: the lane.");
    plan_files(&dir, named);
    let decided = run(&root, &["decide", "375", "T05,T06,T07"]);
    assert_eq!(decided.code, 0, "{}", decided.stderr);
}
