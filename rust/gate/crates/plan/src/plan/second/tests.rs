// The second read of a section: which are drawn, how it is asked, and what its block holds.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{plan_files, task_files, whole_plan};
use karo_os::tempdir::TempDir;
use karo_records::features::review_record::{self, PLAN_SECONDS};
use serde_json::{json, Value};

use super::super::tests::{feature_at, repo, run, write_json};
use super::owed;

const PLAN: &str = "# plan\n\n### T10, T11 (bundle)\n\n- **Approach**: two small fixes, one pass.\n\n### T10, T11 Approach (checklist part A)\n\n1. **The goal.** T10: the bath; T11: the well.\n6. **The exits.** Green: landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.\n";
const BOXES: &str = "# Tasks\n\n- [ ] T10 the bath\n- [ ] T11 the well\n";

fn feature() -> (TempDir, PathBuf) {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "375-x");
    task_files(&dir, BOXES);
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    (root, dir)
}

fn decide(root: &Path) -> String {
    let said = run(root, &["decide", "375", "T10,T11"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    said.stdout
}

fn verdict(root: &Path, blocks: bool) -> Value {
    let sha = run(root, &["section-sha", "375", "T10"]).stdout;
    let ruling = if blocks {
        "NOT LEGITIMATE"
    } else {
        "LEGITIMATE"
    };
    json!({"section_sha256": sha.trim(), "decisions": [{"id": "D7", "summary": "the well is left dry", "class": "narrowing", "ruling": ruling, "harm": "a village with no water", "why": "w"}]})
}

// `v` recorded by `verb` as `who`: the exit code and what was said.
fn record(root: &Path, verb: &str, v: &Value, who: &str) -> (i32, String) {
    let file = write_json(root, "v.json", v);
    let said = run(root, &[verb, "375", "T10", &file, "--as", who]);
    (said.code, said.stdout + &said.stderr)
}

fn hold(dir: &Path) -> Option<String> {
    let text = whole_plan(&dir);
    let section = super::super::sections::task_sections(&text)["T11"].clone();
    owed(dir, "T11", Some(&section))
}

fn manifests(asked: &str) -> Vec<&str> {
    asked
        .split_whitespace()
        .filter(|w| w.ends_with("MANIFEST.md"))
        .collect()
}

// Would catch a drawn section let by with Sonnet's verdict alone, a second verdict that replaces the first or counts as a round, a block by
// Opus that the first read's CLEAR hides, one that a typo ends or that the next round is not told of, and a second read asked for twice.
// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_drawn_section_is_read_twice_and_either_block_holds_it() {
    let (root, dir) = feature();
    let asked = decide(&root);
    assert!(asked.contains("AGENT: plan-review\nMODE 4: PLAN REVIEW"));
    assert!(asked.contains("AGENT: plan-review MODEL: opus\nMODE 4: PLAN REVIEW"));
    assert_eq!(asked.matches("BUNDLE (451 T141)").count(), 2);
    let both = manifests(&asked);
    assert_eq!(both.len(), 2, "{asked}");
    assert_ne!(both[0], both[1]);
    let told = |m: &str| std::fs::read_to_string(m).unwrap();
    assert!(told(both[0]).contains("TASK=T10 FILE=<it> AS=plan-review"));
    assert!(told(both[1]).contains("TASK=T10 READ=2 FILE=<it> AS=plan-review"));
    assert_eq!(hold(&dir), None);

    let clear = record(&root, "record-task", &verdict(&root, false), "plan-review");
    assert_eq!(clear.0, 0, "{}", clear.1);
    assert!(hold(&dir).unwrap().contains("not read by Opus yet"));
    let left = decide(&root);
    assert_eq!(left.matches("AGENT: ").count(), 1, "{left}");
    assert!(left.contains("AGENT: plan-review MODEL: opus\n"));

    let block = record(
        &root,
        "record-task-second",
        &verdict(&root, true),
        "plan-review",
    );
    assert_eq!(block.0, 0, "{}", block.1);
    let now = review_record::value(&dir).unwrap();
    assert_eq!(now["tasks"]["T10"]["verdict"], "CLEAR");
    assert_eq!(now[PLAN_SECONDS]["T10"]["verdict"], "BLOCKED");
    let said = hold(&dir).unwrap();
    assert!(said.contains("BLOCKED by Opus") && said.contains("(D7)"));
    let stuck = decide(&root);
    assert!(stuck.starts_with("decide: T10's plan section was judged BLOCKED by Opus"));
    plan_files(&dir, &PLAN.replace("one pass.", "one  pass."));
    assert!(hold(&dir).is_some());

    plan_files(
        &dir,
        &PLAN.replace("one pass", "the well filled from the river"),
    );
    assert_eq!(hold(&dir), None);
    let next = decide(&root);
    assert!(!next.contains("MODEL: opus"), "{next}");
    let earlier = Path::new(manifests(&next)[0]).with_file_name("earlier.md");
    assert!(told(&earlier.to_string_lossy()).contains("the well is left dry"));
}

// Would catch a finding of Opus's that names no harm sent to another round, passed with no word of its mend, or lost from the second look's
// harms where it names one.
// Asserts PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round.
#[test]
fn what_opus_found_is_mended_or_looked_at_again_by_its_harm() {
    let (root, dir) = feature();
    let clear = record(&root, "record-task", &verdict(&root, false), "plan-review");
    assert_eq!(clear.0, 0, "{}", clear.1);
    let mut found = verdict(&root, true);
    let block = record(&root, "record-task-second", &found, "plan-review");
    assert!(block.1.contains("should not ship: D7"), "{}", block.1);
    let changed = PLAN.replace("one pass", "the well filled from the river");
    plan_files(&dir, &changed);
    let manifest = std::fs::read_to_string(manifests(&decide(&root))[0]).unwrap();
    assert!(
        manifest.contains("A SECOND LOOK") && manifest.contains("- D7: a village with no water")
    );

    plan_files(&dir, PLAN);
    found["decisions"][0]["harm"] = json!("");
    assert_eq!(
        record(&root, "record-task-second", &found, "plan-review").0,
        0
    );
    let asked = run(&root, &["decide", "375", "T10,T11"]);
    assert!(asked.stderr.contains("- D7: the well is left dry"));
    let mended = "**Mended.** D7: it is filled from the river";
    plan_files(&dir, &format!("{changed}\n{mended}\n"));
    assert!(decide(&root).contains("T10 is CLEAR"));
    assert_eq!(hold(&dir), None);
}

// Would catch a second read recorded by another agent, on a text changed meanwhile, or with no decisions, and one asked past the tenth or of
// a section that another reviewer cleared before the move.
// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_second_read_is_recorded_whole_and_ends_at_the_tenth() {
    let (root, dir) = feature();
    let second = |v: &Value, who: &str| record(&root, "record-task-second", v, who);
    let good = verdict(&root, false);
    assert_eq!(second(&good, "spec-fidelity").0, 2);
    assert_eq!(record(&root, "record-task", &good, "main").0, 2);
    let mut stale = good.clone();
    stale["section_sha256"] = json!("0");
    assert!(second(&stale, "plan-review").1.contains("does not match"));
    let mut none = good.clone();
    none["decisions"] = json!(null);
    assert!(second(&none, "plan-review").1.contains("must be a list"));

    assert_eq!(record(&root, "record-task", &good, "spec-fidelity").0, 0);
    assert_eq!(hold(&dir), None);
    assert_eq!(record(&root, "record-task", &good, "plan-review").0, 0);
    assert!(hold(&dir).is_some());
    let mut now = review_record::value(&dir).unwrap();
    for n in 1..=10 {
        now[PLAN_SECONDS][format!("T{n}00")] = json!({"verdict": "CLEAR"});
    }
    std::fs::write(review_record::path(&dir), now.to_string()).unwrap();
    assert_eq!(hold(&dir), None);
    assert_eq!(owed(&dir, "T10", None), None);
}
