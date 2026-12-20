// 462 T647: a git start whose tries are spent (`l7r_base::spawn`) is never read as an empty answer where that answer steers a
// write - a tree's held paths, the pre-warm's "nothing moved", a branch's tip.

use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{ExitStatus, Output};

use super::super::base::tip_of;
use super::super::prewarm::moved_none;
use super::super::{differs, held_of};

// A start that failed as T638's shim makes it fail.
fn unstarted() -> io::Result<Output> {
    Err(io::Error::from_raw_os_error(14))
}

// A run that exited `code` having printed `out`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the io::Result a git start returns, the type every reader under test takes"
)]
fn ran(code: i32, out: &str) -> io::Result<Output> {
    Ok(Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.as_bytes().to_vec(),
        stderr: Vec::new(),
    })
}

#[test]
fn a_status_that_did_not_start_holds_the_tree_and_says_why() {
    // RED FIRST (observed 2026-12-02): under the shim failing every `--no-renames` start, the old handout checked the parked tree
    // out over its work - the pin test's `was free and held by` line never came
    let held = held_of(unstarted(), &|_| false);
    assert_eq!(
        held,
        ["(git status did not start: Bad address (os error 14) - its paths unread, so the tree is held)"]
    );
    // a status that ran: its paths, those `differs` keeps
    let ran = held_of(ran(0, " M a.py\0?? b.py\0"), &|p| p == "b.py");
    assert_eq!(ran, ["b.py"]);
}

#[test]
fn a_path_whose_blob_could_not_be_read_differs() {
    assert!(differs(&unstarted(), &unstarted()));
    assert!(differs(&ran(0, "abc\n"), &unstarted()));
    assert!(!differs(&ran(0, "abc\n"), &ran(0, "abc")));
    assert!(differs(&ran(0, "abc"), &ran(1, "")));
}

#[test]
fn a_diff_that_did_not_start_says_nothing_moved_is_not_so() {
    assert!(!moved_none(&unstarted()));
    assert!(moved_none(&ran(0, "\n")));
    assert!(!moved_none(&ran(0, "rust/Cargo.toml\n")));
}

#[test]
fn a_branch_tip_git_could_not_read_is_said_never_read_as_missing() {
    let clone = Path::new("/c");
    assert_eq!(
        tip_of(unstarted(), "refs/heads/staging", clone, ""),
        Err("builder-tree: refused - no tree handed out: refs/heads/staging could not be read in /c: git did not start (Bad address (os error 14)) - run it again\n".to_owned())
    );
    assert_eq!(
        tip_of(ran(0, "abc\n"), "refs/heads/staging", clone, ""),
        Ok("abc".to_owned())
    );
    assert_eq!(
        tip_of(ran(1, ""), "refs/heads/develop", clone, "start-base is develop and "),
        Err("builder-tree: refused - no tree handed out: start-base is develop and refs/heads/develop does not exist in /c - make tiers-init makes it\n".to_owned())
    );
}

#[test]
fn unmerged_paths_git_could_not_read_refuse_never_read_as_resolved() {
    use super::super::keep::{kept_of, unmerged_of};
    // RED FIRST: the old read took a git that did not start as no path unmerged, so a resolve door that exited 0 over a conflict it
    // left reported the conflict resolved (462 T650)
    let unread = unmerged_of(unstarted());
    assert_eq!(
        unread,
        Err("\n  its unmerged paths could not be read: git did not start (Bad address (os error 14)) - run it again".to_owned())
    );
    assert_eq!(kept_of(0, "", unread.clone()), unread);
    assert_eq!(kept_of(3, "", unread.clone()), unread);
    // a read that ran: its paths, and the door's word held to them
    assert_eq!(
        unmerged_of(ran(0, "a.md\nb.sh\n")),
        Ok(vec!["a.md".to_owned(), "b.sh".to_owned()])
    );
    assert_eq!(kept_of(0, "", Ok(Vec::new())), Ok(Vec::new()));
    assert_eq!(
        kept_of(3, "", Ok(vec!["b.sh".to_owned()])),
        Ok(vec!["b.sh".to_owned()])
    );
    assert_eq!(
        kept_of(0, "it said\n", Ok(vec!["b.sh".to_owned()])),
        Err(
            "\n  its conflict's rules could not be asked (land --keep resolve): it said".to_owned()
        )
    );
}

#[test]
fn a_worktree_list_git_could_not_read_refuses_the_adopt_never_reads_as_no_worktree() {
    use super::super::standing::{builder_tree_of, listed_of};
    // RED FIRST: the old read took a git that did not start as no worktree listed, so an adopt of a real builder's tree was refused as
    // "not a builder's worktree" (462 T649)
    assert_eq!(
        listed_of(unstarted(), Path::new("/c")),
        Err("builder-tree-adopt: refused - the worktrees of /c could not be listed: git did not start (Bad address (os error 14)) - run it again\n".to_owned())
    );
    assert_eq!(
        listed_of(ran(0, "worktree /c/t\n"), Path::new("/c")),
        Ok("worktree /c/t".to_owned())
    );
    // the adopt's own read of it: the listing's refusal stands as the adopt's, never "not a builder's worktree"
    let why = "builder-tree-adopt: refused - the worktrees of /c could not be listed\n".to_owned();
    assert_eq!(
        builder_tree_of(Err(why.clone()), "/c/t", &[], Path::new("/c")),
        Err(why)
    );
}

#[test]
fn a_config_setting_git_could_not_read_is_left_never_rewritten() {
    use super::super::large::owed;
    // RED FIRST: the old read took a git that did not start as the setting unset, so it wrote it again under the same load (462 T649);
    // now it is left to the next handout, as a failed write is
    assert!(!owed(unstarted(), "true"));
    assert!(!owed(ran(0, "true\n"), "true"));
    assert!(owed(ran(1, ""), "true"));
    assert!(owed(ran(0, "false\n"), "true"));
}

#[test]
fn a_git_directory_git_could_not_start_to_name_is_said_never_guessed() {
    // 475 T06: the crate's git given as a program that cannot start ([`l7r_gate_task_base::with_git`])
    let dir = l7r_base::tempdir::TempDir::new("gate-task-no-git");
    let named = l7r_gate_task_base::with_git(dir.path().join("no-such-git"), || {
        super::super::tree_git_dir(dir.path())
    });
    let why = named.unwrap_err();
    assert!(
        why.starts_with(&format!(
            "git did not start to name {}'s git directory: ",
            dir.path().display()
        )),
        "{why}"
    );
    // outside a repository git starts and says so: its own words, never a guessed directory
    let outside = super::super::tree_git_dir(dir.path()).unwrap_err();
    assert!(outside.starts_with("git could not name "), "{outside}");
}
