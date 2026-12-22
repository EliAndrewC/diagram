// The guard on the real git (491 T58), where no repository in memory stands in: the marks a merge leaves, and the index file itself -
// a lock another holds on it, and its bytes after a read.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::staged_by;
use super::{refused, run, triple};
use l7r_base::tool::ask;

fn git(dir: &str, args: &[&str]) -> bool {
    let set = [
        "-C",
        dir,
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    ask(Path::new("/"), "git", &[&set[..], args].concat(), "").ok()
}

// A repository with a tracked file and one in a directory, committed clean.
fn repo(tag: &str) -> l7r_base::tempdir::Held<String> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-conflict-e2e-{tag}"));
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    assert!(git(&at, &["init", "-q", "-b", "main"]));
    std::fs::write(d.join("a.md"), "base\n").unwrap();
    std::fs::write(d.join("sub/ok.md"), "clean\n").unwrap();
    assert!(git(&at, &["add", "."]));
    assert!(git(&at, &["commit", "-q", "-m", "one"]));
    d.hold(at)
}

// 451 T446: what an add or a commit stages is read on a private index - with another's `index.lock` standing, the dry run no longer
// dies and leaves a conflicted file unseen, and with a stale entry the tree's index is left as it was.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn what_is_staged_is_read_with_the_index_locked_and_leaves_it_as_it_was() {
    let r = repo("locked");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    l7r_base::tool::stale(&Path::new(at).join("sub/ok.md"));
    let index = || std::fs::read(format!("{at}/.git/index")).unwrap();
    let before = index();
    let want = BTreeSet::from([format!("{at}/a.md")]);
    std::fs::write(format!("{at}/.git/index.lock"), "").unwrap();
    assert_eq!(staged_by("git add .", at), want);
    std::fs::remove_file(format!("{at}/.git/index.lock")).unwrap();
    assert_eq!(staged_by("git commit -a -m x", at), want);
    assert!(index() == before, "the staged read rewrote the index");
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.conflict_refused.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn a_merges_commit_over_a_half_resolved_file_is_refused() {
    let r = repo("merge");
    let at = r.as_str();
    assert!(git(at, &["checkout", "-q", "-b", "side"]));
    std::fs::write(format!("{at}/a.md"), "theirs\n").unwrap();
    assert!(git(at, &["commit", "-q", "-am", "side"]));
    assert!(git(at, &["checkout", "-q", "main"]));
    std::fs::write(format!("{at}/a.md"), "mine\n").unwrap();
    assert!(git(at, &["commit", "-q", "-am", "main"]));
    assert!(!git(at, &["merge", "-q", "side"]));
    let text = std::fs::read_to_string(format!("{at}/a.md")).unwrap();
    let half: String = text
        .lines()
        .filter(|l| !l.starts_with(&">".repeat(7)))
        .flat_map(|l| [l, "\n"])
        .collect();
    std::fs::write(format!("{at}/a.md"), half).unwrap();
    assert!(git(at, &["add", "a.md"]));
    assert!(refused(&run("git commit --no-edit", at), "a.md"));
}
