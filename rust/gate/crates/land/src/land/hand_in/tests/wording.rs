// RED FIRST (483 T49): at `staged` a task whose plan section declares `**Wording only.**` is asked the tick's wording check at its
// hand-in - the tree's changed paths read in place of the commits since its `make task-start` - so a change in what runs, or no
// `make task-start` for the tick to read its commits from, refuses it with nothing committed. Before T49 only the lane's tick asked
// it: 483 T47's hand-in (6db4007da4, five history entries under `docs/process/`) went onto `staging` and was ejected at lane-427 as
// repair r466, the tick saying it had no `make task-start`.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_shared::builder_pool::Base;

use super::super::super::tests::has;
use super::super::run;
use super::landed;

const STAGING: &str = "refs/heads/staging";

// T1's section, declared wording only.
const PLAN: &str =
    "# Plan\n\n## T1 the words\n\n#### T1 Decisions\n\n**Wording only.** the words\n";

// `make builder-done T=T1 F=449` at `staged`, the real first pass over the fixture's landing.
fn at(fx: &super::Fx, tree: &Path) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    let msg = "449 T1: the words\n\nDecisions: none";
    run(&args, tree, (msg, "", ""), &Ok(Base::Staged), &|a| {
        super::pass(&fx.land, a)
    })
}

// The fixture's tree held for 449 T1 at `staged`, its section wording only.
fn wording_only(tag: &str) -> (super::Fx, std::path::PathBuf) {
    let (fx, tree) = super::at_hand_in(tag);
    git(&fx.root, &["update-ref", STAGING, "HEAD"]);
    put(&tree, "specs/449-x/plan.md", PLAN);
    (fx, tree)
}

// T1's `make task-start` row in the clone's start log.
fn started(fx: &super::Fx) {
    let row = r#"{"feature": "449-x", "task": "T1", "utc": "2026-12-12T00:00:00Z"}"#;
    std::fs::write(fx.root.join(".git/task-starts.jsonl"), format!("{row}\n")).unwrap();
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn at_staged_a_wording_only_section_whose_tree_changes_what_runs_is_refused() {
    let (fx, tree) = wording_only("staged-wording-runs");
    started(&fx);
    // the fixture's tree changes rust/held.rs, which runs
    let said = at(&fx, &tree);
    super::refused_by_the_first_pass(
        &fx,
        &said,
        "T1's section says wording only, but rust/held.rs changed in what runs",
    );
    has(&said.stderr, "then run make builder-done again");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn at_staged_a_wording_only_section_with_no_task_start_is_refused_as_the_tick_refuses_it() {
    let (fx, tree) = wording_only("staged-wording-unstarted");
    std::fs::remove_file(tree.join("rust/held.rs")).unwrap();
    put(&tree, "specs/449-x/notes.md", "the words\n");
    let said = at(&fx, &tree);
    super::refused_by_the_first_pass(
        &fx,
        &said,
        "T1's section says wording only, but it has no `make task-start`",
    );
    has(&said.stderr, "then run make builder-done again");
    has(&said.stderr, "(make task-start F=449-x T=T1)");
    // a start log the check cannot read refuses, never clears
    std::fs::write(fx.root.join(".git/task-starts.jsonl"), "[]\n").unwrap();
    super::refused_by_the_first_pass(
        &fx,
        &at(&fx, &tree),
        "T1's wording-only check could not be asked: ",
    );
    // started, and only the feature's records changed: it lands on staging
    started(&fx);
    landed(&at(&fx, &tree));
}

// 489 T89: a task whose filing checklist stands in place of its plan review, its tree changing code.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn at_staged_a_filing_checklist_beside_code_is_refused_and_one_beside_a_document_lands() {
    let (fx, tree) = wording_only("staged-checklist-code");
    started(&fx);
    let plan = "# Plan\n\n## T1 a count\n\n### T1 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";
    put(&tree, "specs/449-x/plan.md", plan);
    let said = at(&fx, &tree);
    super::refused_by_the_first_pass(
        &fx,
        &said,
        "T1's filing checklist is for work that lands no code, but rust/held.rs changed",
    );
    let (fx, tree) = wording_only("staged-checklist-doc");
    started(&fx);
    std::fs::remove_file(tree.join("rust/held.rs")).unwrap();
    put(&tree, "specs/449-x/plan.md", plan);
    put(&tree, "docs/process/notes.md", "the words\n");
    landed(&at(&fx, &tree));
}

#[test]
fn a_base_git_cannot_diff_against_leaves_the_untracked_paths_alone() {
    let (_fx, tree) = super::at_hand_in("wording-bad-base");
    let tasks = ["T1".to_owned()];
    let asked = super::Asked {
        tree: &tree,
        base: "no-such-ref",
        feature: "449",
        tasks: &tasks,
        note: "",
        message: "",
        kind: "",
        staged: true,
    };
    // `git diff` against no ref fails and names nothing; the untracked file is still read
    assert_eq!(
        super::super::wording::changed(&asked),
        vec!["rust/held.rs".to_owned()]
    );
}
