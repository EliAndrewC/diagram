//! 462 T647: a git start whose tries are spent (`l7r_shared::spawn`) is never read as an empty answer where that answer steers a
//! write - a tree's held paths, the pre-warm's "nothing moved", a branch's tip.

use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{ExitStatus, Output};

use super::super::base::tip_of;
use super::super::{differs, held_of, moved_none};

/// A start that failed as T638's shim makes it fail.
fn unstarted() -> io::Result<Output> {
    Err(io::Error::from_raw_os_error(14))
}

/// A run that exited `code` having printed `out`.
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
