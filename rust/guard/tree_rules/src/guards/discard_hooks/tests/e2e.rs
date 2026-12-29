// The guard on the real git, where a repository held in memory cannot stand in: a merge's own conflict, and a git directory and work
// tree that the command names.

use std::path::Path;

use super::{refused, run};
use karo_os::tool::ask;

fn git(dir: &str, args: &[&str]) -> bool {
    let set = ["-C", dir, "-c", "user.name=t", "-c", "user.email=t@t"];
    ask(Path::new("/"), "git", &[&set[..], args].concat(), "").ok()
}

// A repository stopped in a merge, `f.txt` in conflict and `mine.txt` holding an edit not staged.
fn merging(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-discard-e2e-{tag}"));
    let at = d.to_string_lossy().into_owned();
    let write = |file: &str, text: &str| std::fs::write(d.join(file), text).unwrap();
    assert!(git(&at, &["init", "-q", "-b", "main"]));
    write("f.txt", "base\n");
    write("mine.txt", "base\n");
    assert!(git(&at, &["add", "."]));
    assert!(git(&at, &["commit", "-q", "-m", "base"]));
    assert!(git(&at, &["checkout", "-q", "-b", "side"]));
    write("f.txt", "theirs\n");
    assert!(git(&at, &["commit", "-q", "-a", "-m", "side"]));
    assert!(git(&at, &["checkout", "-q", "main"]));
    write("f.txt", "ours\n");
    assert!(git(&at, &["commit", "-q", "-a", "-m", "main"]));
    assert!(!git(&at, &["merge", "-q", "side"]));
    write("mine.txt", "my own edit\n");
    d.hold(at)
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
#[test]
fn a_side_is_chosen_for_a_file_in_conflict_alone() {
    let at = merging("merge");
    for cmd in [
        "git checkout --ours -- f.txt",
        "git checkout --theirs f.txt",
        "git checkout -2 f.txt",
        "git restore --ours f.txt",
    ] {
        assert!(run(cmd, &at).is_empty(), "{cmd}");
    }
    for cmd in ["git checkout --ours .", "git restore --theirs mine.txt"] {
        let got = run(cmd, &at);
        assert!(refused(&got, "mine.txt"), "{cmd}");
        assert!(!refused(&got, "f.txt"), "{cmd}");
    }
    assert!(refused(&run("git checkout -- f.txt", &at), "f.txt"));
    std::fs::write(format!("{at}/mine.txt"), "base\n").unwrap();
    assert!(run("git checkout --ours .", &at).is_empty());
}

// Catches a side refused where no merge is under way, as after a cherry-pick or a patch applied over a moved file, and a side taken
// that git no longer holds: the guard lets it by because the index keeps both until the file is added.
// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
#[test]
fn a_side_is_chosen_after_a_cherry_pick_and_git_keeps_the_other() {
    let at = merging("picked");
    assert!(git(&at, &["checkout", "-q", "-f", "HEAD", "--", "."]));
    assert!(git(&at, &["reset", "-q", "--hard"]));
    assert!(!git(&at, &["cherry-pick", "-n", "side"]));
    assert!(!Path::new(&at).join(".git/MERGE_HEAD").exists());
    assert!(run("git checkout --ours -- f.txt", &at).is_empty());
    assert!(refused(&run("git checkout HEAD -- f.txt", &at), "f.txt"));
    assert!(git(&at, &["checkout", "--ours", "--", "f.txt"]));
    assert!(git(&at, &["checkout", "--theirs", "--", "f.txt"]));
    let text = std::fs::read_to_string(Path::new(&at).join("f.txt")).unwrap();
    assert_eq!(text, "theirs\n");
}

// Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
#[test]
fn the_git_directory_and_work_tree_a_command_names_are_the_ones_asked() {
    let at = merging("named");
    for cmd in [
        format!("git --git-dir={at}/.git --work-tree={at} checkout -- {at}/mine.txt"),
        format!("git --git-dir {at}/.git --work-tree {at} --no-pager restore {at}/mine.txt"),
    ] {
        assert!(refused(&run(&cmd, "/"), "mine.txt"), "{cmd}");
    }
}
