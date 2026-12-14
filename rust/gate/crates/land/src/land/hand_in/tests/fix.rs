//! RED FIRST (461 T144): a builder's task holds the round arbiter's tooling fix, made in `rust/`. Observed 2026-11-28 (461 T125): the
//! hand-in's first pass refused the open fix, `make arbiter-fix-done LANDING=` wanted the fix committed, and a builder makes no
//! commit by hand in a pool tree - so the session carried it by hand. The hand-in takes the fix: since 486 T11 its done row rides in
//! the hand-in's commit.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use serde_json::Value;

use super::super::super::tests::{has, Fx};
use super::super::{fix_of, pass_with, run, Fix};
use super::{
    at_hand_in, commit, handed_in, handed_out, landed, refused_by_the_first_pass, CLONE, REFS_DONE,
};

const FIX_TEST: &str = "rust/x/src/tests.rs";
const PENDING: &str = ".git/arbiter-fix-landing.json";

/// `make builder-done T=T1 F=449 ARBITER_FIX=ask:449-fix NOTE= TEST=`, the real first pass over the fixture's landing.
fn handed_in_with(fx: &Fx, tree: &Path, test: &str) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    let fix = Fix {
        triggers: "ask:449-fix".to_owned(),
        note: "the thing built".to_owned(),
        test: test.to_owned(),
    };
    run(&args, tree, ("449 T1: the work", "", ""), &CLONE, &|a| {
        pass_with(&fx.land, Some(&fix), a)
    })
}

#[test]
fn a_hand_in_given_the_arbiter_s_fix_commits_its_done_row_with_the_work() {
    let (fx, tree) = at_hand_in("hand-in-fix");
    let open =
        "{\"trigger\": \"ask:449-fix\", \"fix\": \"open\", \"tooling_fix\": \"build the thing\"}\n";
    commit(
        &fx.root,
        "a fix ruled",
        &[("specs/449-x/arbiter.jsonl", open)],
    );
    handed_out(&fx.root, &tree);
    put(&tree, FIX_TEST, "fn t() {}\n");
    // with no fix named, today's refusal - which names the builder's form
    let held = handed_in(&fx, &tree);
    refused_by_the_first_pass(&fx, &held, "the round arbiter's tooling fix is open");
    has(
        &held.stderr,
        "make builder-done T=<the task> F=<feature> MSG=",
    );
    has(
        &held.stderr,
        "ARBITER_FIX=\"<trigger>\" NOTE=\"<what was built>\" TEST=<its test>",
    );
    // a fix the arbiter's own path refuses is the pass's one reason, nothing kept
    let bad = handed_in_with(&fx, &tree, "rust/held.rs");
    refused_by_the_first_pass(
        &fx,
        &bad,
        "\n  ARBITER_FIX=ask:449-fix: TEST=rust/held.rs is not a file under tests/",
    );
    has(
        &bad.stderr,
        "run make builder-done again with ARBITER_FIX=, NOTE= and TEST=\n",
    );
    assert!(!fx.root.join(PENDING).exists());
    // (461 T151) an entry another tree's hand-in of this task wrote and never ended: superseded by the hand-in that ends
    let stale = serde_json::json!([{"trigger": "ask:449-old", "feature": "449-x", "task": "T1", "tree": "/gone/t9"}]);
    put(&fx.root, PENDING, &stale.to_string());
    // named: the hand-in commits the work and the fix's DONE ROW, naming its task, in one commit (486 T11, plan D8) - nothing kept
    // in the clone's git directory, the stale entry of another tree's unended hand-in of the task superseded as before
    let said = handed_in_with(&fx, &tree, FIX_TEST);
    landed(&said);
    has(
        &said.stdout,
        &format!(
            "arbiter-fix: ask:449-old is no longer pending on 449-x T1 - {} hands the task in, and the hand-in that asked it in another tree never ended; ",
            tree.display()
        ),
    );
    assert!(!fx.root.join(PENDING).exists());
    let done = format!("{REFS_DONE}449-T1");
    let log = git(
        &fx.root,
        &["show", &format!("{done}:specs/449-x/arbiter.jsonl")],
    );
    let row: Value = serde_json::from_str(log.lines().last().unwrap()).unwrap();
    let read = [&row["fix_of"], &row["status"], &row["task"], &row["test"]];
    assert_eq!(read, ["ask:449-fix", "done", "449 T1", FIX_TEST], "{log}");
    let changed = git(&fx.root, &["show", "--name-only", "--format=", &done]);
    assert!(changed.lines().any(|l| l == FIX_TEST), "{changed}");
}

/// 461 T151's case under 486 T11: the row is written before the first pass and stands across a refusal - in the TREE, uncommitted,
/// never in the clone's git directory, so no other hand-in or landing reads it; the rerun, `ARBITER_FIX=` given or not, is excused
/// by it and commits it with the work. (A tree released uncommitted takes the row with its work: the next handout refuses a dirty
/// tree, `builder_tree`'s `DISCARD=`.)
#[test]
fn a_refused_hand_in_leaves_the_fix_s_done_row_in_its_tree_for_its_rerun() {
    let (fx, tree) = at_hand_in("hand-in-fix-unended");
    let open =
        "{\"trigger\": \"ask:449-fix\", \"fix\": \"open\", \"tooling_fix\": \"build the thing\"}\n";
    commit(
        &fx.root,
        "a fix ruled",
        &[("specs/449-x/arbiter.jsonl", open)],
    );
    handed_out(&fx.root, &tree);
    put(&tree, FIX_TEST, "fn t() {}\n");
    let args = ["T1".to_owned(), "449".to_owned()];
    let fix = Fix {
        triggers: "ask:449-fix".to_owned(),
        note: "the thing built".to_owned(),
        test: FIX_TEST.to_owned(),
    };
    let refused = run(&args, &tree, ("449 T1: the work", "", ""), &CLONE, &|a| {
        let mut reasons = pass_with(&fx.land, Some(&fix), a);
        reasons.push("another reason".to_owned());
        reasons
    });
    refused_by_the_first_pass(&fx, &refused, "another reason");
    assert!(!refused.stderr.contains("tooling fix is open"));
    assert!(!fx.root.join(PENDING).exists());
    let log = std::fs::read_to_string(tree.join("specs/449-x/arbiter.jsonl")).unwrap();
    let rows = log
        .lines()
        .filter(|l| l.contains("ask:449-fix") && l.contains("done"));
    assert_eq!(rows.count(), 1, "{log}");
    // the rerun with the form again: the row found standing, none written twice, and the hand-in commits
    let again = handed_in_with(&fx, &tree, FIX_TEST);
    landed(&again);
    let done = format!("{REFS_DONE}449-T1");
    let log = git(
        &fx.root,
        &["show", &format!("{done}:specs/449-x/arbiter.jsonl")],
    );
    assert_eq!(log.lines().count(), 2, "{log}");
}

#[test]
fn the_fix_is_read_from_the_environment_only_where_arbiter_fix_names_one() {
    let var = |set: bool| {
        move |n: &str| {
            if set || n != "ARBITER_FIX" {
                format!("{n}'s")
            } else {
                " ".to_owned()
            }
        }
    };
    assert!(fix_of(&var(false)).is_none());
    let fix = fix_of(&var(true)).unwrap();
    let read = (fix.triggers.as_str(), fix.note.as_str(), fix.test.as_str());
    assert_eq!(read, ("ARBITER_FIX's", "NOTE's", "TEST's"));
}
