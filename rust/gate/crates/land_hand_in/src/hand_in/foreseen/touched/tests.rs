// Which files the tree may hold otherwise than its index: every way a file changes is told, and an untouched one is not.

use std::collections::HashSet;
use std::fs::File;
use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use super::{below, records, since_index};

const FILES: [&str; 5] = ["same", "edited", "gone", "same size", "unnamed"];

fn aged(at: &Path, seconds: u64) {
    let when = SystemTime::now() - Duration::from_secs(seconds);
    let file = File::options().write(true).open(at).unwrap();
    file.set_modified(when).unwrap();
}

// A repository of FILES, each written an hour before its index.
fn repo(name: &str) -> TempDir {
    let dir = TempDir::new(name);
    git(dir.path(), &["init", "-q"]);
    for f in FILES {
        put(dir.path(), f, "one\n");
        aged(&dir.path().join(f), 3600);
    }
    git(dir.path(), &["add", "-A"]);
    dir
}

fn told(top: &Path) -> Vec<String> {
    let named: HashSet<&str> = FILES[..4].iter().copied().chain(["never held"]).collect();
    let mut told = since_index(top, &[], &|p| named.contains(p)).unwrap();
    told.sort();
    told
}

// Would catch a conflict passed over because its file's edit left the size as it was, or because the file is gone.
#[test]
fn each_way_a_file_changes_is_told_and_no_other_file() {
    let dir = repo("touched-ways");
    let top = dir.path();
    assert!(told(top).is_empty());
    put(top, "edited", "one\ntwo\n");
    put(top, "same size", "two\n");
    put(top, "unnamed", "two\n");
    std::fs::remove_file(top.join("gone")).unwrap();
    assert_eq!(told(top), ["edited", "gone", "same size"]);
}

// Would catch an edit made in the clock tick the index was written in, whose time says nothing.
#[test]
fn a_file_no_older_than_the_index_is_told() {
    let dir = repo("touched-racy");
    aged(&dir.path().join(".git/index"), 7200);
    assert_eq!(told(dir.path()), ["edited", "gone", "same", "same size"]);
}

// Would catch git's record in a form not known here taken for "nothing changed".
#[test]
fn a_record_that_cannot_be_read_is_none_and_the_next_is_read() {
    let good =
        "  ctime: 5:6\n  mtime: 7:8\n  dev: 1\tino: 2\n  uid: 3\tgid: 4\n  size: 9\tflags: 0\n";
    let out = format!("a\0  ctime: soon\n  flags: 0\nb c\0{good}d\0  another form\n");
    let read = records(&out, &|_| true);
    let named: Vec<(&str, bool)> = read.iter().map(|(p, r)| (*p, r.is_some())).collect();
    assert_eq!(named, [("a", false), ("b c", true), ("d", false)]);
    let kept = read[1].1.unwrap();
    assert_eq!((kept.changed, kept.written), ((5, 6), (7, 8)));
    assert_eq!((kept.inode, kept.size), (2, 9));
}

#[test]
fn a_git_that_fails_is_an_error_and_not_nothing_changed() {
    let dir = repo("touched-broken");
    std::fs::write(dir.path().join(".git/index"), "no index").unwrap();
    let said = since_index(dir.path(), &[], &|_| true).unwrap_err();
    assert!(said.starts_with("git ls-files said: "), "{said}");
}

// Would catch the ask reading a whole directory again, or leaving out of the work a file its rule reads there: one edited, one new, one staged
// and not edited since. A name is itself alone, whatever signs it holds.
#[test]
fn below_a_directory_only_what_the_work_changed_is_named() {
    let dir = repo("touched-below");
    let top = dir.path();
    let files = ["in[1]/kept", "in[1]/edited", "in[1]/staged", "in1/edited"];
    for f in files {
        put(top, f, "one\n");
        aged(&top.join(f), 3600);
    }
    put(top, ".gitignore", "*.log\n");
    git(top, &["add", "-A"]);
    for f in ["in[1]/edited", "in1/edited", "in[1]/new", "in[1]/a.log"] {
        put(top, f, "one\ntwo\n");
    }
    let staged = ["in[1]/staged", "in1/edited"].map(str::to_owned);
    let mut told = below(top, &staged, &["in[1]".to_owned()]).unwrap();
    told.sort();
    assert_eq!(told, ["in[1]/edited", "in[1]/new", "in[1]/staged"]);
    assert!(below(top, &staged, &[]).unwrap().is_empty());
}
