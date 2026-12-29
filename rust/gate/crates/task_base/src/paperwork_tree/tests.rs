// A paperwork dispatch's own tree: made off `staging`'s tip under `.worktrees/`, marked, listed, and dropped only where it holds nothing
// `staging` lacks (or with a reason); refused outside the develop branch layout, with no `staging`, for a bad name and where it stands
// already.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, held_repo, put};
use karo_os::tempdir::TempDir;

use super::{of, run, Paperwork, MARK};

const NOW: &str = "2026-12-17T00:00:00Z";

// A repository in the develop branch layout - its registry naming the main checkout as the coordinator's tree - with `staging` at
// its first commit and `.worktrees/` ignored.
fn world(tag: &str) -> TempDir {
    let dir = held_repo(tag);
    put(&dir, ".git/info/exclude", ".worktrees/\n");
    let entry = karo_text::builder_pool::Tree {
        tree: dir.to_path_buf(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&dir.join(".git"), &[entry]).unwrap();
    git(&dir, &["update-ref", "refs/heads/staging", "HEAD"]);
    dir
}

fn ask(cwd: &Path, args: &[&str]) -> karo_gate_core::Reply {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    run(&args, cwd, NOW)
}

fn paper(dir: &Path, name: &str) -> PathBuf {
    dir.join(".worktrees").join(format!("paperwork-{name}"))
}

// Asserts WHO_MAY_WRITE_WHERE.paperwork_own_tree.
#[test]
fn a_tree_is_made_at_staging_s_tip_marked_and_listed() {
    let dir = world("paperwork-made");
    let tip = git(&dir, &["rev-parse", "staging"]);
    // the coordinator's HEAD moves on; the tree stands at staging's tip all the same
    commit(&dir, "specs/x.md", "coordinator's\n");
    let said = ask(&dir, &["make", "spec-cycle-481"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tree = paper(&dir, "spec-cycle-481");
    assert_eq!(said.stdout.trim(), tree.to_string_lossy());
    assert!(
        said.stderr
            .contains("make paperwork-tree-drop FOR=spec-cycle-481"),
        "{}",
        said.stderr
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), tip);
    assert_eq!(
        of(&tree),
        Some(Paperwork {
            dispatch: "spec-cycle-481".to_owned(),
            since: NOW.to_owned()
        })
    );
    // one tree a dispatch
    let again = ask(&dir, &["make", "spec-cycle-481"]);
    assert_eq!(again.code, 2);
    assert!(again.stderr.contains("stands already"), "{}", again.stderr);
    // listed from any tree of the repository, the tree itself too
    let listed = ask(&tree, &["list"]);
    assert!(
        listed
            .stdout
            .starts_with(&format!("spec-cycle-481\t{}\tsince {NOW}", tree.display())),
        "{}",
        listed.stdout
    );
}

// Asserts WHO_MAY_WRITE_WHERE.paperwork_own_tree.
#[test]
fn a_tree_with_no_mark_or_a_mark_that_does_not_read_is_no_paperwork_tree() {
    let dir = world("paperwork-unmarked");
    assert_eq!(of(&dir), None);
    git(
        &dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &paper(&dir, "by-hand").to_string_lossy(),
        ],
    );
    assert_eq!(of(&paper(&dir, "by-hand")), None);
    // a hand tree is listed as none and dropped as none
    assert_eq!(ask(&dir, &["list"]).stdout, "paperwork-tree: none\n");
    let said = ask(&dir, &["drop", "by-hand"]);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr
            .contains("is no paperwork tree made for by-hand"),
        "{}",
        said.stderr
    );
    put(
        &karo_text::layout::own_git_dir(&paper(&dir, "by-hand")),
        MARK,
        "not json",
    );
    assert_eq!(of(&paper(&dir, "by-hand")), None);
}

// Asserts WHO_MAY_WRITE_WHERE.paperwork_own_tree.
#[test]
fn a_clean_tree_drops_and_one_holding_unfiled_work_is_refused_but_for_a_reason() {
    let dir = world("paperwork-drop");
    ask(&dir, &["make", "a"]);
    let tree = paper(&dir, "a");
    // an uncommitted path
    put(&tree, "specs/y.md", "draft\n");
    let said = ask(&dir, &["drop", "a"]);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("1 uncommitted path(s)"),
        "{}",
        said.stderr
    );
    // a commit staging lacks
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "a draft"]);
    let said = ask(&dir, &["drop", "a"]);
    assert!(
        said.stderr.contains("1 commit(s) staging lacks"),
        "{}",
        said.stderr
    );
    // filed: staging holds it; a held filing's kept ref still refuses
    git(
        &dir,
        &[
            "update-ref",
            "refs/heads/staging",
            &git(&tree, &["rev-parse", "HEAD"]),
        ],
    );
    git(&tree, &["update-ref", super::KEPT, "HEAD"]);
    let said = ask(&dir, &["drop", "a"]);
    assert!(
        said.stderr.contains("a held filing's kept ref"),
        "{}",
        said.stderr
    );
    // a reason under the shared floor is none, one word or two short ones
    for short in [&["because"][..], &["go", "on"]] {
        let said = ask(&dir, &[&["drop", "a"], short].concat());
        assert_eq!(said.code, 2);
        assert!(said
            .stderr
            .contains("REASON=\"<two words and eight characters or more>\""));
        assert!(tree.exists());
    }
    let said = ask(&dir, &["drop", "a", "kept", "ref", "abandoned"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("dropped (REASON: kept ref abandoned)"),
        "{}",
        said.stdout
    );
    assert!(!tree.exists());
    // a clean tree drops with no reason
    ask(&dir, &["make", "b"]);
    let said = ask(&dir, &["drop", "b"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        said.stdout,
        format!("paperwork-tree: {} dropped\n", paper(&dir, "b").display())
    );
    assert_eq!(ask(&dir, &["list"]).stdout, "paperwork-tree: none\n");
}

#[test]
fn refused_off_the_layout_with_no_staging_a_bad_name_or_no_verb() {
    let dir = held_repo("paperwork-clone-shape");
    let said = ask(&dir, &["make", "a"]);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("not the develop branch layout"),
        "{}",
        said.stderr
    );
    let none = karo_gate_core::ci::fixtures::scratch("paperwork-no-repo");
    assert!(ask(&none, &["list"]).stderr.contains("is in no repository"));
    let dir = world("paperwork-refusals");
    for bad in ["", "../x", "a/b", "-x", ".x", "a b"] {
        let said = ask(&dir, &["make", bad]);
        assert_eq!(said.code, 2, "{bad}");
        assert!(
            said.stderr.contains("is not one path segment"),
            "{}",
            said.stderr
        );
    }
    assert!(ask(&dir, &["what"])
        .stderr
        .contains("usage: karo-gate paperwork-tree"));
    git(&dir, &["update-ref", "-d", "refs/heads/staging"]);
    let said = ask(&dir, &["make", "a"]);
    assert!(
        said.stderr.contains("staging does not exist"),
        "{}",
        said.stderr
    );
}

#[test]
fn a_git_that_fails_is_said_with_its_own_words() {
    let dir = world("paperwork-git-fails");
    // `.worktrees` a file: git cannot make the tree under it
    std::fs::write(dir.join(".worktrees"), "").unwrap();
    let said = ask(&dir, &["make", "a"]);
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(
        said.stderr.starts_with("paperwork-tree: git worktree add"),
        "{}",
        said.stderr
    );
}

// A git that does not start is said as that, the tree kept; a mark that cannot be written is said with its path.
#[test]
fn a_git_that_does_not_start_and_a_mark_that_cannot_be_written_are_said() {
    let dir = world("paperwork-no-git");
    ask(&dir, &["make", "a"]);
    let said = crate::with_git("/nonexistent/karo-no-git", || ask(&dir, &["drop", "a"]));
    assert_eq!(said.code, 1, "{}", said.stderr);
    assert!(
        said.stderr.contains("git status --porcelain did not start"),
        "{}",
        said.stderr
    );
    assert!(paper(&dir, "a").exists());
    // a plain directory has no git directory of its own to hold the mark
    let plain = karo_gate_core::ci::fixtures::scratch("paperwork-plain");
    let why = super::mark(&plain, "a", NOW).unwrap_err();
    assert!(why.contains(MARK), "{why}");
}

// An entry of the common directory's `worktrees/` with no `gitdir` (a tree half made or half removed) is passed over.
#[test]
fn a_worktree_entry_with_no_gitdir_is_passed_over_in_the_list() {
    let dir = world("paperwork-stray");
    ask(&dir, &["make", "a"]);
    std::fs::create_dir_all(dir.join(".git/worktrees/stray")).unwrap();
    let listed = ask(&dir, &["list"]);
    assert!(listed.stdout.starts_with("a\t"), "{}", listed.stdout);
    assert_eq!(listed.stdout.lines().count(), 1, "{}", listed.stdout);
}

// The binary's door: the time is the clock's.
#[test]
fn the_cli_stamps_the_clock_s_time() {
    let dir = world("paperwork-cli");
    let said = super::cli(&["make".to_owned(), "c".to_owned()], &dir);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(of(&paper(&dir, "c")).unwrap().since.starts_with("20"));
    let said = super::cli(&["list".to_owned()], &dir);
    assert!(said.stdout.starts_with("c\t"), "{}", said.stdout);
}
