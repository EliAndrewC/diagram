//! 477 T25: a filing whose title (or `FILES=`) names paths an open task of its feature names - by its box line or its queue entry -
//! is told that task and the way to fold it there; never refused.

use l7r_gate_core::ci::fixtures::put;

use super::super::tests::{landed, quick_repo, words};
use crate::tests::env_of;

const TASKS: &str = "- [x] T01 done in rust/gate/crates/task/src/tick.rs\n\
                     - [ ] T02 the tick's wording, rust/gate/crates/task/src/tick/text.rs\n\
                     - [ ] T03 a lane step\n\
                     - [ ] T04 a page of docs/other.md\n\
                     - [ ] GM review (make gm-reviewed F=9001)\n";
const QUEUE: &str = "T03 fix crates=- files=scripts/gates\n";

#[test]
fn a_filing_naming_an_open_task_s_files_is_told_that_task_and_filed() {
    let (_dir, root) = quick_repo("task-add-fold");
    put(&root, "specs/9001-x/tasks.md", TASKS);
    put(&root, "specs/9001-x/queue.txt", QUEUE);
    landed(&root);
    let file = |title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(env))
    };
    // the title's path under T02's crate: T02 named by its line, the closed T01 never
    let said = file(
        "tick.rs drops a note in rust/gate/crates/task/src/tick.rs",
        &[],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("open T02 (its line) both name rust/gate/crates/task"),
        "{}",
        said.stdout
    );
    assert!(
        !said.stdout.contains("T01") && !said.stdout.contains("T04"),
        "{}",
        said.stdout
    );
    // FILES= alone: T03 by its queue entry
    let said = file(
        "a script's exit",
        &[("TASK_FILES", "scripts/gates/l7r-gate.sh Makefile")],
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("open T03 (its queue entry) both name scripts/gates"),
        "{}",
        said.stdout
    );
    // a filing that touches no open task's files: as before
    let said = file("something in research/other.md", &[]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("open T0"), "{}", said.stdout);
    // each filed: three boxes past the fixture's four
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    assert_eq!(tasks.matches("- [ ] T").count(), 6, "{tasks}");
}

#[test]
fn a_refused_filing_or_one_naming_no_path_is_said_as_before_and_a_long_list_is_cut() {
    let dir = crate::tests::repo("task-add-fold-told");
    let root = crate::tests::root_of(&dir);
    let d = root.join("specs/9001-x");
    let boxes: String = (1..=7)
        .map(|n| format!("- [ ] T0{n} edits scripts/gates/a.sh\n"))
        .collect();
    put(&root, "specs/9001-x/tasks.md", &boxes);
    let said = |code| crate::reply("filed\n".to_owned(), String::new(), code);
    let told = |title: &str, code| super::told(&root, &d, "T07", title, &env_of(&[]), said(code));
    assert_eq!(told("edits scripts/gates/a.sh", 2).stdout, "filed\n");
    assert_eq!(told("names no path at all", 0).stdout, "filed\n");
    let long = told("edits scripts/gates", 0).stdout;
    assert_eq!(long.matches("and open T0").count(), 5, "{long}");
    let more = "task-add: and 1 more open task(s) of 9001-x name the same files\n";
    let fold = "make task-withdraw F=9001 T=T07 WHY=\"folded into T01\"";
    let (ok, l) = (
        !long.contains("open T07") && long.ends_with(more) && long.contains(fold),
        &long,
    );
    assert!(ok, "{l}");
}
