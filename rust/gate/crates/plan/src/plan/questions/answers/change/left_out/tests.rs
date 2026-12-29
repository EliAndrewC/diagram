// What `make decide` tells a builder that its reviewer would find left out.

use std::path::Path;

use karo_gate_core::ci::fixtures::{plan_files, put, task_files};
use karo_os::tempdir::TempDir;

use super::super::super::super::tests::root;
use super::super::tests::{block, WHOLE};
use super::super::{change_note, change_refusal, CHANGE};
use super::SHOWN;

// The feature 999 of the tree `at`, its T07 of the rule `field`, its six answered.
fn filed(at: &Path, field: &str) -> std::path::PathBuf {
    let page = std::fs::read_to_string(root().join(CHANGE.page())).unwrap();
    put(at, CHANGE.page(), &page);
    let dir = at.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    task_files(
        &dir,
        &format!(
            "# Tasks\n\n- [ ] T07 [kind: local/tooling] [rule: {field}] [touches: src/a.rs] a\n"
        ),
    );
    plan_files(&dir, format!("# Plan\n{}", block(WHOLE)));
    dir
}

// Would catch a review sent with an entry to read first that no answer names; one entry told twice for two rules; and the entries near,
// those that name the same files, or a tree with no history to read, passed over in silence or held against the task.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn an_attempt_no_answer_names_is_told_before_the_review() {
    let tree = TempDir::new("change-left-out");
    let dir = filed(&tree, "serves A.one; serves A.two");
    let ask = |ident: &str, text: &str| {
        put(&tree, &format!("docs/process/{ident}/history.md"), text);
        let why = change_refusal(&tree, &dir, "T07", None);
        (why, change_note(&tree, &dir, "T07"))
    };
    std::fs::create_dir_all(tree.join("docs/process/A")).unwrap();
    assert_eq!(ask("A", ""), (None, String::new()));
    let first = "## Tried (S5)\n\n`one`, `two`\n";
    let why = ask("A", first).0.unwrap();
    let head = "T07's answer 2 leaves out 1 of the history entries";
    assert!(why.starts_with(head), "{why}");
    let line = "- A: Tried (S5) docs/process/A/history.md:1\n";
    assert!(why.ends_with(&format!("`another trouble:`\n{line}")),);
    let why = ask("A", &format!("{first}\n## Beside (S6)\n")).0.unwrap();
    let tail = "this one takes out:\n- A: Beside (S6) docs/process/A/history.md:5\n";
    assert!(why.ends_with(tail), "{why}");
    // of another decision, by the file the task touches; told once where the rule brings it too
    let same = "- B: Same file (S7) docs/process/B/history.md:1 [a.rs]\n";
    let why = ask("B", "## Same file (S7)\n\nsrc/a.rs\n").0.unwrap();
    assert!(why.ends_with(&format!("goes in answer 2 too:\n{same}")),);
    // those near, and those of the same files, hold nothing back
    let (why, said) = ask("A", "## Beside (S6)\n\na.rs\n");
    assert_eq!(why, None);
    assert!(said.contains("run make decide again.\n- A: Beside (S6) "),);
    assert!(said.ends_with(same) && said.matches("Beside (S6)").count() == 1);
    let many: String = (0..SHOWN + 2).map(|n| format!("## e{n}\n")).collect();
    let said = ask("A", &many).1;
    assert!(
        said.contains("- A: e11 docs/process/A/history.md:12\n(2 older: in the same history)\n"),
    );
    std::fs::remove_dir_all(tree.join("docs/process")).unwrap();
    let said = change_note(&tree, &dir, "T07");
    assert!(said.starts_with("decide: the earlier attempts at A.one were NOT READ"));
    // no rule named, no history to read
    let dir = filed(&tree, "none: a file split alone");
    assert_eq!(change_note(&tree, &dir, "T07"), "");
}

// Would catch a builder refused for its rule alone, then for the questions, then for the attempts to name: of 189 runs refused right after
// a refused one, 77 told such a later stage (S2281).
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
// Asserts PLAN_LINTED_BEFORE_REVIEW.all_at_once.
#[test]
fn the_rule_the_questions_and_the_attempts_are_told_in_one_refusal() {
    let tree = TempDir::new("change-at-once");
    let left = "T07's answer 2 leaves out 1 of the history entries";
    let gone = "T07's section holds none of the questions on a process change for T07: add this";
    let of = |field: &str, plan: &str| {
        let dir = filed(&tree, field);
        plan_files(&dir, format!("# Plan\n{plan}"));
        put(
            &tree,
            "docs/process/A/history.md",
            "## Tried (S5)\n\n`one`\n",
        );
        change_refusal(&tree, &dir, "T07", None).unwrap()
    };
    let why = of("serves A.one", "");
    assert!(why.starts_with(gone) && why.contains(left), "{why}");
    let open = block(WHOLE).replace("a first attempt", "");
    let why = of("serves A.one", &open);
    let told = why.contains("3 not answered. An answer");
    assert!(told && why.contains(left), "{why}");
    // which attempts are left out is not known before the rule is
    for (field, head) in [
        ("unsettled", "T07 names no process rule."),
        ("the lane", "T07's field `rule`"),
    ] {
        let why = of(field, "");
        let told = why.starts_with(head) && why.contains(gone);
        assert!(told && !why.contains(left), "{why}");
        let why = of(field, &block(WHOLE));
        let more = why.contains("owes this too");
        assert!(why.starts_with(head) && !more, "{why}");
    }
}

// Would catch "no rule" sent to a reviewer for a bug in a file that carries a rule, with no rule looked at; and one held up that names the
// rule it was weighed against, or whose files cite none that stands.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.unnamed_refused.
#[test]
fn no_rule_is_weighed_against_one_that_the_files_cite() {
    let tree = TempDir::new("change-unweighed");
    let cites = |rules: &str| put(&tree, "src/a.rs", &format!("// {}: {rules}\n", "PROCESS"));
    let ask = |field: &str| {
        let dir = filed(&tree, field);
        change_refusal(&tree, &dir, "T07", None)
    };
    put(
        &tree,
        "docs/process/A/CLAUDE.md",
        "- `one`: a.\n- `two`: b.\n",
    );
    let plain = "none: no rule changes here";
    cites("A.gone");
    assert_eq!(ask(plain), None);
    cites("A.one, A.gone");
    let why = ask(plain).unwrap();
    let head = "T07 names no process rule, and its files cite A.one. A bug";
    assert!(why.starts_with(head), "{why}");
    assert_eq!(ask("none: A.two does not speak of it, a clock alone"), None);
    assert!(ask("none: A.gone does not speak of it").is_some());
    let many: Vec<String> = (0..SHOWN + 1).map(|n| format!("r{n}")).collect();
    let card: String = many.iter().map(|r| format!("- `{r}`: a.\n")).collect();
    put(&tree, "docs/process/B/CLAUDE.md", &card);
    cites(&format!("B.{}", many.join(", B.")));
    assert!(ask(plain).unwrap().contains(" and 1 more. A bug"));
}
