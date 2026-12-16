// RED FIRST (477 T613): a run-list brief that took a pool tree and then started no builder in it held that tree with no process
// and no report until the watchdog named it - 485 T147 on b1 at 08:25:58Z 2026-12-16 (its launch refused for 477 T586's builder
// still standing there), the walk passing the task over as in flight. The runner now names the step the dispatch stopped at,
// tries the launch once more, and frees the tree its brief took (`make builder-tree-release`) with a lane line where it still
// cannot - never a tree its task held before the brief, nor a resume's, which holds the task's work. No real `claude` is ever
// started: the program does not exist, and the shell is a stand-in that logs each command and answers the release itself.

use std::path::Path;

use l7r_shared::lane_wake::take_unread;

use super::super::{next, REFUSED};
use super::{moves_named, repo, run_list};
use crate::dispatch::builder::SHELL;
use crate::dispatch::PROGRAM;

// A stand-in shell at `dir` that appends each command to `dir/commands` and runs it, but answers a release itself (exit 0), and
// its path.
fn logging_shell(dir: &Path) -> String {
    let shell = dir.join("shell");
    let log = dir.join("commands");
    l7r_gate_core::write_executable(
        &shell,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$2\" >> '{}'\ncase \"$2\" in make\\ builder-tree-release*) exit 0;; esac\nexec sh -c \"$2\"\n",
            log.display()
        ),
    );
    shell.to_string_lossy().into_owned()
}

// The commands the stand-in shell at `dir` ran.
fn commands(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("commands"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_launch_that_starts_no_builder_is_tried_once_more_then_its_tree_is_released() {
    let (t, common) = repo("t613-launch");
    let tree = t.path().join("b1");
    std::fs::create_dir_all(&tree).unwrap();
    let shell = logging_shell(t.path());
    let env = |k: &str| match k {
        PROGRAM => Some("/no/such/claude".to_owned()),
        SHELL => Some(shell.clone()),
        _ => None,
    };
    run_list(&common, &["485 T147"], "2026-12-14T04:03:20Z");
    let block = format!(
        "printf 'BUILDER-BRIEF 485 T147 KIND=fix JOBS=1 TREE={}\\n'",
        tree.display()
    );
    let made = next(
        &common,
        &env,
        "2026-12-16T08:25:58Z",
        Some(("485 T147".to_owned(), block)),
    );
    let mv = made.last().unwrap();
    assert_eq!(mv["move"], REFUSED);
    // the step named, the launch tried twice
    assert_eq!(mv["step"], "launch", "{mv}");
    assert_eq!(mv["tries"], 2, "{mv}");
    // the tree the brief took released by make builder-tree-release's own command, with its ground
    let ran = commands(t.path());
    let release = ran
        .iter()
        .find(|c| c.starts_with("make builder-tree-release"))
        .unwrap_or_else(|| panic!("no release among {ran:?}"));
    assert!(
        release.starts_with("make builder-tree-release T=T147 F=485 RELEASE_OK="),
        "{release}"
    );
    assert_eq!(mv["released"], tree.to_string_lossy().as_ref(), "{mv}");
    let said = take_unread(&common);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].contains(&format!("the pool tree {} released", tree.display())),
        "{}",
        said[0]
    );
    // a refusal at the brief names its step and releases nothing
    let refusing = "echo 'builder-brief: refused - the memory line'; exit 2".to_owned();
    let made = next(
        &common,
        &env,
        "2026-12-16T08:27:00Z",
        Some(("485 T147".to_owned(), refusing)),
    );
    assert_eq!(made.last().unwrap()["step"], "brief");
    assert_eq!(
        commands(t.path())
            .iter()
            .filter(|c| c.starts_with("make builder-tree-release"))
            .count(),
        1
    );
    assert_eq!(moves_named(&common, REFUSED).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_tree_its_task_held_before_the_brief_is_kept_and_said_so() {
    let (t, common) = repo("t613-held");
    let tree = t.path().join("b6");
    std::fs::create_dir_all(&tree).unwrap();
    let held = l7r_shared::builder_pool::Tree {
        tree: tree.clone(),
        feature: "485".to_owned(),
        tasks: vec!["T147".to_owned()],
        since: "2026-12-16T08:00:00Z".to_owned(),
    };
    l7r_shared::builder_pool::write(&common, &[held]).unwrap();
    let shell = logging_shell(t.path());
    let env = |k: &str| match k {
        PROGRAM => Some("/no/such/claude".to_owned()),
        SHELL => Some(shell.clone()),
        _ => None,
    };
    run_list(&common, &["485 T147"], "2026-12-14T04:03:20Z");
    let block = format!(
        "printf 'BUILDER-BRIEF 485 T147 KIND=fix JOBS=1 TREE={}\\n'",
        tree.display()
    );
    let made = next(
        &common,
        &env,
        "2026-12-16T08:25:58Z",
        Some(("485 T147".to_owned(), block)),
    );
    let mv = made.last().unwrap();
    assert_eq!(mv["step"], "launch");
    assert!(mv.get("released").is_none(), "{mv}");
    assert!(!commands(t.path())
        .iter()
        .any(|c| c.starts_with("make builder-tree-release")));
    let said = take_unread(&common);
    assert!(
        said[0].contains("kept: its task held it before this brief"),
        "{}",
        said[0]
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_resume_s_tree_and_one_held_before_the_brief_are_kept_and_this_brief_s_released() {
    use super::super::launch::kept;
    assert_eq!(
        kept(true, false),
        Some("a resume's tree holds its task's work")
    );
    assert_eq!(
        kept(true, true),
        Some("a resume's tree holds its task's work")
    );
    assert_eq!(
        kept(false, true),
        Some("its task held it before this brief")
    );
    assert_eq!(kept(false, false), None);
}

// A release whose shell does not start is refused with the spawn's own error, the tree left held.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_release_whose_shell_does_not_start_says_why() {
    use super::super::launch::release;
    let (_t, common) = repo("t613-noshell");
    let env = |k: &str| (k == SHELL).then(|| "/no/such/shell".to_owned());
    let why = release(&common, &env, "make builder-tree-release T=T147 F=485").unwrap_err();
    assert!(!why.is_empty());
}
