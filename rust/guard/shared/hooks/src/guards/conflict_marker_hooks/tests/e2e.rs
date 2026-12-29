// The guard on the real git, where a repository held in memory cannot stand in: the marks a merge leaves, and the index file
// itself, with a lock that another holds on it and its bytes after a read.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::{index_conflicted, marked, staged_by, Told};
use super::{refused, run, triple};
use karo_os::tool::ask;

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
fn repo(tag: &str) -> karo_os::tempdir::Held<String> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-conflict-e2e-{tag}"));
    std::fs::create_dir_all(d.join("sub")).unwrap();
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    assert!(git(&at, &["init", "-q", "-b", "main"]));
    std::fs::write(d.join("a.md"), "base\n").unwrap();
    std::fs::write(d.join("sub/ok.md"), "clean\n").unwrap();
    assert!(git(&at, &["add", "."]));
    assert!(git(&at, &["commit", "-q", "-m", "one"]));
    d.hold(at)
}

// What an add or a commit stages is read on a private index. With another's `index.lock` standing, the dry run does not die and
// leave a conflicted file unseen, and with a stale entry the tree's index is left as it was.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn what_is_staged_is_read_with_the_index_locked_and_leaves_it_as_it_was() {
    let r = repo("locked");
    let at = r.as_str();
    std::fs::write(format!("{at}/a.md"), triple()).unwrap();
    karo_os::tool::stale(&Path::new(at).join("sub/ok.md"));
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

// One question to git gives the verdicts that reading each staged copy gives, whatever the file's name, bytes or place, and the
// processes started do not grow with the files staged.
// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
#[test]
fn many_staged_files_are_judged_by_one_question_as_by_one_each() {
    let r = repo("many");
    let at = r.as_str();
    let (open, mid) = ("<".repeat(7), "=".repeat(7));
    let latin = [triple().as_bytes(), b"caf\xe9 \xff\n"].concat();
    let binary = [b"\0\x01\n", triple().as_bytes()].concat();
    let exempt = format!("CONFLICT_MARKERS_OK: a sample kept\n{}", triple());
    let files: [(&str, Vec<u8>, bool); 9] = [
        ("a.md", triple().into(), true),
        ("sub/with space.md", triple().into(), true),
        ("sub/*[x].md", triple().into(), true),
        ("latin.txt", latin, true),
        ("binary.bin", binary, true),
        ("crlf.md", triple().replace('\n', "\r\n").into(), true),
        ("exempt.md", exempt.into(), false),
        ("lone.md", format!("Title\n{mid}\n").into(), false),
        ("indented.md", format!(" {open} a\n {mid}\n").into(), false),
    ];
    for (name, bytes, _) in &files {
        std::fs::write(Path::new(at).join(name), bytes).unwrap();
    }
    assert!(git(at, &["add", "."]));
    let want: BTreeSet<String> = files
        .iter()
        .filter(|(_, _, bad)| *bad)
        .map(|(name, _, _)| format!("{at}/{name}"))
        .collect();
    assert_eq!(
        index_conflicted(&Told::default(), "git commit -m x", at),
        want
    );
    let got = run("git commit -m \"a.md named here\" && echo done", at);
    assert!(refused(&got, "/a.md") && refused(&got, "/binary.bin"));
    // asked from below the top, the names are still the top's
    assert_eq!(
        index_conflicted(&Told::default(), "git commit -m x", &format!("{at}/sub")),
        want
    );
    let started = || karo_os::spawn::SPAWNED.with(std::cell::Cell::get);
    for (name, ..) in &files {
        std::fs::write(Path::new(at).join(name), "clean\n").unwrap();
    }
    assert!(git(at, &["add", "."]));
    let before = started();
    assert!(index_conflicted(&Told::default(), "git commit -m x", at).is_empty());
    assert_eq!(
        started() - before,
        3,
        "top, the index's path, the diff, the grep"
    );
    // where git cannot answer, every file is read
    let both = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(marked("/nowhere/at/all", both.clone()), both);
}

// Asserts CONFLICT_MARKERS_NEVER_STAGED.asked_of_git.
// Catches a command whose disk and staged copies are judged by asking git the same questions twice, and an answer kept for one repository
// or one add given for another.
#[test]
fn each_question_of_a_command_is_put_to_git_once() {
    let (one, two) = (repo("once-a"), repo("once-b"));
    let (a, b) = (one.as_str(), two.as_str());
    std::fs::write(Path::new(a).join("clean.md"), "clean\n").unwrap();
    std::fs::write(Path::new(b).join("bad.md"), triple()).unwrap();
    let started = || karo_os::spawn::SPAWNED.with(std::cell::Cell::get);
    let before = started();
    assert!(run("git add clean.md", a).is_empty());
    // the top, the index's path and the dry run
    assert_eq!(started() - before, 3);
    let got = run(&format!("git add clean.md && git -C {b} add bad.md"), a);
    assert!(refused(&got, "/bad.md"));
}
