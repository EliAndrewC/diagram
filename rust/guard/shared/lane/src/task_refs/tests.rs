// `task_refs`' own tests (463 T148): a branch's name and its inverse, and the one read over both prefixes.
// GUARD_EDIT_OK: feature 463 T148 - the hand-in refs read in one place (step 9, unit B2a)

use std::path::Path;

use crate::task_refs::commits;
use crate::task_refs::names;
use crate::task_refs::read;
use crate::task_refs::read_of;
use crate::task_refs::TaskRef;
use crate::task_refs::TASK_BRANCHES;
use l7r_base::names::branch_of;
use l7r_base::names::DONE_REFS;
use l7r_base::tempdir::TempDir;

fn git(root: &Path, args: &[&str]) -> String {
    let ran = l7r_base::spawn::output(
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

// The names a branch reads back as, from the name `branch_of` gives it.
fn back(feature: &str, tasks: &[&str]) -> Vec<String> {
    names(&format!("refs/heads/{}", branch_of(feature, tasks)))
}

// 463 T148: `branch_of` and its inverse round-trip one task, several, another feature's, and a set led by another feature's.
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

// A done ref stands for its one name; a ref under neither prefix, and a malformed branch, for none.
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

// 463 T148: `read` on a scratch repository with a done ref and a two-task branch lists three names, each with its ref's full name
// and commit, in one read; `commits` gives the two commits alone; a ref under neither prefix is not read.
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

// 462 T650's rule: a git that did not start is said, never read as none; a git that ran and failed (no repository) is said too.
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

// 463 T161: a task branch a worktree's HEAD names - a held tree's handout branch at its base, before any hand-in - is passed over,
// whichever tree asks; detached (the hand-in, T158), it is read again. A done ref is never checked out, so is always read.
#[test]
fn read_passes_over_a_task_branch_a_worktree_stands_on() {
    let tmp = TempDir::new("task-refs-checked-out");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let a = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["update-ref", &format!("{DONE_REFS}451-T5"), &a]);
    git(&clone, &["branch", &branch_of("463", &["T7"]), &a]);
    let tree = tmp.join("b1");
    let at = tree.to_str().unwrap();
    let six = branch_of("463", &["T6"]);
    git(&clone, &["worktree", "add", "-q", "-b", &six, at, &a]);
    let read_names =
        |dir: &Path| -> Vec<String> { read(dir).unwrap().into_iter().map(|r| r.name).collect() };
    // the clone, the held tree and the git common directory each read the branch the tree stands on as none
    for dir in [clone.clone(), tree.clone(), clone.join(".git")] {
        assert_eq!(read_names(&dir), ["463-T7", "451-T5"], "{}", dir.display());
    }
    // the clone's own HEAD on a task branch is passed over as well
    git(&clone, &["checkout", "-q", &branch_of("463", &["T7"])]);
    assert_eq!(read_names(&clone), ["451-T5"]);
    git(&clone, &["checkout", "-q", "main"]);
    // detached, the tree's branch is a hand-in again
    git(&tree, &["checkout", "-q", "--detach"]);
    assert_eq!(read_names(&clone), ["463-T6", "463-T7", "451-T5"]);
}

// 489 T06 (plan D10 (b)): a task branch or done ref naming a moved task's old reference reads as the task it moved to, by the
// map under the repository read (`features::moved`), so the carry, the lane's wake and `builder-done` find the moved task; an
// unmoved task reads as written.
#[test]
fn a_ref_naming_a_moved_task_reads_as_its_new_reference() {
    let tmp = TempDir::new("task-refs-moved");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(clone.join("specs")).unwrap();
    std::fs::write(
        clone.join(l7r_records::features::moved::MAP),
        "477 T5\t489 T7\t2026-12-17\n",
    )
    .unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let a = git(&clone, &["rev-parse", "HEAD"]);
    git(&clone, &["update-ref", &format!("{DONE_REFS}477-T5"), &a]);
    git(&clone, &["branch", &branch_of("477", &["T5", "T6"]), &a]);
    let names: Vec<String> = read(&clone).unwrap().into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["489-T7", "477-T6", "489-T7"]);
}

// 497 T25: the delete asks again at once before it - a task branch a worktree stands on now is kept, and one a builder's tree of the
// pool holds a task of (by its feature's number, another feature's `489:T80` too) is kept though its tree stands detached; a free
// branch, a done ref, are deleted only at the commit asked; a repository git cannot read is said, nothing deleted.
#[test]
fn delete_keeps_a_task_branch_stood_on_or_held_and_deletes_a_free_one_at_its_commit() {
    use crate::task_refs::delete;
    let tmp = TempDir::new("task-refs-delete");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let a = git(&clone, &["rev-parse", "HEAD"]);
    let six = format!("refs/heads/{}", branch_of("463", &["T6"]));
    let tree = tmp.join("b1");
    let at = tree.to_str().unwrap();
    git(
        &clone,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch_of("463", &["T6"]),
            at,
            &a,
        ],
    );
    let stands = |r: &str| {
        let o = std::process::Command::new("git")
            .arg("-C")
            .arg(&clone)
            .args(["rev-parse", "-q", "--verify", r])
            .output()
            .unwrap();
        o.status.success()
    };
    // stood on now: kept, whichever tree asks
    assert!(!delete(&tree, &six, &a).unwrap());
    assert!(stands(&six));
    // held by the pool, its tree detached: kept
    git(&tree, &["checkout", "-q", "--detach"]);
    let pool = |held: &str| {
        let text = format!(
            r#"{{"trees": [{{"tree": "{at}", "feature": "463-x", "tasks": [{held}], "since": ""}}, {{"tree": "/l", "feature": "", "tasks": ["lane"], "since": ""}}]}}"#
        );
        std::fs::write(clone.join(".git").join(l7r_base::builder_pool::FILE), text).unwrap();
    };
    pool(r#""T6""#);
    assert!(!delete(&clone, &six, &a).unwrap());
    assert!(stands(&six));
    // a repair spanning features holds another's task by its own feature
    let eighty = format!("refs/heads/{}", branch_of("489", &["T80"]));
    git(&clone, &["update-ref", &eighty, &a]);
    pool(r#""T9", "489:T80""#);
    assert!(!delete(&clone, &eighty, &a).unwrap());
    // freed: deleted only at the commit asked
    pool("");
    assert!(!delete(&clone, &six, &"d".repeat(40)).unwrap());
    assert!(stands(&six));
    assert!(delete(&clone, &six, &a).unwrap());
    assert!(!stands(&six));
    // a done ref is never a tree's branch: deleted, the pool's holds not asked
    let done = format!("{DONE_REFS}463-T6");
    git(&clone, &["update-ref", &done, &a]);
    pool(r#""T6""#);
    assert!(delete(&clone, &done, &a).unwrap());
    // no repository: said, nothing deleted
    let none = TempDir::new("task-refs-delete-none");
    let err = delete(&none, &six, &a).unwrap_err();
    assert!(err.contains("could not be read"), "{err}");
}
