// [`super::freed`] on the cases `make lane-end`'s own test (`end/tests.rs`, the tree freed and its work kept) leaves: no fix-up
// asked, a tree gone from disk, a kept ref already standing, a release refused.

use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::Reply;
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};
use serde_json::{json, Value};

use super::freed;
use crate::asks::tests::repo;

// The release a case asks never to run.
fn never(_: &Path, _: &Tree) -> Reply {
    unreachable!("no tree is released here")
}

#[test]
#[should_panic(expected = "no tree is released here")]
fn the_release_no_case_runs_panics() {
    let _ = never(Path::new("/"), &tree(Path::new("/"), &[]));
}

fn fixup() -> Vec<Value> {
    vec![
        json!({"event": "fixup", "batch": "lane-7", "repair": "r9"}),
        json!({"event": "fixup", "batch": "lane-8", "repair": "r10"}),
    ]
}

// A clone whose lane holds r9's entry (tasks T01, T02), and the pool holding `trees`.
fn world(tag: &str, trees: &[Tree]) -> TempDir {
    held(repo(tag), trees)
}

// [`world`]'s files under the clone `dir`.
fn held(dir: TempDir, trees: &[Tree]) -> TempDir {
    let other = json!({"repair": "r10", "tasks": ["T09"]});
    let entry = json!({"repair": "r9", "tasks": ["T02", "T01"]});
    put(
        dir.path(),
        ".git/karo-lane/repairs.jsonl",
        &format!("{other}\n{entry}\n"),
    );
    builder_pool::write(&dir.path().join(".git"), trees).unwrap();
    dir
}

fn tree(at: &Path, tasks: &[&str]) -> Tree {
    Tree {
        tree: at.to_path_buf(),
        feature: "464".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

fn answer(code: i32) -> impl Fn(&Path, &Tree) -> Reply {
    move |_: &Path, t: &Tree| Reply {
        stdout: format!("builder-tree: {} is free\n", t.tree.display()),
        stderr: if code == 0 {
            String::new()
        } else {
            "builder-tree: refused - its builder reads as at work there\n".to_owned()
        },
        code,
    }
}

#[test]
fn no_fix_up_asked_or_no_entry_frees_nothing() {
    let dir = world("fixup-tree-none", &[]);
    let common = dir.path().join(".git");
    assert_eq!(freed(&common, &[], "lane-7", &never), "");
    let stray = [json!({"event": "fixup", "batch": "lane-7", "repair": "r99"})];
    let gone = dir.path().join("gone");
    builder_pool::write(&common, &[tree(&gone, &[])]).unwrap();
    assert_eq!(freed(&common, &stray, "lane-7", &never), "");
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ended_fixup_tree_freed.
#[test]
fn a_tree_gone_from_disk_is_freed_but_not_while_another_holds_part_of_the_batch() {
    let probe = repo("fixup-tree-gone-probe");
    let gone = probe.path().join("gone");
    let part = probe.path().join("part");
    let dir = world("fixup-tree-gone", &[tree(&gone, &["T01", "T02"])]);
    let common = dir.path().join(".git");
    let said = freed(&common, &fixup(), "lane-7", &answer(0));
    assert_eq!(
        said,
        format!("; its fix-up r9's tree {} freed", gone.display())
    );
    // a tree one of its tasks holds alone is another builder's: the release by task would free it too
    builder_pool::write(
        &common,
        &[tree(&gone, &["T01", "T02"]), tree(&part, &["T01"])],
    )
    .unwrap();
    let said = freed(&common, &fixup(), "lane-7", &never);
    let left = format!("; its fix-up r9's tree {} left held: {} also hold(s) some of its tasks, which its release would free - make builder-tree-release once that builder is done", gone.display(), part.display());
    assert_eq!(said, left);
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ended_fixup_tree_freed.
#[test]
fn a_tree_whose_head_cannot_be_read_says_why_its_work_was_not_kept() {
    let dir = world("fixup-tree-nohead", &[]);
    let common = dir.path().join(".git");
    // a directory that is no git tree: its status reads as not clean, and the scratch read of HEAD fails
    let plain = repo("fixup-tree-plain");
    let bare = plain.path().join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    std::fs::write(bare.join(".git"), "gitdir: /nowhere\n").unwrap();
    builder_pool::write(&common, &[tree(&bare, &["T01", "T02"])]).unwrap();
    let said = freed(&common, &fixup(), "lane-7", &never);
    let why = said.contains("could not be kept (git read-tree exited");
    assert!(why, "{said}");
}

#[test]
fn a_git_that_cannot_start_is_said_by_its_verb() {
    // an index path holding a NUL: the spawn itself is refused
    let dir = karo_gate_core::ci::fixtures::scratch("fixup-tree-spawn");
    let said = super::scratch(dir.path(), Path::new("a\0b"), &["status"]);
    assert_eq!(said, Err("git status could not be started".to_owned()));
}

mod e2e;
