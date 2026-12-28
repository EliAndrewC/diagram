// The staging by `git status`'s paths, against real git: what it stages is what `git add -A` stages.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_os::tempdir::TempDir;

use super::super::{all, all_on, work, PATHS};

fn repo(tag: &str) -> TempDir {
    let t = TempDir::new(tag);
    git(&t, &["init", "-q", "-b", "main"]);
    git(&t, &["config", "user.email", "t@t"]);
    git(&t, &["config", "user.name", "t"]);
    for rel in [
        "kept.md",
        "edited.md",
        "gone.md",
        "staged-gone.md",
        "d/x.md",
    ] {
        put(&t, rel, "a\n");
    }
    put(&t, ".gitignore", "*.log\n");
    git(&t, &["add", "-A"]);
    git(&t, &["commit", "-qm", "base"]);
    t
}

// The index at `from` copied to `to`, its time kept: git reads a file again where the index is no newer than it, so a copy with a time of
// its own would hide an edit of the same size made in the clock tick the index was written in.
fn index_copied(from: &Path, to: &Path) {
    std::fs::copy(from, to).unwrap();
    let at = std::fs::metadata(from).unwrap().modified().unwrap();
    let file = std::fs::File::options().write(true).open(to).unwrap();
    file.set_modified(at).unwrap();
}

// Every kind of change at once, a deletion staged before among them (a path neither side holds, which `git add` refuses by name), a new
// directory, and a name git would read as a pattern: the tree staged is `git add -A`'s own.
#[test]
fn what_is_staged_is_what_add_all_stages() {
    let t = repo("staging-all");
    put(&t, "edited.md", "b\n");
    std::fs::remove_file(t.join("gone.md")).unwrap();
    git(&t, &["rm", "-q", "staged-gone.md"]);
    put(&t, "d/new/deep/y.md", "y\n");
    put(&t, ":(glob)*", "odd\n");
    put(&t, "half.md", "1\n");
    git(&t, &["add", "--", "half.md"]);
    put(&t, "half.md", "2\n");
    put(&t, "left.log", "ignored\n");
    let index = t.join(".git/other-index");
    index_copied(&t.join(".git/index"), &index);
    let own = git(&t, &["write-tree"]);
    all_on(&t, Some(&index)).unwrap();
    assert_eq!(git(&t, &["write-tree"]), own, "the tree's own index stands");
    all(&t).unwrap();
    let tree = git(&t, &["write-tree"]);
    assert_eq!(
        git(&t, &["status", "--porcelain", "--", "."])
            .matches("??")
            .count(),
        0
    );
    git(&t, &["add", "-A"]);
    assert_eq!(git(&t, &["write-tree"]), tree);
    let held = git(&t, &["ls-files", "-z"]);
    for (path, stands) in [
        (":(glob)*", true),
        ("d/new/deep/y.md", true),
        ("gone.md", false),
        ("staged-gone.md", false),
        ("left.log", false),
    ] {
        assert_eq!(held.split('\0').any(|p| p == path), stands, "{path}");
    }
    // nothing left to stage asks no add
    all(&t).unwrap();
    assert_eq!(git(&t, &["write-tree"]), tree);
}

#[test]
fn a_change_of_more_paths_than_one_add_takes_is_staged_whole() {
    let t = repo("staging-many");
    for n in 0..=PATHS {
        std::fs::write(t.join(format!("n{n}")), "n\n").unwrap();
    }
    all(&t).unwrap();
    assert_eq!(
        git(&t, &["diff", "--cached", "--name-only"])
            .lines()
            .count(),
        PATHS + 1
    );
}

#[test]
fn a_tree_git_cannot_read_is_the_error() {
    let t = TempDir::new("staging-none");
    let why = all(&t).unwrap_err();
    assert!(why.starts_with("git status --porcelain -z "), "{why}");
}

// What `all` stages of the repository's tree after `change`, held against what `git add -A` stages of the same.
fn same_as_the_walk(tag: &str, change: &dyn Fn(&Path)) {
    let t = repo(tag);
    // a tracked file under a directory ignored since
    put(&t, "ign/held.md", "a\n");
    git(&t, &["add", "-A"]);
    put(&t, ".gitignore", "*.log\nign/\n");
    git(&t, &["add", "-A"]);
    git(&t, &["commit", "-qm", "ignored"]);
    let head = git(&t, &["write-tree"]);
    change(&t);
    let index = t.join(".git/walk-index");
    index_copied(&t.join(".git/index"), &index);
    all(&t).unwrap();
    let staged = git(&t, &["write-tree"]);
    assert_ne!(staged, head, "{tag}: the change is staged");
    index_copied(&index, &t.join(".git/index"));
    git(&t, &["add", "-A"]);
    assert_eq!(staged, git(&t, &["write-tree"]), "{tag}");
}

#[test]
fn each_odd_change_is_staged_as_the_walk_stages_it() {
    same_as_the_walk("staging-mode", &|t| {
        let mode = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(t.join("kept.md"), mode).unwrap();
    });
    same_as_the_walk("staging-rename", &|t| {
        std::fs::rename(t.join("kept.md"), t.join("d/moved.md")).unwrap();
    });
    same_as_the_walk("staging-bytes", &|t| {
        let name = OsStr::from_bytes(b"odd\xff\n \"name");
        std::fs::write(t.join(name), "odd\n").unwrap();
    });
    same_as_the_walk("staging-file-to-dir", &|t| {
        std::fs::remove_file(t.join("kept.md")).unwrap();
        put(t, "kept.md/in.md", "a\n");
    });
    same_as_the_walk("staging-dir-to-file", &|t| {
        std::fs::remove_dir_all(t.join("d")).unwrap();
        put(t, "d", "a\n");
    });
}

// The paths `git add` refuses by name and its walk takes.
#[test]
fn a_path_git_refuses_by_name_is_staged_by_the_walk() {
    same_as_the_walk("staging-ignored-edit", &|t| {
        put(t, "ign/held.md", "b\n");
        put(t, "ign/new.md", "ignored\n");
        put(t, "edited.md", "b\n");
    });
    same_as_the_walk("staging-ignored-gone", &|t| {
        std::fs::remove_file(t.join("ign/held.md")).unwrap();
    });
    same_as_the_walk("staging-dir-to-link", &|t| {
        std::fs::remove_dir_all(t.join("d")).unwrap();
        put(t, "e/x.md", "a\n");
        symlink("e", t.join("d")).unwrap();
    });
}

// Work is kept only where something changed and nothing stands unmerged, whose markers a commit would hold. Would catch each way two
// sides can differ over one path that is read as an ordinary change.
#[test]
fn a_tree_with_no_change_or_a_path_unmerged_has_no_work_to_keep() {
    let t = repo("hand-in-staging-work");
    assert_eq!(work(&t).unwrap(), None);
    git(&t, &["checkout", "-q", "-b", "other"]);
    put(&t, "both.md", "theirs\n");
    put(&t, "edited.md", "theirs\n");
    git(&t, &["rm", "-q", "gone.md"]);
    git(&t, &["add", "-A"]);
    git(&t, &["commit", "-qm", "theirs"]);
    git(&t, &["checkout", "-q", "main"]);
    put(&t, "both.md", "ours\n");
    put(&t, "edited.md", "ours\n");
    put(&t, "gone.md", "ours\n");
    assert!(work(&t).unwrap().is_some());
    git(&t, &["add", "-A"]);
    git(&t, &["commit", "-qm", "ours"]);
    let _ = std::process::Command::new("git")
        .arg("-C")
        .arg(&*t)
        .args(["merge", "-q", "other"])
        .output();
    let left = ["both.md", "edited.md", "gone.md"];
    for one in left {
        // the two others resolved, so that this path alone is unmerged
        let index = t.join(".git/index");
        let whole = std::fs::read(&index).unwrap();
        for rest in left.iter().filter(|r| **r != one) {
            git(&t, &["add", "--", rest]);
        }
        assert_eq!(work(&t).unwrap(), None, "{one}");
        std::fs::write(&index, whole).unwrap();
    }
}
