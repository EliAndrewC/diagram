use std::cell::Cell;
use std::path::{Path, PathBuf};

use super::{for_hand_in, said, within, Said};

fn reply() -> l7r_gate_core::Reply {
    l7r_gate_core::Reply {
        stdout: "handed in\n".to_owned(),
        stderr: String::new(),
        code: 0,
    }
}

fn answer(out: &str) -> Said {
    (Some(0), out.to_owned(), String::new())
}

fn failed(code: Option<i32>, err: &str) -> Said {
    (code, String::new(), err.to_owned())
}

#[test]
fn a_git_that_failed_is_asked_again_and_only_git_s_own_no_repository_is_no_clone() {
    assert_eq!(
        within(0.0, &|| answer("/c/.git\n")),
        Ok(Some(PathBuf::from("/c/.git")))
    );
    let none = |err: &str| within(0.0, &|| failed(Some(128), err));
    assert_eq!(
        none("fatal: not a git repository (or any of the parent directories): .git"),
        Ok(None)
    );
    assert_eq!(
        none("fatal: cannot change to '/gone': No such file or directory"),
        Ok(None)
    );
    // 462 T641's red: git's first answer a failure under load - asked again, the clone found, never "no repository"
    let n = Cell::new(0);
    let flaky = || {
        n.set(n.get() + 1);
        if n.get() == 1 {
            failed(Some(128), "fatal: t641: a passing failure")
        } else {
            answer("/c/.git\n")
        }
    };
    assert_eq!(within(5.0, &flaky), Ok(Some(PathBuf::from("/c/.git"))));
    assert_eq!(n.get(), 2);
    // never answering: what it last said, whether it ran (an exit, a signal, no start) or answered nothing
    assert_eq!(
        within(0.0, &|| failed(Some(128), "fatal: odd\n")),
        Err("exit Some(128): fatal: odd".to_owned())
    );
    assert_eq!(
        within(0.0, &|| failed(None, "")),
        Err("exit None: ".to_owned())
    );
    assert_eq!(
        within(0.0, &|| answer(" \n")),
        Err("exit Some(0): ".to_owned())
    );
}

#[test]
fn the_hand_in_is_told_a_git_that_never_answered_and_no_clone_only_where_asked() {
    let cwd = Path::new("/t");
    let mut done = reply();
    assert_eq!(
        said(Ok(Some(PathBuf::from("/c"))), cwd, &mut done, "r", true),
        Some(PathBuf::from("/c"))
    );
    assert_eq!(done, reply());
    assert_eq!(said(Ok(None), cwd, &mut done, "r", false), None);
    assert_eq!(done, reply());
    assert_eq!(said(Ok(None), cwd, &mut done, "r", true), None);
    assert_eq!(done.stderr, "lane: /t is in no git repository\n");
    let mut lost = reply();
    assert_eq!(
        said(
            Err("exit Some(128): x".to_owned()),
            cwd,
            &mut lost,
            "the tier's runner",
            false
        ),
        None
    );
    assert_eq!((lost.code, lost.stdout.as_str()), (0, "handed in\n"));
    assert_eq!(lost.stderr, "lane: git could not say which clone /t is in (exit Some(128): x) - the tier's runner is not started; run make lane-start\n");
}

#[test]
fn a_real_git_names_a_repository_s_clone_and_none_outside_one() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-clone-of");
    l7r_gate_core::ci::fixtures::git(dir.path(), &["init", "-q"]);
    let mut done = reply();
    let common = for_hand_in(dir.path(), &mut done, "r", true).unwrap();
    assert_eq!(common, dir.path().canonicalize().unwrap().join(".git"));
    let nowhere = l7r_gate_core::ci::fixtures::scratch("lane-clone-of-norepo");
    assert_eq!(
        for_hand_in(&nowhere.path().join("gone"), &mut done, "r", true),
        None
    );
    let told = done.stderr.ends_with("gone is in no git repository\n");
    assert!(told, "{done:?}");
}

/// In the develop branch layout (463 T068) a hand-in in the coordinator's tree - a linked worktree, its `.git` a file - starts in the
/// one common directory every tree shares, the answer the layout resolver reads from the files; the main checkout's is the same.
#[test]
fn in_the_new_layout_every_tree_s_clone_is_the_shared_common_directory() {
    let dir = l7r_gate_core::ci::fixtures::repo("clone-of-layout");
    let common = dir.path().join(".git");
    let coordinator = crate::snapshot::tests::layout::coordinated(dir.path(), &common);
    let shared = l7r_shared::layout::common_dir(&coordinator).unwrap();
    assert_eq!(shared, common.canonicalize().unwrap());
    for tree in [coordinator.as_path(), dir.path()] {
        let found = super::of(tree).unwrap().unwrap();
        assert_eq!(found.canonicalize().unwrap(), shared, "{}", tree.display());
    }
}
