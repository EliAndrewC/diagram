//! Spec-kit's own scripts in a linked worktree (463 T173, step 10's unit D10): the behavior `.specify/extensions.yml`'s
//! `before_specify` note says they keep under `/diagram/.worktrees/<name>`, run on the real scripts in a scratch repository
//! with one linked worktree. A worktree's `.git` is a file, not a directory: `common.sh`'s `has_git` takes it,
//! `get_repo_root` names the worktree's own top (by its `.specify`), never the checkout's, `SPECIFY_FEATURE` outranks the
//! branch the worktree carries, and `create-new-feature.sh --dry-run` numbers from the worktree's own `specs/` and makes
//! no branch.
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_shared::tempdir::TempDir;

const SCRIPTS: [&str; 2] = [
    ".specify/scripts/bash/common.sh",
    ".specify/extensions/git/scripts/bash/create-new-feature.sh",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..")
}

/// `prog args` in `dir`, no git or spec-kit setting of the caller's leaking in: (success, stdout).
fn run(dir: &Path, prog: &str, args: &[&str], feature: Option<&str>) -> (bool, String) {
    let mut c = Command::new(prog);
    c.args(args).current_dir(dir);
    for v in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "SPECIFY_FEATURE",
        "SPECIFY_FEATURE_DIRECTORY",
    ] {
        c.env_remove(v);
    }
    if let Some(f) = feature {
        c.env("SPECIFY_FEATURE", f);
    }
    let o = c.output().unwrap();
    (
        o.status.success(),
        String::from_utf8_lossy(&o.stdout).trim().to_owned(),
    )
}

fn git(dir: &Path, args: &[&str]) -> String {
    let mut all = vec![
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "init.defaultBranch=main",
    ];
    all.extend_from_slice(args);
    let (ok, out) = run(dir, "git", &all, None);
    assert!(ok, "git {args:?}");
    out
}

/// A checkout holding the real scripts and `specs/007-old`, and its linked worktree on `task/463-T1` holding
/// `specs/009-new` besides: (the scratch, the checkout, the worktree).
fn layout() -> (TempDir, PathBuf, PathBuf) {
    let d = TempDir::new("author-speckit-worktree");
    let root = d.path().canonicalize().unwrap();
    let (main, wt) = (root.join("main"), root.join("wt"));
    for s in SCRIPTS {
        let to = main.join(s);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(repo().join(s), &to).unwrap();
    }
    std::fs::create_dir_all(main.join("specs/007-old")).unwrap();
    std::fs::write(main.join("specs/007-old/spec.md"), "").unwrap();
    git(&main, &["init", "-q"]);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-qm", "init"]);
    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "task/463-T1",
            wt.to_str().unwrap(),
        ],
    );
    std::fs::create_dir_all(wt.join("specs/009-new")).unwrap();
    (d, main, wt)
}

#[test]
fn common_sh_in_a_worktree_names_the_worktree_and_takes_its_git_file() {
    let (_d, _main, wt) = layout();
    // a linked worktree's .git is a file
    assert!(wt.join(".git").is_file());
    let common = |call: &str, feature| {
        run(
            &wt,
            "bash",
            &[
                "-c",
                &format!("source .specify/scripts/bash/common.sh && {call}"),
            ],
            feature,
        )
    };
    assert_eq!(
        common("get_repo_root", None),
        (true, wt.to_string_lossy().into_owned())
    );
    // the worktree's .git file counts as git
    assert!(common("has_git", None).0);
    assert_eq!(
        common("get_current_branch", None),
        (true, "task/463-T1".to_owned())
    );
    assert_eq!(
        common("get_current_branch", Some("463-develop-branch-layout")),
        (true, "463-develop-branch-layout".to_owned())
    );
}

#[test]
fn create_new_feature_dry_run_in_a_worktree_numbers_from_its_specs_and_makes_no_branch() {
    let (_d, main, wt) = layout();
    let before = git(&main, &["branch", "--list"]);
    let (ok, out) = run(
        &wt,
        "bash",
        &[
            SCRIPTS[1],
            "--json",
            "--dry-run",
            "--short-name",
            "foo bar",
            "foo bar",
        ],
        None,
    );
    assert!(ok);
    assert_eq!(
        out,
        r#"{"BRANCH_NAME":"010-foo-bar","FEATURE_NUM":"010","DRY_RUN":true}"#
    );
    // a dry run makes no branch
    assert_eq!(git(&main, &["branch", "--list"]), before);
}
