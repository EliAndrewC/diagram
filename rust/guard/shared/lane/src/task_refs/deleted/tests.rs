// `deleted`'s own tests: what its git asks say where the repository cannot answer them.

use std::path::Path;

use l7r_base::tempdir::TempDir;

// A git that did not start is said with its command and the repository, never read as a run.
#[test]
fn a_git_that_did_not_start_is_said() {
    let ran = Err(std::io::Error::other("no git"));
    let err = super::started(ran, Path::new("/x"), &["update-ref"]).unwrap_err();
    assert_eq!(err, "git update-ref did not start in /x (no git)");
}

// What the real git answers of a ref that is not there: the repository in memory has no bare form.
mod e2e {
    use super::TempDir;

    // A bare repository has no `.git` for the pool's holds to be read beside: no tree is read as holding the branch, and the delete goes
    // to git, which keeps a ref that is not there.
    #[test]
    fn a_bare_repository_holds_no_task_and_its_missing_branch_is_not_deleted() {
        let tmp = TempDir::new("task-refs-delete-bare");
        let ran = std::process::Command::new("git")
            .arg("-C")
            .arg(tmp.path())
            .args(["init", "-q", "--bare"])
            .output()
            .unwrap();
        assert!(ran.status.success());
        assert!(!super::super::held(tmp.path(), "refs/heads/task/463-T6"));
        let gone = super::super::delete(tmp.path(), "refs/heads/task/463-T6", &"d".repeat(40));
        assert_eq!(gone, Ok(false));
    }
}
