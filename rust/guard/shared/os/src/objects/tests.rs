// The kept git over a real repository: no description of one stands in for a process that is asked again and again.

use super::{batch, OPEN};
use crate::ref_tips::Reading;
use crate::tempdir::TempDir;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// A real repository, and the object id of each of `texts` in it.
fn world(tag: &str, texts: &[&str]) -> (TempDir, PathBuf, Vec<String>) {
    let d = TempDir::new(&format!("objects-{tag}"));
    let (clone, _) = crate::testkit::linked_worktree(d.path());
    let ids = texts.iter().map(|t| put(&clone, t)).collect();
    (d, clone, ids)
}

fn put(clone: &Path, text: &str) -> String {
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(clone)
        .args(["hash-object", "-w", "--stdin"]);
    let mut git = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    git.stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let said = git.wait_with_output().unwrap().stdout;
    String::from_utf8(said).unwrap().trim().to_owned()
}

fn said(id: &str, text: &str) -> String {
    format!("{id} blob {}\n{text}\n", text.len())
}

fn ask(clone: &Path, names: &str) -> Option<String> {
    batch(clone, names.to_owned()).map(|b| String::from_utf8(b).unwrap())
}

// The process ids of the gits kept.
fn kept() -> Vec<u32> {
    OPEN.with_borrow(|o| o.values().map(|s| s.child.id()).collect())
}

// Would catch: a git started for each read of a reading, one left running after it, and an object written meanwhile read as missing.
#[test]
fn one_git_answers_a_reading_and_ends_with_it() {
    let (_d, clone, ids) = world("one", &["a\n", ""]);
    let both = ids.iter().fold(String::new(), |s, i| s + i + "\n");
    let want = said(&ids[0], "a\n") + &said(&ids[1], "");
    assert_eq!(ask(&clone, &both), Some(want.clone()));
    assert!(kept().is_empty(), "no reading, no git kept");
    let outer = Reading::begin();
    assert_eq!(ask(&clone, &both), Some(want));
    let first = kept();
    assert_eq!(first.len(), 1);
    {
        let _inner = Reading::begin();
        let later = put(&clone, "later");
        let names = format!("no-such-name\n{later}\n");
        let want = format!("no-such-name missing\n{}", said(&later, "later"));
        assert_eq!(ask(&clone, &names), Some(want));
    }
    assert_eq!(kept(), first, "the inner reading's end keeps the outer's");
    drop(outer);
    assert!(kept().is_empty());
    assert!(!Path::new(&format!("/proc/{}", first[0])).exists());
}

// Would catch: git and its reader each waiting on the other, where the names or the bodies pass what a pipe holds.
#[test]
fn many_names_and_long_bodies_are_read_whole() {
    let long = "x".repeat(300_000);
    let (_d, clone, ids) = world("many", &[&long, "b"]);
    let _reading = Reading::begin();
    let wide = "w".repeat(9_000);
    let mut names = format!("{}\n", ids[0]).repeat(3) + &format!("{}\n", ids[1]).repeat(2_000);
    names += &format!("{wide}\n{}\n", ids[1]);
    let want = said(&ids[0], &long).repeat(3) + &said(&ids[1], "b").repeat(2_000);
    let want = want + &format!("{wide} missing\n") + &said(&ids[1], "b");
    assert!(ask(&clone, &names) == Some(want));
}

// Would catch: a kept git that died giving no text, or half of one, to the read that finds it dead.
#[test]
fn a_kept_git_that_died_is_asked_anew() {
    let (_d, clone, ids) = world("died", &["a"]);
    let _reading = Reading::begin();
    let names = format!("{}\n", ids[0]);
    let want = Some(said(&ids[0], "a"));
    assert_eq!(ask(&clone, &names), want);
    let old = kept();
    OPEN.with_borrow_mut(|o| {
        let git = &mut o.get_mut(&clone).unwrap().child;
        git.kill().unwrap();
        git.wait().unwrap();
    });
    assert_eq!(ask(&clone, &names), want);
    assert!(kept().is_empty(), "the dead one is let go");
    assert_eq!(ask(&clone, &names), want);
    assert_ne!(kept(), old);
}

// Would catch: a directory that is no repository read as one whose files are all missing.
#[test]
fn a_git_that_cannot_answer_is_told_from_a_missing_object() {
    let d = TempDir::new("objects-none");
    let _reading = Reading::begin();
    assert_eq!(ask(&d.path().join("nowhere"), "a\n"), None);
}
