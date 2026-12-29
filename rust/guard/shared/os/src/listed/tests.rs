// Tests of the programs a project lists, on real ones: what is judged here is whether each was started. The projects are made up.

use std::path::Path;

use super::{by_name, each, named};
use crate::tempdir::TempDir;

fn project(name: &str, checks: &str) -> TempDir {
    let dir = TempDir::new(name);
    let file = dir.path().join(l7r_project::listed::file("checks"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, checks).unwrap();
    dir
}

fn script(top: &Path, name: &str, text: &str) {
    std::fs::write(top.join(name), text).unwrap();
}

// Catches a program that was not given its input, or not started at the tree's top, and a refusal lost.
#[test]
fn each_is_given_the_input_and_its_answer_read() {
    let dir = project("listed-each", "echo = \"cat\"\nno = \"sh no.sh\"\n");
    script(dir.path(), "no.sh", "echo refused >&2\nexit 2\n");
    let said = each(dir.path(), "checks", "a.rs\nb.rs\n").unwrap();
    let said: Vec<_> = said
        .into_iter()
        .map(|(l, s)| (l.name, s.unwrap()))
        .collect();
    assert_eq!(
        (said[0].0.as_str(), said[0].1.out.as_str()),
        ("echo", "a.rs\nb.rs")
    );
    let no = &said[1].1;
    assert_eq!((no.code, no.err.as_str()), (2, "refused"));
}

// Catches a program that never ran taken as one that passed, and those after it left unasked.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_that_cannot_be_started_is_said_and_the_rest_are_asked() {
    let lines = "gone = \"tools/gone\"\nlost = \"sh lost.sh\"\nunbuilt = \"sh unbuilt.sh\"\n\
                 cut = \"sh cut.sh\"\nlast = \"true\"\n";
    let dir = project("listed-gone", lines);
    script(dir.path(), "lost.sh", "tools/none\n");
    script(dir.path(), "unbuilt.sh", "exit 75\n");
    // the shell's own pid, and no other
    script(dir.path(), "cut.sh", "kill -KILL $$\n");
    let said = each(dir.path(), "checks", "").unwrap();
    let why = |n: usize| said[n].1.as_ref().unwrap_err().as_str();
    let list = dir.path().join(".settings/project/checks.toml");
    let opening = format!(
        "the project's `gone` (`tools/gone`, in {}) failed: it could not be started: ",
        list.display()
    );
    assert!(why(0).starts_with(&opening), "{}", why(0));
    assert!(why(1).contains("it could not be started: exit 127: "));
    assert!(why(2).contains("it could not be started: exit 75: "));
    assert!(why(3).ends_with("a signal ended it before it answered"));
    assert!(said[4].1.as_ref().unwrap().ok());
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_that_cannot_be_read_starts_nothing() {
    let dir = project("listed-broken", "<<<<<<< ours\n");
    assert!(each(dir.path(), "checks", "").is_err());
}

// Catches a caller's word of several parted at its spaces, and another program of the list started.
#[test]
fn one_asked_by_name_is_given_the_callers_words_whole() {
    let dir = project("listed-named", "no = \"false\"\necho = \"sh said.sh a\"\n");
    script(dir.path(), "said.sh", "printf '%s|' \"$@\"\n");
    let words = ["b c".to_owned(), String::new()];
    let said = named(dir.path(), ("checks", "echo"), &words)
        .unwrap()
        .unwrap();
    assert_eq!(said.out, "a|b c||");
    assert_eq!(named(dir.path(), ("checks", "other"), &[]), Ok(None));
}

// Catches a report whose program is not built taken for its answer.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_asked_by_name_and_not_built_is_an_error() {
    let dir = project("listed-named-unbuilt", "gone = \"sh gone.sh\"\n");
    script(dir.path(), "gone.sh", "echo none kept >&2; exit 75\n");
    let why = named(dir.path(), ("checks", "gone"), &[]).unwrap_err();
    assert!(why.contains("exit 75: none kept"), "{why}");
}

// Catches the wrong program of a list asked, its words or input dropped, or one not built taken as an answer.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn one_is_asked_by_its_name_with_words_and_input() {
    let lines = "no = \"false\"\nyes = \"sh yes.sh\"\nunbuilt = \"sh unbuilt.sh\"\n";
    let dir = project("listed-name", lines);
    script(dir.path(), "yes.sh", "echo \"$1\"; cat; exit 2\n");
    script(dir.path(), "unbuilt.sh", "exit 75\n");
    let top = dir.path();
    let ask = |name: &str| by_name((top, top), ("checks", name), &["word"], "in");
    let said = ask("yes").unwrap().unwrap();
    assert_eq!((said.code, said.out.as_str()), (2, "word\nin"));
    assert!(ask("other").unwrap().is_none());
    assert!(ask("unbuilt").unwrap_err().contains("exit 75"));
}
