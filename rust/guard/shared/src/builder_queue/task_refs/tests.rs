//! `task_refs`' own tests (463 T148): a branch's name and its inverse, and the one read over both prefixes.
// GUARD_EDIT_OK: feature 463 T148 - the hand-in refs read in one place (step 9, unit B2a)

use std::path::Path;

use super::{branch_of, commits, names, read, read_of, TaskRef, TASK_BRANCHES};
use crate::builder_queue::DONE_REFS;
use crate::tempdir::TempDir;

fn git(root: &Path, args: &[&str]) -> String {
    let ran = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args),
    )
    .unwrap();
    assert!(ran.status.success(), "{args:?}");
    String::from_utf8(ran.stdout).unwrap().trim().to_owned()
}

/// The names a branch reads back as, from the name `branch_of` gives it.
fn back(feature: &str, tasks: &[&str]) -> Vec<String> {
    names(&format!("refs/heads/{}", branch_of(feature, tasks)))
}

/// 463 T148: `branch_of` and its inverse round-trip one task, several, another feature's, and a set led by another feature's.
#[test]
fn branch_of_and_names_round_trip() {
    assert_eq!(branch_of("463", &["T148"]), "task/463-T148");
    assert_eq!(back("463", &["T148"]), ["463-T148"]);
    assert_eq!(branch_of("463", &["T148", "T149"]), "task/463-T148+T149");
    assert_eq!(back("463", &["T148", "T149"]), ["463-T148", "463-T149"]);
    assert_eq!(
        branch_of("462", &["T621", "464:T82", "T622"]),
        "task/462-T621+464-T82+T622"
    );
    assert_eq!(
        back("462", &["T621", "464:T82", "T622"]),
        ["462-T621", "464-T82", "462-T622"]
    );
    // another feature's task first: the bare tasks after it stay the hand-in's feature's, named whole
    assert_eq!(
        branch_of("462", &["464:T82", "T621"]),
        "task/464-T82+462-T621"
    );
    assert_eq!(back("462", &["464:T82", "T621"]), ["464-T82", "462-T621"]);
    assert_eq!(back("main", &["r164"]), ["main-r164"]);
    // no task: a name that stands for none
    assert_eq!(branch_of("463", &[]), "task/463-");
    assert!(back("463", &[]).is_empty());
}

/// A done ref stands for its one name; a ref under neither prefix, and a malformed branch, for none.
#[test]
fn names_of_a_done_ref_and_of_no_hand_in_ref() {
    assert_eq!(names(&format!("{DONE_REFS}451-T5")), ["451-T5"]);
    assert!(names("refs/heads/main").is_empty());
    assert!(names(&format!("{TASK_BRANCHES}T5")).is_empty());
    assert!(names(&format!("{TASK_BRANCHES}-T5")).is_empty());
    assert!(names(&format!("{TASK_BRANCHES}451-")).is_empty());
    assert!(names(TASK_BRANCHES).is_empty());
    assert_eq!(
        names(&format!("{TASK_BRANCHES}451-T5++T6")),
        ["451-T5", "451-T6"]
    );
}

/// 463 T148: `read` on a scratch repository with a done ref and a two-task branch lists three names, each with its ref's full name
/// and commit, in one read; `commits` gives the two commits alone; a ref under neither prefix is not read.
#[test]
fn read_lists_a_done_ref_and_a_two_task_branch_as_three_names() {
    let tmp = TempDir::new("task-refs-read");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let a = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "b"]);
    let b = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["update-ref", &format!("{DONE_REFS}451-T5"), &a]);
    git(
        &clone,
        &["branch", &branch_of("463", &["T148", "T149"]), &b],
    );
    git(&clone, &["branch", "other", &b]);
    let got = read(&clone).unwrap();
    let entry = |refname: &str, commit: &str, name: &str| TaskRef {
        refname: refname.to_owned(),
        commit: commit.to_owned(),
        name: name.to_owned(),
    };
    let branch = format!("{TASK_BRANCHES}463-T148+T149");
    assert_eq!(
        got,
        // git's order, by the full name: `refs/heads/` before `refs/l7r/`
        [
            entry(&branch, &b, "463-T148"),
            entry(&branch, &b, "463-T149"),
            entry(&format!("{DONE_REFS}451-T5"), &a, "451-T5"),
        ]
    );
    let mut want = vec![a, b];
    want.sort();
    assert_eq!(
        commits(&clone).unwrap().into_iter().collect::<Vec<_>>(),
        want
    );
}

/// 462 T650's rule: a git that did not start is said, never read as none; a git that ran and failed (no repository) is said too.
#[test]
fn a_git_that_did_not_start_or_failed_is_said_never_read_as_none() {
    let err = read_of(Err(std::io::Error::other("no git")), Path::new("/x")).unwrap_err();
    let said = err.contains("git did not start (no git)") && err.contains("/x");
    assert!(said, "{err}");
    let tmp = TempDir::new("task-refs-none");
    let err = read(&tmp).unwrap_err();
    assert!(err.contains("git failed"), "{err}");
    assert!(commits(&tmp).is_err());
}
