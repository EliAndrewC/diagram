// What the project's program answers of a task: its text, its refusal, or why it gave neither.

use std::path::Path;

use l7r_gate_core::ci::fixtures::put;

use super::ask;
use crate::tests::{held_repo, root_of};

// The project of `root` lists the shell script `script` as `name`.
pub(crate) fn listed(root: &Path, name: &str, script: &str) {
    put(root, &format!("asked/{name}.sh"), &format!("{script}\n"));
    let line = format!("{name} = \"sh {}/asked/{name}.sh\"\n", root.display());
    put(root, ".settings/project/tasks.toml", &line);
}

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
