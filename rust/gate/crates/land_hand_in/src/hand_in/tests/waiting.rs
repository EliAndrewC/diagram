// `make builder-done ... WAITS="T<n>"` ends a task that must wait on another from its builder's own tree: the wait in its own file on
// `staging`, its work kept, its tree freed; and every refusal and lost swap leaves the tree held with its work as it stood.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::Base;

use super::super::super::tests::has;
use super::super::staged::BETWEEN;
use super::super::waiting::run;
use super::{commit, held, holds, pool};

const STAGING: &str = "refs/heads/staging";
// T01's own file, and its text as filed.
const OWN: &str = "specs/open/features/9001-x/tasks/F9001.T01.md";
const FILED: &str = "---\nid: F9001.T01\ntitle: one\ntype: Lane\n---\n\nWhy.\n";
const KEPT: &str = "refs/l7r/keep/9001-T01-waits";
const OPEN: &str = "# Tasks\n\n- [ ] T02 two\n";

// A pool tree held by 9001 T01 with a new file and a changed one, `staging` holding the tasks filed since its start.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    commit(
        &root,
        "9001 filed",
        &[("specs/open/features/9001-x/tasks.md", OPEN), (OWN, FILED)],
    );
    git(&root, &["update-ref", STAGING, "HEAD"]);
    put(&tree, "rust/new.rs", "fn new() {}\n");
    (dir, root, tree)
}

fn ran(tree: &Path, on: &str, knob: Base) -> Reply {
    run(
        &["T01".to_owned(), "9001".to_owned()],
        tree,
        (on, "claude-opus-5-5"),
        &Ok(knob),
    )
}

// Nothing done: the tree held at its HEAD with its work, no wait on `staging`, nothing kept.
fn untouched(root: &Path, tree: &Path) {
    assert!(held(root));
    assert_eq!(
        git(tree, &["status", "--porcelain", "-uall"]),
        "?? rust/new.rs"
    );
    assert!(!holds(root, KEPT));
    let own = git(root, &["show", &format!("{STAGING}:{OWN}")]);
    assert_eq!(own, FILED.trim_end());
}

fn refused(root: &Path, tree: &Path, said: &Reply, why: &str) {
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (2, ""),
        "{}",
        said.stderr
    );
    has(&said.stderr, why);
    untouched(root, tree);
}

// `act` run between a commit and its swap, each time until the test's end.
fn between(act: impl Fn() + 'static) {
    BETWEEN.with(|b| *b.borrow_mut() = Some(Box::new(act)));
}

// A commit of another writer moving `staging`, its file's text `n`.
fn moved(root: &Path, n: usize) {
    commit(root, "another", &[("docs/other.md", &format!("{n}\n"))]);
    git(root, &["update-ref", STAGING, "HEAD"]);
}

#[test]
fn a_waiting_task_s_wait_is_on_staging_its_work_kept_and_its_tree_freed() {
    let (_dir, root, tree) = world("waits-plain");
    let start = git(&tree, &["rev-parse", "HEAD"]);
    let (once, other) = (Rc::new(Cell::new(false)), root.clone());
    // the first swap is lost to another writer
    between(move || {
        if !once.replace(true) {
            moved(&other, 1);
        }
    });
    let said = ran(&tree, "T02", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    has(
        &said.stdout,
        "9001 T01 waits on T02, written in specs/open/features/9001-x/tasks/F9001.T01.md as ",
    );
    has(
        &said.stdout,
        "its work kept at refs/l7r/keep/9001-T01-waits",
    );
    let text = git(&root, &["show", &format!("{STAGING}:{OWN}")]);
    let waits = "title: one\ntype: Lane\nwaits-on: F9001.T02\n---\n\nWhy.";
    assert!(text.ends_with(waits), "{text}");
    // it names the model the hand-in was given
    let trailer = git(&root, &["show", "-s", "--format=%b", STAGING]);
    has(&trailer, "Co-Authored-By: Claude Opus 5.5 <");
    // that file alone, on the other writer's commit
    let names = ["show", "--name-only", "--format=%s", STAGING];
    let commit = git(&root, &names);
    assert!(
        commit.starts_with("waits: 9001 T01 on T02, its tree freed\n"),
        "{commit}"
    );
    assert!(commit.ends_with(OWN), "{commit}");
    assert_eq!(
        git(&root, &["show", &format!("{STAGING}:docs/other.md")]),
        "1"
    );
    assert_eq!(
        git(&root, &["show", &format!("{KEPT}:rust/new.rs")]),
        "fn new() {}"
    );
    assert_eq!(git(&root, &["rev-parse", &format!("{KEPT}^")]), start);
    assert!(!held(&root));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}

#[test]
fn a_tree_with_no_work_keeps_none_and_a_wait_already_written_is_not_written_again() {
    let (_dir, root, tree) = world("waits-stood");
    std::fs::remove_file(tree.join("rust/new.rs")).unwrap();
    let waits = FILED.replace("one\n", "one\nwaits-on: F9001.T02\n");
    commit(&root, "the wait", &[(OWN, &waits)]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = git(&root, &["rev-parse", STAGING]);
    let said = ran(&tree, "T02", Base::Staged);
    assert_eq!(said.code, 0, "{}", said.stderr);
    has(&said.stdout, "already said");
    has(&said.stdout, "it held no work to keep");
    assert_eq!(git(&root, &["rev-parse", STAGING]), was);
    assert!(!held(&root) && !holds(&root, KEPT));
}

#[test]
fn a_wait_that_cannot_be_written_is_refused_with_the_tree_as_it_stood() {
    let (_dir, root, tree) = world("waits-refused");
    for (on, knob, why) in [
        ("T09", Base::Staged, "T09 has no box"),
        ("GM", Base::Staged, "WAITS=GM is no task"),
        ("T02", Base::Clone, "hand-in-base is clone"),
    ] {
        refused(&root, &tree, &ran(&tree, on, knob), why);
    }
    let args = ["T01".to_owned(), "9001".to_owned()];
    let unread = run(&args, &tree, ("T02", ""), &Err("no such base".to_owned()));
    refused(&root, &tree, &unread, "no such base");
    let other = ["T02".to_owned(), "9001".to_owned()];
    let none = run(&other, &tree, ("T01", ""), &Ok(Base::Staged));
    refused(&root, &tree, &none, "holds no pool tree");
    // a cherry-pick under way
    let pick = git(&tree, &["rev-parse", "--absolute-git-dir"]) + "/CHERRY_PICK_HEAD";
    std::fs::write(&pick, git(&tree, &["rev-parse", "HEAD"])).unwrap();
    let picking = ran(&tree, "T02", Base::Staged);
    refused(
        &root,
        &tree,
        &picking,
        "a merge or cherry-pick stands unfinished",
    );
    std::fs::remove_file(&pick).unwrap();
    // a lane repair's tree
    let brief = format!("{{\"event\": \"brief\", \"tree\": \"{}\", \"detail\": \"9001 T01\", \"repair\": \"r7\"}}\n", tree.display());
    let log = root.join(".git/builder-pool.log");
    std::fs::write(&log, brief).unwrap();
    let repair = ran(&tree, "T02", Base::Staged);
    refused(&root, &tree, &repair, "this tree is lane repair r7's");
    std::fs::remove_file(&log).unwrap();
    // no staging
    let tip = git(&root, &["rev-parse", STAGING]);
    git(&root, &["update-ref", "-d", STAGING]);
    let said = ran(&tree, "T02", Base::Staged);
    has(&said.stderr, "refs/heads/staging does not exist");
    git(&root, &["update-ref", STAGING, &tip]);
    untouched(&root, &tree);
}

#[test]
fn a_swap_lost_every_time_leaves_the_tree_held_with_its_work() {
    let (_dir, root, tree) = world("waits-lost");
    let (n, other) = (Cell::new(1), root.clone());
    between(move || {
        n.set(n.get() + 1);
        moved(&other, n.get());
    });
    let said = ran(&tree, "T02", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "STOPPED - nothing done: the swap of refs/heads/staging was lost",
    );
    untouched(&root, &tree);
}

// The wait written, then the work not kept (the ref's place taken by a directory git cannot replace): the tree still held, and the
// command run again goes on from the wait that stands.
#[test]
fn work_that_cannot_be_kept_keeps_the_tree_and_a_second_run_ends_it() {
    let (_dir, root, tree) = world("waits-unkept");
    let lock = root.join(".git").join(format!("{KEPT}.lock"));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let said = ran(&tree, "T02", Base::Staged);
    assert_eq!(said.code, 1, "{}", said.stdout);
    has(
        &said.stderr,
        "the wait on T02 stands on refs/heads/staging, but the work could not be kept",
    );
    assert!(held(&root) && tree.join("rust/new.rs").is_file());
    std::fs::remove_file(&lock).unwrap();
    let again = ran(&tree, "T02", Base::Staged);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(!held(&root) && holds(&root, KEPT));
}

// The hand-in's arm: `WAITS` set sends `make builder-done` here, the base read from the clone's switch record.
#[test]
fn waits_given_to_the_hand_in_ends_the_task_here() {
    let (_dir, root, tree) = world("waits-arm");
    let close = super::super::Close {
        moot: &|_, _| unreachable!("no repair"),
        report: &|_, _| unreachable!("no last box"),
    };
    let var = |n: &str| {
        if n == "WAITS" {
            "T02".to_owned()
        } else {
            String::new()
        }
    };
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = super::super::cli_with(&args, &tree, &var, &close);
    refused(
        &root,
        &tree,
        &said,
        "WAITS writes the wait onto refs/heads/staging",
    );
}
