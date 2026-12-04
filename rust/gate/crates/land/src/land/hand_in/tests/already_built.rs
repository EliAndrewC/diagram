//! RED FIRST (468 T104; the GM 2026-12-03 asked it prioritized): `make builder-done ... ALREADY_BUILT="<commit or evidence>"` closes a
//! task its builder found already built, from the builder's own tree - the withdrawal written onto `staging`'s tip and `staging` moved
//! to it by the swap, the tree freed, one line printed - and refuses, nothing done, a tree that carries any change.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Base, Started};
use l7r_shared::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::built;
use super::super::staged::BETWEEN;
use super::{commit, held, holds, pool, DONE};

const STAGING: &str = "refs/heads/staging";
const SPEC: &str = "specs/9001-x/tasks.md";
const OPEN: &str = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n";

/// A pool tree held by 9001 T01 at the clone's first commit (the tree's start), and a later commit filing 9001's tasks, which only
/// `staging` holds - as a brief reads a task's line from `staging` while its tree stands at `develop`.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    commit(&root, "9001 filed", &[(SPEC, OPEN)]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    (dir, root, tree)
}

fn ran(tree: &Path, evidence: &str, knob: Base) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    built(&args, tree, evidence, &Ok(knob))
}

fn tip(root: &Path) -> String {
    git(root, &["rev-parse", STAGING])
}

/// A refusal with nothing done: staging unmoved, the tree still held at its HEAD, no done ref.
fn refused(root: &Path, tree: &Path, said: &Reply, why: &str, (was, head): (&str, &str)) {
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, why);
    assert_eq!(tip(root), was);
    assert_eq!(git(tree, &["rev-parse", "HEAD"]), head);
    assert!(held(root));
    assert!(!holds(root, DONE));
}

#[test]
fn an_already_built_task_is_withdrawn_onto_staging_and_its_tree_freed() {
    let (_dir, root, tree) = world("built-plain");
    let was = tip(&root);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    // one line for the session
    assert_eq!(said.stdout.lines().count(), 1, "{}", said.stdout);
    has(&said.stdout, "9001 T01 withdrawn as already built");
    has(&said.stdout, "refs/heads/staging moved to it");
    // staging moved one commit on, its tasks.md the box ticked withdrawn with the evidence, nothing else changed
    let now = tip(&root);
    assert_eq!(git(&root, &["rev-parse", &format!("{now}^")]), was);
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &now]),
        SPEC
    );
    let text = git(&root, &["show", &format!("{now}:{SPEC}")]);
    let line = text.lines().find(|l| l.contains("T01 one")).unwrap();
    assert!(line.starts_with("- [x] T01 one Withdrawn "), "{line}");
    has(line, ": already built - commit 0123abcd holds it");
    has(&text, "- [ ] T02 two");
    let subject = git(&root, &["log", "-1", "--format=%s", &now]);
    has(&subject, "withdrawn as already built: 9001 T01");
    // the tree freed, no done ref (the lane has nothing of it to land), the pool's log says it
    assert!(!held(&root));
    assert!(!holds(&root, DONE));
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(log.contains("\"event\":\"withdrawn\""), "{log}");
}

#[test]
fn a_tree_that_carries_any_change_is_refused_with_nothing_done() {
    let (_dir, root, tree) = world("built-changed");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    put(&tree, "rust/lib.rs", "fn changed() {}\n");
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(&root, &tree, &said, "carries a change", (&was, &head));
    has(&said.stderr, "rust/lib.rs");
    has(&said.stderr, "make builder-done T=T01 F=9001 MSG=");
    // the change is left where it was
    assert_eq!(
        std::fs::read_to_string(tree.join("rust/lib.rs")).unwrap(),
        "fn changed() {}\n"
    );
}

#[test]
fn a_commit_in_the_tree_since_its_start_is_a_change_too() {
    let (_dir, root, tree) = world("built-committed");
    let start = git(&tree, &["rev-parse", "HEAD"]);
    let at = Started {
        start: "develop".to_owned(),
        base: start,
    };
    builder_pool::set_started(&root.join(".git"), &tree, &at).unwrap();
    commit(&tree, "by hand", &[("rust/lib.rs", "fn mine() {}\n")]);
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(&root, &tree, &said, "carries a change", (&was, &head));
    has(&said.stderr, "1 commit(s) since its start");
}

#[test]
fn no_evidence_and_a_withdrawal_task_withdraw_refuses_are_refused_with_nothing_done() {
    let (_dir, root, tree) = world("built-refused");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    refused(
        &root,
        &tree,
        &ran(&tree, "  ", Base::Staged),
        "ALREADY_BUILT names the commit or the evidence",
        (&was, &head),
    );
    // the feature's last open box: task-withdraw's own refusal, the tree put back where it stood
    commit(
        &root,
        "T02 done",
        &[(SPEC, "# Tasks\n\n- [ ] T01 one\n- [x] T02 two\n")],
    );
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let was = tip(&root);
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    refused(
        &root,
        &tree,
        &said,
        "would leave 9001-x no open box",
        (&was, &head),
    );
}

#[test]
fn a_hand_in_base_off_staging_is_refused_naming_the_steps_by_hand() {
    let (_dir, root, tree) = world("built-origin");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let said = ran(&tree, "commit 0123abcd holds it", Base::Origin);
    refused(&root, &tree, &said, "hand-in-base is origin", (&was, &head));
    has(&said.stderr, "make builder-tree-release T=T01 F=9001");
    has(&said.stderr, "make task-withdraw F=9001 T=T01 WHY=");
}

#[test]
fn a_lost_swap_writes_the_withdrawal_again_on_the_tip_that_stands() {
    let (_dir, root, tree) = world("built-race");
    let other = root.clone();
    let once = Rc::new(Cell::new(false));
    let once_ = Rc::clone(&once);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            if !once_.replace(true) {
                commit(
                    &other,
                    "another filing",
                    &[("specs/9001-x/notes.md", "n\n")],
                );
                git(&other, &["update-ref", STAGING, "HEAD"]);
            }
        }));
    });
    let said = ran(&tree, "commit 0123abcd holds it", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!(
        (said.code, said.stderr.as_str()),
        (0, ""),
        "{}",
        said.stdout
    );
    let now = tip(&root);
    // the withdrawal stands on the other filing, which staging still holds
    let parent = git(&root, &["log", "-1", "--format=%s", &format!("{now}^")]);
    assert_eq!(parent, "another filing");
    let text = git(&root, &["show", &format!("{now}:{SPEC}")]);
    has(&text, "- [x] T01 one Withdrawn ");
}

/// The hand-in's arm: `ALREADY_BUILT` set sends `make builder-done` here, the base read from the clone's switch record.
#[test]
fn the_hand_in_s_already_built_variable_takes_this_path() {
    let (_dir, root, tree) = world("built-cli");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let args = ["--hand-in".to_owned(), "T01".to_owned(), "9001".to_owned()];
    let var = |n: &str| {
        if n == "ALREADY_BUILT" {
            "commit 0123abcd".to_owned()
        } else {
            String::new()
        }
    };
    let said = crate::land::hand_in::cli_with(&args[1..], &tree, &var);
    refused(&root, &tree, &said, "refused - nothing done", (&was, &head));
}

/// No base, no task named, and no staging branch: each refused, nothing done.
#[test]
fn an_unread_base_no_task_and_no_staging_are_refused_with_nothing_done() {
    let (_dir, root, tree) = world("built-unread");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    let no_base = built(
        &["T01".to_owned(), "9001".to_owned()],
        &tree,
        "c",
        &Err("no switch record".to_owned()),
    );
    refused(
        &root,
        &tree,
        &no_base,
        "hand-in: refused - nothing done: no switch record",
        (&was, &head),
    );
    let no_task = built(
        &[String::new(), "9001".to_owned()],
        &tree,
        "c",
        &Ok(Base::Staged),
    );
    assert_eq!(no_task.code, 2, "{}", no_task.stderr);
    has(&no_task.stderr, "usage: make builder-done");
    git(&root, &["update-ref", "-d", STAGING]);
    let said = ran(&tree, "c", Base::Staged);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, "refs/heads/staging does not exist");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}

/// A commit git refuses (a failing pre-commit hook): an error, the tree put back at its HEAD and still held.
#[test]
fn a_refused_commit_puts_the_tree_back_and_holds_it() {
    let (_dir, root, tree) = world("built-hook");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    l7r_gate_core::write_executable(&root.join(".git/hooks/pre-commit"), "#!/bin/sh\nexit 1\n");
    let said = ran(&tree, "c", Base::Staged);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "nothing committed, the tree back at its HEAD and still held",
    );
    assert_eq!(tip(&root), was);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}

/// Every swap lost: STOPPED, the tree back at its HEAD and still held.
#[test]
fn a_swap_lost_every_time_stops_with_the_tree_held() {
    let (_dir, root, tree) = world("built-lost");
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let other = root.clone();
    let n = Rc::new(Cell::new(0));
    let n_ = Rc::clone(&n);
    BETWEEN.with(|b| {
        *b.borrow_mut() = Some(Box::new(move || {
            n_.set(n_.get() + 1);
            commit(
                &other,
                "another",
                &[("specs/9001-x/notes.md", &format!("{}\n", n_.get()))],
            );
            git(&other, &["update-ref", STAGING, "HEAD"]);
        }));
    });
    let said = ran(&tree, "c", Base::Staged);
    BETWEEN.with(|b| *b.borrow_mut() = None);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "builder-done: STOPPED - nothing done: the swap of refs/heads/staging was lost",
    );
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}
