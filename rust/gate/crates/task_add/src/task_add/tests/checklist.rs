// RED FIRST (489 T89): `make task-add` asks the filing checklist's first three questions of a measurement task and of a `docs` one as
// it is filed (the GM 2026-12-18: "the checklist at filing replacing the plan review"); before T89 it filed both unasked.

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

const ANSWERS: [(&str, &str); 3] = [
    ("TASK_FIGURES", "both counts, by week"),
    ("TASK_POPULATION", "all 596 landed\ntasks, none sampled"),
    ("TASK_BEFORE", "nothing waits on it"),
];

const DOCS: &str = "[kind: docs/tooling] the two ledgers joined in one record";

const BLOCK: &str = "### T02 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** both counts, by week\n2. **The population and the share sampled.** all 596 landed tasks, none sampled\n3. **What it must run before.** nothing waits on it\n4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>\n";

// What filing `title` with `env` says, and the tasks and plan it leaves; `section` a file to file it with, "" for none.
fn filed(title: &str, env: &[(&str, &str)], section: &str) -> (crate::Reply, String, String) {
    let (_dir, root) = quick_repo("task-add-checklist");
    put(&root, "specs/9001-x/tasks.md", "- [ ] T01 open\n");
    put(&root, "specs/9001-x/plan.md", "");
    let with = format!("### {{T}} (x)\n\n- y\n\n{}", BLOCK.replace("T02", "{T}"));
    put(&root, "with.md", &with);
    put(&root, "without.md", "### {T} (x)\n\n- y\n");
    put(
        &root,
        "docs/process/procedures/judged.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- `make procedure-close`\n",
    );
    landed(&root);
    let mut args = vec!["9001"];
    if !section.is_empty() {
        args.extend(["--section", section]);
    }
    let said = super::super::cli_kind_with(&words(&args), &root, title, &env_of(env));
    let read = |f: &str| std::fs::read_to_string(root.join("specs/9001-x").join(f)).unwrap();
    (said, read("tasks.md"), read("plan.md"))
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_measurement_and_a_docs_task_are_asked_the_checklist_as_they_are_filed() {
    let measure = "[kind: mechanism/tooling] measure how long a filing takes";
    for title in [measure, DOCS] {
        let (said, tasks, plan) = filed(title, &ANSWERS[..2], "");
        assert_eq!(said.code, 2, "{title}: {}", said.stdout);
        assert!(said.stderr.contains("nothing written"), "{}", said.stderr);
        assert!(said.stderr.contains("give BEFORE=\"<"), "{}", said.stderr);
        assert!(!said.stderr.contains("FIGURES=\"<"), "{}", said.stderr);
        assert!(!tasks.contains("T02") && plan.is_empty(), "{tasks}{plan}");
        let (said, tasks, plan) = filed(title, &ANSWERS, "");
        assert_eq!(said.code, 0, "{title}: {}", said.stderr);
        assert!(tasks.contains("- [ ] T02 "), "{tasks}");
        assert!(plan.contains(BLOCK), "{plan}");
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_filing_that_lands_code_says_so_and_any_other_kind_is_asked_nothing() {
    let code = [("TASK_LANDS_CODE", "a new column the ledger's check reads")];
    let (said, _, plan) = filed(DOCS, &code, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!plan.contains("Filing checklist"), "{plan}");
    let (said, tasks, _) = filed(DOCS, &[("TASK_LANDS_CODE", "yes")], "");
    assert_eq!(said.code, 2, "{}", said.stdout);
    let words = "LANDS_CODE needs a REASON";
    assert!(said.stderr.contains(words), "{}", said.stderr);
    assert!(!tasks.contains("T02"), "{tasks}");
    // a fix is asked nothing; one its filer knows to land no code carries the answers given, all three or none
    let local = "[kind: local/tooling] the gate refuses";
    // 501 T23: a fix says its rank, here neither blocking nor perf
    let neither = ("TASK_BLOCKING", "0");
    let (said, _, plan) = filed(local, &[neither], "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!plan.contains("Filing checklist"), "{plan}");
    let answers: Vec<(&str, &str)> = ANSWERS.iter().copied().chain([neither]).collect();
    assert!(filed(local, &answers, "").2.contains(BLOCK));
    let (said, ..) = filed(local, &[ANSWERS[0], neither], "");
    let words = "give POPULATION=\"<";
    assert!(said.stderr.contains(words), "{}", said.stderr);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_filing_whose_checklist_stands_elsewhere_is_not_asked_again() {
    let (said, _, plan) = filed(DOCS, &[], "with.md");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(plan.matches("Filing checklist").count(), 1, "{plan}");
    assert_eq!(filed(DOCS, &[], "without.md").0.code, 2);
    // a note under another box, a close-out's round, a procedure whose opening check stands in the review's place
    for env in [
        ("TASK_FOLD_INTO", "T01"),
        ("TASK_CLOSE_OUT", "T01"),
        ("TASK_PROCEDURE", "judged"),
    ] {
        let (said, ..) = filed(DOCS, &[env], "");
        assert_eq!(said.code, 0, "{env:?}: {}", said.stderr);
    }
    // and one that runs the default, its plan reviewed
    let (said, ..) = filed(DOCS, &[("TASK_PROCEDURE", "documentation")], "");
    assert_eq!(said.code, 2, "{}", said.stdout);
}
