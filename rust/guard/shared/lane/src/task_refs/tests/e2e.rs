// The branch a linked worktree stands on, asked of the real git: `for-each-ref`'s `%(worktreepath)` and the refusal to delete such a
// branch are git's own answers about its worktrees' files, which the repository in memory (`testkit::git`) does not give.

use std::path::Path;

use super::git;
use crate::task_refs::read;
use l7r_base::names::{branch_of, DONE_REFS};
use l7r_base::tempdir::TempDir;

fn init(clone: &Path) {
    let mut cmd = std::process::Command::new("git");
    cmd.args(["init", "-q", "-b", "main"]).arg(clone);
    assert!(l7r_base::spawn::output(&mut cmd).unwrap().status.success());
}

// A task branch a worktree's HEAD names, as a held tree's is before any hand-in, is passed over, whichever tree asks; once the
// tree is detached, as the hand-in leaves it, the branch is read again. A done ref is never checked out, so is always read.
#[test]
fn read_passes_over_a_task_branch_a_worktree_stands_on() {
    let tmp = TempDir::new("task-refs-checked-out");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    init(&clone);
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

// The delete asks again just before it: a task branch a worktree stands on now is kept, and so is one that names a task a
// builder's tree of the pool holds (by its feature's number, another feature's `489:T80` too), though that tree stands detached.
// A free branch and a done ref are deleted only at the commit asked; a repository git cannot read is said, nothing deleted.
#[test]
fn delete_keeps_a_task_branch_stood_on_or_held_and_deletes_a_free_one_at_its_commit() {
    use crate::task_refs::delete;
    let tmp = TempDir::new("task-refs-delete");
    let clone = tmp.join("clone");
    std::fs::create_dir_all(&clone).unwrap();
    init(&clone);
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
