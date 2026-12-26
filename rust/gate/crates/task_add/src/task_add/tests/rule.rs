// `make task-add RULE=`: the process rule a filing names, held to the cards, and what is written where it names none.

use l7r_gate_core::ci::fixtures::put;

use super::super::rule::{asked, Asked};
use super::super::speed_up::CLOSE_OUT;
use super::own_file::{changed, file, put_lists, refused, world, KIND};
use crate::tests::env_of;

const CARD: &str = "docs/process/A/CLAUDE.md";

// Would catch a rule not written into the task's file, one on no card filed, and a tooling filing that names none refused or not told.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing and PROCESS_CHANGE_NAMES_ITS_RULE.rule_on_a_card.
#[test]
fn a_filing_names_its_rule_and_one_on_no_card_is_refused() {
    let (_dir, root) = world("task-rule");
    put_lists(&root);
    put(&root, CARD, "x\n\n- `one`: a.\n");
    let before = changed(&root);
    let of = |rule| [KIND, ("TASK_RULE", rule)];
    refused(
        &root,
        &[],
        "t",
        &of("serves A.two"),
        "RULE=: `A.two` is on no card",
    );
    refused(
        &root,
        &[],
        "t",
        &of("the lane"),
        "RULE=: `the lane` is not of the form",
    );
    assert_eq!(changed(&root), before);
    let (said, wrote) = file(&root, &[], "t", &of("changes `A.one`"));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        !said.stderr.contains("names no process rule"),
        "{}",
        said.stderr
    );
    let text = wrote.moved[0].after.clone().unwrap();
    assert!(text.contains("\nrule: changes `A.one`\n"), "{text}");
    let (said, wrote) = file(&root, &[], "another", &[KIND]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr.contains("task-add: it names no process rule. "),
        "{}",
        said.stderr
    );
    let text = wrote.moved[0].after.clone().unwrap();
    assert!(!text.contains("\nrule: "), "{text}");
}

// Would catch the header of a SECTION= file filed with a rule on no card, written twice, or called misspelled.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_on_a_card.
#[test]
fn a_draft_s_own_rule_is_held_to_the_same() {
    let (_dir, root) = world("task-rule-draft");
    put_lists(&root);
    put(&root, CARD, "x\n\n- `one`: a.\n");
    put(&root, "bad.md", "---\nrule: serves A.two\n---\ntext\n");
    put(&root, "good.md", "---\nrule: serves A.one\n---\ntext\n");
    let section = |name| ["--section", name];
    refused(
        &root,
        &section("bad.md"),
        "t",
        &[KIND],
        "`A.two` is on no card",
    );
    let both = [KIND, ("TASK_RULE", "serves A.one")];
    refused(
        &root,
        &section("good.md"),
        "t",
        &both,
        "has its own `rule`: give one",
    );
    let (said, wrote) = file(&root, &section("good.md"), "t", &[KIND]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stderr.contains("misspelled"), "{}", said.stderr);
    let text = wrote.moved[0].after.clone().unwrap();
    assert_eq!(text.matches("rule: serves A.one").count(), 1, "{text}");
}

// Would catch map work asked for a rule, and a program's filing told what nobody reads or left with no mark.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing.
#[test]
fn a_program_s_filing_is_unsettled_and_map_work_is_asked_nothing() {
    let dir = l7r_os::tempdir::TempDir::new("task-rule-who");
    let said = |line: &str, env: &[(&str, &str)], need: bool| {
        asked(&dir, line, None, (&env_of(env), need)).unwrap()
    };
    let unsettled = Asked {
        field: "unsettled".to_owned(),
        told: String::new(),
    };
    let tooling = "[kind: local/tooling] t";
    assert_eq!(said(tooling, &[], false), unsettled);
    assert_eq!(
        said(tooling, &[("TASK_SPEEDUP", CLOSE_OUT)], true),
        unsettled
    );
    // no kind either: its start asks only where the field says so
    assert_eq!(said("t", &[], false), unsettled);
    assert_eq!(said("t", &[], true), Asked::default());
    for need in [true, false] {
        assert_eq!(said("[kind: local/map] t", &[], need), Asked::default());
    }
    let none = [("TASK_RULE", "none: a file split alone")];
    assert_eq!(said(tooling, &none, true).field, "none: a file split alone");
}
