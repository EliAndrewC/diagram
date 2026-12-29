use karo_gate_core::ci::fixtures::plan_files;

use super::finished::{world, CODE, HOME};
use crate::checks::tests::{based, commit, put};

// Would catch a builder's checks passing with nothing said of what its hand-in then refuses - an answer that names nothing to look up, an
// item of the approach checklist, a process change's record - or a red made of it, or a section nobody has begun, or a tree that holds no
// task, told of it.
// Also a change past the bound whose section says small change, told what it owes and not that its size is why.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn the_checks_tell_what_the_hand_in_would_refuse_of_the_held_task() {
    let root = world("foretold", "serves NEW_RULE.bites");
    let list = "docs/process/question-lists/aim.md";
    put(
        &root,
        list,
        include_str!("../../../../../../../../docs/process/question-lists/aim.md"),
    );
    put(
        &root,
        "docs/process/approach-checklist.md",
        "## A. The approach\n\n1. **The goal.** x\n",
    );
    let tier = "{\"review-tier\": {\"state\": \"builder\"}}";
    karo_os::testkit::knobs::write(&root, tier);
    commit(&root);
    based(&root);
    // ten code lines or more: a smaller change owes no answer
    put(&root, CODE, &"fn f() {}\n".repeat(12));
    let told = |answer: &str| {
        let section = format!("### T01 (a slow check)\n\n- **Approach**: it asks once.\n\n### T01 Questions: Aim, any work ({list})\n\n1. **If this began with a complaint of too much or too little, is the complaint right?**\n   - **Answer**: {answer}\n");
        plan_files(&root.join(HOME), format!("# Plan\n\n{section}"));
        super::run(&root, &["--delta"])
    };
    let none = told("yes");
    assert!(!none.stdout.contains("will refuse"), "{}", none.stdout);
    let tree = karo_text::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: "901".to_owned(),
        tasks: vec!["T01".to_owned(), "9:T01".to_owned()],
        since: String::new(),
    };
    let common = karo_text::layout::common_dir(&root).unwrap();
    karo_text::builder_pool::write(&common, &[tree]).unwrap();
    let out = told("yes");
    assert_eq!(out.code, 0, "{}", out.stderr);
    for wants in [
        "the hand-in will refuse it unless this is a build half: T01 is a change to our process by its field `rule`, and its work lacks: ",
        "T01's questions are not all answered - Aim: 1 names nothing that can be looked up",
        "T01 has no `### T01 Approach` block",
    ] {
        assert!(out.stdout.contains(wants), "{wants}: {}", out.stdout);
    }
    // the form of a small change's section, until a section says it is one
    let form = "`**Small change.** <what changed and why>`";
    assert!(out.stdout.contains(form));
    assert!(!told("it is: `x.log`").stdout.contains("questions are not"));
    // a task built inside a small change is asked its aims there
    let small =
        "### T01 (a slow check)\n\n**Small change.** it asks once\n\nBuilt here: T02 - its list\n";
    plan_files(&root.join(HOME), format!("# Plan\n\n{small}"));
    let out = super::run(&root, &["--delta"]).stdout;
    assert!(
        out.contains("T02 is built in T01's section, which says small change, so no plan review"),
        "{out}"
    );
    assert!(out.contains("this tree changes 12 code lines (") && !out.contains("only one under"));
    assert!(!out.contains(form));
    // the same section over a change past the bound
    put(&root, CODE, &"fn f() {}\n".repeat(400));
    let out = super::run(&root, &["--delta"]).stdout;
    let size = "T01: its section says small change, but the tree changes 400 code lines (";
    let at = |words: &str| out.find(words).unwrap_or(usize::MAX);
    assert!(
        at(size) < at("T01 has no `### T01 Approach` block"),
        "{out}"
    );
    assert!(at("block") < usize::MAX, "{out}");
    // a section nobody has begun
    let stub = karo_gate_plan::plan::template::section_for("- [ ] T01 a slow check");
    plan_files(&root.join(HOME), format!("# Plan\n\n{stub}"));
    let out = super::run(&root, &["--delta"]).stdout;
    assert!(
        !out.contains("answered") && !out.contains("Approach"),
        "{out}"
    );
}

// Catches every standalone task read to tell one of them what its hand-in would refuse, or that task told nothing.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked.
#[test]
fn a_standalone_task_is_told_from_its_own_file_and_those_it_names() {
    let root = world("foretold-alone", "serves NEW_RULE.bites");
    let tier = "{\"review-tier\": {\"state\": \"builder\"}}";
    karo_os::testkit::knobs::write(&root, tier);
    put(
        &root,
        "docs/process/approach-checklist.md",
        "## A. The approach\n\n1. **The goal.** x\n",
    );
    let home = "specs/open/standalone-tasks";
    let task = |id: &str, more: &str| {
        let text = format!("---\nid: {id}\ntitle: a slow check\ntype: Tool\nrule: serves NEW_RULE.bites\n---\n{more}");
        put(&root, &format!("{home}/{id}.md"), &text);
    };
    task(
        "S7",
        "\n### S7 (a slow check)\n\n- **Approach**: it asks once.\n",
    );
    task("S8", "");
    commit(&root);
    based(&root);
    put(&root, CODE, &"fn f() {}\n".repeat(12));
    let tree = karo_text::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: "standalone".to_owned(),
        tasks: vec!["S7".to_owned()],
        since: String::new(),
    };
    let common = karo_text::layout::common_dir(&root).unwrap();
    karo_text::builder_pool::write(&common, &[tree]).unwrap();
    let out = super::run(&root, &["--delta"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    for wants in [
        "S7 is a change to our process by its field `rule`",
        "S7 has no `### S7 Approach` block",
    ] {
        assert!(out.stdout.contains(wants), "{wants}: {}", out.stdout);
    }
}

// Would catch a builder whose hand-in is refused for a guard file with no `GUARD=` that the checks had not named, or one told of it whose
// change holds none: a guard's tests are free.
// Asserts GUARD_EDIT_STATES_REASON.builders_source_at_hand_in.
#[test]
fn a_guard_file_is_named_before_the_hand_in_asks_its_reason() {
    let root = world("foretold-guard", "none: a plain fault");
    based(&root);
    let tree = karo_text::builder_pool::Tree {
        tree: root.to_path_buf(),
        feature: "901".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    let common = karo_text::layout::common_dir(&root).unwrap();
    karo_text::builder_pool::write(&common, &[tree]).unwrap();
    put(&root, "rust/guard/shared/os/src/tests.rs", "fn t() {}\n");
    let told = || super::run(&root, &["--delta"]).stdout;
    assert!(!told().contains("GUARD="));
    let guard = "rust/guard/shared/os/src/signal.rs";
    put(&root, guard, "fn f() {}\n");
    let line = format!("beside `MSG=`, for {guard}\n");
    assert!(told().contains(&line), "{}", told());
}

// Would catch a builder who changed a step of the lane told nothing of the flow test, or one told of it whose change has its case, touches
// tests or documents alone, or is of no step.
// Asserts FLOW_TEST_EXTENDED_WITH_LANE.lane_change_extends_flow.
#[test]
fn a_changed_step_of_the_lane_with_no_flow_case_is_told_of_it() {
    let step = "rust/gate/crates/land_carry/src/carry.rs";
    let told = |changed: &[&str]| {
        let changed: Vec<String> = changed.iter().map(|f| (*f).to_owned()).collect();
        super::super::foretold::flow_note(&changed)
    };
    for one in [
        step,
        "rust/gate/crates/lane_tier/src/snapshot.rs",
        "rust/gate/crates/task_tick/src/tick.rs",
    ] {
        assert!(told(&[one]).contains("no case of the flow test"), "{one}");
    }
    let case = "rust/gate/crates/lane_flow/src/flow/tests/eject.rs";
    for none in [
        vec![step, case],
        vec!["rust/gate/crates/land_carry/src/carry/tests.rs"],
        vec!["rust/gate/crates/lane_tier/src/snapshot/tests/order.rs"],
        vec!["rust/gate/crates/lane/CLAUDE.md"],
        vec!["rust/gate/crates/plan/src/plan.rs"],
        vec![],
    ] {
        assert_eq!(told(&none), "", "{none:?}");
    }
}
