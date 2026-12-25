// `make task-add` writes the questions of a task's types into its file, by the sort of work the filing says it is.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::put;

use super::own_file::{changed, file, put_lists, refused, world, HOOK_SORTS, KIND, STANDALONE};
use super::{landed, words};
use crate::tests::env_of;

const ANSWER: &str = "**Answer**: <";

// [`world`] in the features' new layout, with the pages of the lists.
fn laid(tag: &str) -> (l7r_gate_task_tree::told::Told, PathBuf) {
    let (dir, root) = world(tag);
    put(
        &root,
        "specs/open/features/9002-y/spec.md",
        "# Y\n\n**Status**: Open\n",
    );
    put(
        &root,
        "specs/open/features/9002-y/tasks.md",
        "- [ ] T01 one\n",
    );
    put_lists(&root);
    landed(&root);
    (dir, root)
}

// The file of the standalone task `id`.
fn text(root: &Path, id: &str) -> String {
    std::fs::read_to_string(root.join(format!("{STANDALONE}/{id}.md"))).unwrap()
}

// Would catch: a hook's or a measurement's task filed with no questions, or with those of other work; and a list attached to a type whose
// list is not in force.
#[test]
fn a_filing_writes_the_questions_its_sort_of_work_is_asked() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-filed");
    let both = [
        KIND,
        ("TASK_TYPE", "Hook, Measurement"),
        ("TASK_SORT", "quick count,\nsmall change: 10"),
    ];
    let (said, _) = file(&root, &[], "t", &both);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let filed = text(&root, "S1");
    for heading in [
        "\n\n### S1 Questions: Hook, small change: 10 (docs/process/question-lists/hooks.md)\n\n",
        "\n\n### S1 Questions: Measurement, quick count (docs/process/question-lists/measurements.md)\n\n",
    ] {
        assert!(filed.contains(heading), "{filed}");
    }
    assert_eq!(filed.matches(ANSWER).count(), 2 + 4, "{filed}");
    // its section is the stub alone, so it owes no plan review yet
    let section = filed.split_once("\n---\n").unwrap().1;
    let left = l7r_gate_plan::plan::template::without_stub(section, "S1").unwrap();
    assert_eq!(left.unwrap().trim(), "");

    let (said, _) = file(&root, &[], "t", &[KIND, ("TASK_TYPE", "Lane")]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!text(&root, "S2").contains("Questions:"));
}

// Would catch: a filing whose questions cannot be told apart let through with none, and a mistyped sort dropped in silence.
#[test]
fn a_sort_not_said_or_not_known_is_refused_with_the_sorts() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-refused");
    let before = changed(&root);
    let ask = "its questions go by the sort of work it is (502 T04): give SORT=, one of";
    let hook = [KIND, ("TASK_TYPE", "Hook")];
    refused(&root, &[], "t", &hook, &format!("{ask} {HOOK_SORTS}\n"));
    let both = [
        KIND,
        ("TASK_TYPE", "Hook, Measurement"),
        ("TASK_SORT", "changed"),
    ];
    refused(
        &root,
        &[],
        "t",
        &both,
        &format!("{ask} Measurement: one figure | "),
    );
    let none = [KIND, ("TASK_TYPE", "Hook, Measurement")];
    refused(
        &root,
        &[],
        "t",
        &none,
        "question-lists/hooks.md); and one of Measurement: one figure | ",
    );
    let odd = [KIND, ("TASK_TYPE", "Hook"), ("TASK_SORT", "changed, odd")];
    let no_sort = "is no sort of work of a question list its type attaches";
    refused(
        &root,
        &[],
        "t",
        &odd,
        &format!("SORT=: `odd` {no_sort}: {HOOK_SORTS}\n"),
    );
    let lane = [KIND, ("TASK_TYPE", "Lane"), ("TASK_SORT", "changed")];
    refused(
        &root,
        &[],
        "t",
        &lane,
        &format!("SORT=: `changed` {no_sort}: it attaches none\n"),
    );
    std::fs::remove_file(root.join("docs/process/question-lists/hooks.md")).unwrap();
    refused(
        &root,
        &[],
        "a hook",
        &[KIND],
        "its line shows TYPE=\"Hook\"\n",
    );
    refused(
        &root,
        &[],
        "t",
        &hook,
        "docs/process/question-lists/hooks.md: ",
    );
    assert_eq!(changed(&root), before);
}

// Would catch: a tier review's find refused for a sort nobody is asked, and a list written twice.
#[test]
fn a_carry_gets_the_whole_list_and_a_section_that_has_one_no_second() {
    // Asserts QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-carried");
    let nine = words(&["9002"]);
    let (said, _) = super::super::cli_wrote_with(&nine, &root, "a slow hook", &env_of(&[]));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let own = root.join("specs/open/features/9002-y/tasks/F9002.T02.md");
    let filed = std::fs::read_to_string(own).unwrap();
    assert!(
        filed.contains("### T02 Questions: Hook, sort not said ("),
        "{filed}"
    );
    assert_eq!(filed.matches(ANSWER).count(), 10);

    put(
        &root,
        "had.md",
        "---\ntype: Hook\n---\n\n### {T} Questions: Hook, new (x)\n\nmine\n",
    );
    let (said, _) = file(&root, &["--section", "had.md"], "t", &[KIND]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let filed = text(&root, "S1");
    assert!(filed.contains("mine") && !filed.contains(ANSWER), "{filed}");
}

// Would catch: a type its line or its files show and its filer left out, never said.
#[test]
fn the_types_the_words_show_and_the_filer_left_out_are_told() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed, QUESTIONS_ANSWERED_IN_PROPORTION.attached_at_filing.
    let (_dir, root) = laid("questions-also");
    let lane = [
        KIND,
        ("TASK_TYPE", "lane"),
        ("TASK_FILES", "rust/guard/a.rs"),
    ];
    let (said, _) = file(&root, &[], "a landing moved to the end", &lane);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let shown = "task-add: its words also show";
    let add = "where its work is on that too, add it to its file's `type`";
    let page = "with the questions of docs/process/question-lists/hooks.md";
    let first = |said: &crate::Reply| said.stderr.lines().next().unwrap().to_owned();
    assert_eq!(first(&said), format!("{shown} Hook, Move: {add}, {page}"));
    let (said, _) = file(&root, &[], "a landing moved to the top", &lane[..2]);
    assert_eq!(first(&said), format!("{shown} Move: {add}"));
}
