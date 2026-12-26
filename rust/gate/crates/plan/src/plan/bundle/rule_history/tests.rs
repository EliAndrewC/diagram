// The earlier attempts at a rule in a plan review's bundle, the gate answered by a stand-in.

use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use super::super::super::tests::repo;
use super::super::build;
use super::{asked, rule_history};
use crate::checks::scratch;

// `f` run with the gate answered by the words it was given, or, for the rule `A.lost`, by a failure.
fn answered<T>(f: impl FnOnce() -> T) -> T {
    let gate = |cmd: &Command, _: &str| {
        let words: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let of = words.iter().position(|w| w == "--rule-history")?;
        let code = i32::from(words[of + 1] == "A.lost") << 8;
        Some(Output {
            status: ExitStatus::from_raw(code),
            stdout: format!("asked {}\n", words[of + 1..].join(" ")).into_bytes(),
            stderr: Vec::new(),
        })
    };
    let before = l7r_os::spawn::answering(Some(Rc::new(gate)));
    let out = f();
    l7r_os::spawn::answering(before);
    out
}

// Would catch a rule only served, or none, read for the reviewer; one of two tasks read twice; and the task's files left out.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn only_a_rule_changed_or_added_is_asked_for_and_once() {
    let lines = "# T\n- [ ] T01 [touches: src/a.rs, src/b] [rule: changes A.one; serves A.two; adds B.new: a rule in a sentence] x\n- [ ] T02 [rule: changes A.one] y\n- [ ] T03 [rule: none: a file split alone] z\n- [ ] T04 [rule: unsettled] z\n- [ ] T05 z\n";
    let files = vec!["src/a.rs".to_owned(), "src/b".to_owned()];
    let both = [
        ("A.one".to_owned(), files.clone()),
        ("B.new".to_owned(), files),
    ];
    assert_eq!(asked(lines), both);
}

// Would catch a history that could not be read passed off as a rule never tried before.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn a_history_that_cannot_be_read_says_so() {
    let line = "- [ ] T01 [rule: changes A.lost; changes A.one] x\n";
    let said = answered(|| rule_history(Path::new("/tree"), line)).unwrap();
    assert!(said.contains("\n\nNOT READ: `make rule-history RULE=A.lost` failed."));
    assert!(said.ends_with("\nasked A.one /tree\n"), "{said}");
}

// Would catch the file written and never named to the reviewer, or named where no rule is changed.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed.
#[test]
fn the_bundle_holds_the_earlier_attempts_and_its_manifest_names_them() {
    let root = repo();
    let dir = root.join("specs/open/features/999-x");
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in [
        ("plan.md", "# Plan\n"),
        ("spec.md", "# Spec\n"),
        ("request.md", "> the GM's words\n"),
        (
            "tasks.md",
            "- [ ] T05 [rule: changes A.one] x\n- [ ] T06 [rule: serves A.one] y\n",
        ),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    for (task, holds) in [("T05", true), ("T06", false)] {
        let under = [(format!("the section of {task}"), "the section".to_owned())];
        let out = scratch("out");
        let manifest = answered(|| build(&dir, &out, "t", &under, &[], "h")).unwrap();
        let said = std::fs::read_to_string(&manifest).unwrap();
        assert_eq!(said.contains("`rule-history.md`"), holds, "{said}");
        let file = std::fs::read_to_string(manifest.with_file_name("rule-history.md"));
        assert_eq!(file.is_ok_and(|t| t.contains("asked A.one ")), holds);
    }
}
