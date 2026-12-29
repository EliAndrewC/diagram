// `make task-add` asks the filing checklist's first three questions of a measurement task and of a `docs` one as it is filed: such
// a task lands no code, and the checklist takes the place of a plan review.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::own_file::{file, refused, KIND};
use super::questions::{laid, text};
use super::{env_of, landed, quick_repo, words};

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
    task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
    let own = "---\nid: F9001.T01\ntitle: open\ntype: Lane\nresearch: rendering\n---\n";
    put(&root, "specs/open/features/9001-x/tasks/F9001.T01.md", own);
    put(&root, "specs/open/features/9001-x/plan.md", "");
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
    // the kind stands in the title, so the rule is given here
    let ruled = [env, &[("TASK_RULE", "none: a test's own task")]].concat();
    let said = super::cli_no_priority(&words(&args), &root, title, &env_of(&ruled));
    (said, super::listed(&root), super::sections(&root))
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
        assert!(
            !tasks.contains("T02") && !plan.contains("T02"),
            "{tasks}{plan}"
        );
        let (said, tasks, plan) = filed(title, &ANSWERS, "");
        assert_eq!(said.code, 0, "{title}: {}", said.stderr);
        assert!(tasks.contains("- [ ] T02 "), "{tasks}");
        assert!(plan.contains(BLOCK), "{plan}");
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_filing_of_any_other_kind_is_asked_nothing() {
    // a fix is asked nothing; one its filer knows to land no code carries the answers given, all three or none
    let local = "[kind: local/tooling] the gate refuses";
    // a fix says its rank, here neither blocking nor perf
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
    // one whose procedure runs the default, its plan reviewed, is asked all the same
    let (said, ..) = filed(DOCS, &[("TASK_PROCEDURE", "documentation")], "");
    assert_eq!(said.code, 2, "{}", said.stdout);
}

// Would catch: a measurement asked for the filing checklist's answers as well as its list's, or filed with neither, so that a plan review is
// owed; the three written twice where a filer gives them all the same; and a document's filing let off the checklist.
#[test]
fn a_measurement_is_asked_its_list_and_no_filing_checklist() {
    // Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
    let (_dir, root) = laid("questions-measured");
    let docs = ("TASK_KIND", "docs/tooling");
    let count = [
        docs,
        ("TASK_TYPE", "Measurement"),
        ("TASK_SORT", "quick count"),
    ];
    let given = [
        ("TASK_FIGURES", "both counts, by week"),
        ("TASK_POPULATION", "all of the landed tasks"),
        ("TASK_BEFORE", "nothing waits on it"),
    ];
    let twice = [&count[..], &given[..]].concat();
    refused(&root, &[], "t", &twice, "leave the three out");
    // its sort alone is missing: the refusal names no answer of the checklist's
    let (said, _) = file(&root, &[], "t", &count[..2]);
    assert!(said.stderr.contains("give SORT="), "{}", said.stderr);
    assert!(!said.stderr.contains("FIGURES="), "{}", said.stderr);
    let (said, _) = file(&root, &[], "t", &count);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let filed = text(&root, "S1");
    let block = "\n### S1 Filing checklist (in place of the plan review)\n\nIts items are questions 1, 4 and 10 of this task's Measurement list: answer them there.\n";
    assert!(filed.contains(block), "{filed}");
    assert!(filed.contains("### S1 Questions: Measurement, quick count"));
    // nothing is answered yet: the whole section is the stub
    let section = filed.split_once("\n---\n").unwrap().1;
    let left = karo_gate_plan::plan::template::without_stub(section, "S1").unwrap();
    assert_eq!(left.map(|l| l.trim().to_owned()), Some(String::new()));
    // a rule's text lands no code and has no such list
    let rule = [docs, ("TASK_TYPE", "Rule text"), ("TASK_SORT", "changed")];
    refused(&root, &[], "t", &rule, "with its filing checklist");
    // a measurement that lands code is reviewed: no checklist stands in the review's place
    let tool = [KIND, ("TASK_TYPE", "Measurement"), ("TASK_SORT", "a tool")];
    let (said, _) = file(&root, &[], "u", &tool);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!text(&root, "S2").contains("Filing checklist"));
}
