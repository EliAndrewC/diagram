// What `make plan-section` shows of the earlier attempts at a task's rule.

use l7r_gate_core::ci::fixtures::{plan_files, put, task_files};
use l7r_os::tempdir::TempDir;

use super::super::super::super::super::show::show;
use super::super::tests::{block, WHOLE};

// What `make plan-section` prints of T07 of the tree `at`, its box `mark`, its rule `field` and its section the six answered as `said`.
fn printed(at: &TempDir, (mark, field): (&str, &str), said: [&str; 6]) -> String {
    let dir = at.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    let line = format!("- [{mark}] T07 [kind: local/tooling] [rule: {field}] a\n");
    task_files(&dir, &format!("# Tasks\n\n{line}"));
    plan_files(&dir, format!("# Plan\n{}", block(said)));
    show(&dir, "T07", false)
}

const SHOWN: &str = "WHAT WAS TRIED BEFORE";

// Would catch a builder shown its task with no word of the earlier attempts at its rule, its own entry among them, the decision's others
// counted wrong, an attempt cut from its `Reopens` line, or the list printed again once question 2 is answered.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_task_is_shown_with_what_was_tried_before_at_its_rule_until_it_is_answered() {
    let tree = TempDir::new("change-earlier");
    let mut open = WHOLE;
    open[1] = "<what you saw>";
    let rule = (" ", "serves A.one; serves B.two");
    let said = printed(&tree, rule, open);
    assert!(said.contains("A.one: NOT READ, no history"), "{said}");
    let own = "## Mine (999 T07)\n\n`one`\n\n";
    let tried = "## Tried (S5)\n\n`one`\n- **Reopens**: a case.\n\n## Beside (S6)\n";
    put(&tree, "docs/process/A/history.md", &format!("{own}{tried}"));
    let said = printed(&tree, rule, open);
    let first = "A.one: 1 to read first; 1 more in its decision, which `make decide` shows\n- A: Tried (S5) [names the rule] docs/process/A/history.md:5\n  Reopens: a case.\nB.two: 0 to read first; 0 more";
    assert!(said.contains(first), "{said}");
    assert!(!printed(&tree, rule, WHOLE).contains(SHOWN));
    assert!(!printed(&tree, ("x", rule.1), open).contains(SHOWN));
}

// Would catch a task whose field names no rule yet left with no word of the history, and one that has said why it names none shown one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_rule_not_settled_is_asked_for_and_none_is_shown_nothing() {
    let tree = TempDir::new("change-earlier-unsettled");
    let mut open = WHOLE;
    open[1] = "";
    let said = printed(&tree, (" ", "unsettled"), open);
    assert!(said.contains("==> T07: its field `rule` names no rule yet"));
    let said = printed(&tree, (" ", "none: a file split alone"), open);
    assert!(!said.contains(SHOWN) && !said.contains("names no rule yet"));
}
