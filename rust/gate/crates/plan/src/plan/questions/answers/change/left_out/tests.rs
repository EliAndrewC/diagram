// What `make decide` tells a builder that its reviewer would find left out, the gate that reads the histories answered by a stand-in.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{plan_files, put, task_files};
use l7r_os::tempdir::TempDir;

use super::super::super::super::tests::root;
use super::super::tests::{block, WHOLE};
use super::super::{change_note, change_refusal, CHANGE};
use super::SHOWN;

// `f` run with `text` printed of every rule's history but `A.lost`'s, which cannot be read.
fn told<T>(text: &str, f: impl FnOnce() -> T) -> T {
    let text = text.to_owned();
    let gate = move |cmd: &Command, _: &str| {
        let words: Vec<_> = cmd.get_args().map(|a| a.to_string_lossy()).collect();
        let at = words.iter().position(|w| w == "--left-out")?;
        // the task as a heading writes it, and the answers
        assert_eq!(words[at + 1], "999 T07");
        assert!(words[at + 2].contains("a first attempt"), "{words:?}");
        assert_eq!(words.last().unwrap(), "src/a.rs");
        Some(Output {
            status: ExitStatus::from_raw(i32::from(words[at + 3] == "A.lost") << 8),
            stdout: text.clone().into_bytes(),
            stderr: Vec::new(),
        })
    };
    let before = l7r_os::spawn::answering(Some(Rc::new(gate)));
    let out = f();
    l7r_os::spawn::answering(before);
    out
}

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

// Would catch a review sent with an entry to read first that no answer names; one entry told twice for two rules; and the entries near, or
// a history that could not be read, passed over in silence or held against the task.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn an_attempt_no_answer_names_is_told_before_the_review() {
    let tree = TempDir::new("change-left-out");
    let dir = filed(&tree, "serves A.one; serves A.two");
    let ask = |text: &str| told(text, || change_refusal(&tree, &dir, "T07", None));
    let note = |text: &str| told(text, || change_note(&tree, &dir, "T07"));
    assert_eq!(ask(""), None);
    assert_eq!(note(""), "");
    let first = "FIRST: 1\n- A: Tried (S5) a.md:1\n";
    let why = ask(first).unwrap();
    let head = "T07's answer 2 leaves out 1 of the history entries";
    assert!(why.starts_with(head), "{why}");
    assert!(why.ends_with("`another trouble:`\n- A: Tried (S5) a.md:1\n"));
    let near = "NEAR: 1\n- A: Beside (S6) a.md:9\n";
    let why = ask(&format!("{first}{near}")).unwrap();
    let tail = "this one takes out:\n- A: Beside (S6) a.md:9\n";
    assert!(why.ends_with(tail), "{why}");
    // those near hold nothing back
    assert_eq!(ask(near), None);
    let said = note(near);
    let tail = "run make decide again.\n- A: Beside (S6) a.md:9\n";
    assert!(said.ends_with(tail), "{said}");
    let many: String = (0..SHOWN + 2).map(|n| format!("- A: e{n}\n")).collect();
    assert!(
        note(&format!("NEAR: 14\n{many}")).ends_with("- A: e11\n(2 older: make rule-history)\n")
    );
    let dir = filed(&tree, "serves A.lost");
    assert_eq!(
        told(first, || change_refusal(&tree, &dir, "T07", None)),
        None
    );
    let said = told(first, || change_note(&tree, &dir, "T07"));
    assert!(said.starts_with("decide: the earlier attempts at A.lost were NOT READ"));
    // no rule named, no history to read
    let dir = filed(&tree, "none: a file split alone");
    assert_eq!(told(first, || change_note(&tree, &dir, "T07")), "");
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
