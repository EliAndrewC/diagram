// The verbs, dispatched.

use karo_gate_task_base::testkit::{held_repo, root_of};
use karo_gate_task_tree::world::into_layout;

#[test]
fn the_binary_s_three_verbs_are_dispatched() {
    let dir = held_repo("dispatch");
    // the pool's verb asks its coordinator's tree, so the scratch repository is put into the pool's layout
    let root = into_layout(&root_of(&dir));
    assert!(crate::cli("tick", &[], &root)
        .stderr
        .starts_with("usage: tick-task.py"));
    assert!(crate::cli("task-start", &[], &root)
        .stderr
        .starts_with("usage: task_start.py"));
    assert!(crate::cli("task-unstart", &[], &root)
        .stderr
        .starts_with("usage: make task-unstart"));
    assert!(crate::cli("task-withdraw", &[], &root)
        .stderr
        .starts_with("usage: make task-withdraw"));
    assert!(crate::cli("builder-done", &[], &root)
        .stderr
        .starts_with("usage: make builder-done"));
}

// Catches a verb of the project's own answered by nothing, its words or folder lost, or one it does not list taken as done.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_verb_of_the_project_s_own_is_its_listed_program_s() {
    let dir = held_repo("dispatch-listed");
    let root = root_of(&dir);
    let words = ["allow".to_owned(), "a.rs".to_owned()];
    let none = crate::cli("phase-read", &words, &root);
    assert_eq!(none.code, 2);
    assert!(none
        .stderr
        .contains("lists no such command in .settings/project/tasks.toml"));
    let list = format!("phase-read = \"sh {}/say.sh\"\n", root.display());
    karo_gate_core::ci::fixtures::put(&root, ".settings/project/tasks.toml", &list);
    karo_gate_core::ci::fixtures::put(&root, "say.sh", "echo \"$@\"; echo why >&2; exit 3\n");
    let said = crate::cli("phase-read", &words, &root);
    let got = (said.code, said.stdout.as_str(), said.stderr.as_str());
    assert_eq!(got, (3, "allow a.rs\n", "why\n"));
}
