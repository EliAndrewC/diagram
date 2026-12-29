// What the project's program answers of a task: its text, its refusal, or why it gave neither.

use std::path::Path;

use serde_json::json;

use super::{ask, close_owed, told};
use crate::testkit::{held_repo, listed, root_of};

// Catches a program that failed, or that could not be started, taken as one that let the task pass.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn an_answer_is_a_text_or_a_refusal_and_no_other_exit_passes() {
    let dir = held_repo("project-asked");
    let root = root_of(&dir);
    let asked = || ask(&root, "may-start", "9001-x", &[]);
    assert_eq!(asked(), Ok(Ok(String::new())));
    listed(&root, "may-start", "echo yes");
    assert_eq!(asked(), Ok(Ok("yes\n".to_owned())));
    listed(&root, "may-start", "echo no >&2; exit 2");
    assert_eq!(asked(), Ok(Err("no\n".to_owned())));
    listed(&root, "may-start", "echo broke >&2; exit 1");
    let why = "the project's `may-start` failed, exit 1: broke".to_owned();
    assert_eq!(asked(), Err(why));
    listed(&root, "may-start", "echo building >&2; exit 75");
    assert!(asked().unwrap_err().contains("could not be started"));
}

// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
// Catches an answer that cannot be read taken for none.
#[test]
fn an_answer_told_as_json_is_read_or_said() {
    let dir = held_repo("project-told");
    let root = root_of(&dir);
    let asked = || told(&root, "filed", &json!({"words": "w"}));
    assert_eq!(asked(), Ok(None));
    listed(&root, "filed", "cat");
    assert_eq!(asked(), Ok(Some(Ok(json!({"words": "w"})))));
    listed(&root, "filed", "echo no >&2; exit 2");
    assert_eq!(asked(), Ok(Some(Err("no\n".to_owned()))));
    listed(&root, "filed", "echo none");
    let why = asked().unwrap_err();
    assert!(why.contains("`filed` gave no answer that reads"), "{why}");
}

// Asserts RESEARCH_CLAIMS_CHECKED.closes_checked.
// Catches a feature closed because the program that says what it owes failed, answered of other features, or was asked of another tree.
#[test]
fn a_closing_feature_owes_what_the_project_of_its_own_tree_says() {
    let dir = held_repo("project-close-owed");
    let root = root_of(&dir);
    let feature = root.join("specs/open/features/9001-x");
    let owed = |dirs: &[&Path]| close_owed(dirs);
    assert_eq!(owed(&[]), Ok(Vec::new()));
    assert_eq!(owed(&[&feature]), Ok(vec![Vec::new()]));
    listed(&root, "close-owed", "echo \"[[\\\"$1 owes\\\"]]\"");
    let real = feature.canonicalize().unwrap();
    let want = vec![vec![format!("{} owes", real.display())]];
    assert_eq!(owed(&[&feature]), Ok(want));
    let two = owed(&[&feature, &feature]).unwrap_err();
    let held = two.contains("answered of 1 feature(s), asked of 2");
    assert!(held, "{two}");
    for (script, why) in [
        ("echo no >&2; exit 2", "no"),
        ("echo broke >&2; exit 1", "broke"),
        ("echo x", "gave no answer that reads"),
    ] {
        listed(&root, "close-owed", script);
        assert!(owed(&[&feature]).unwrap_err().contains(why), "{script}");
    }
    let gone = root.join("specs/open/features/9002-y");
    assert!(owed(&[&gone]).unwrap_err().contains("9002-y"));
}
