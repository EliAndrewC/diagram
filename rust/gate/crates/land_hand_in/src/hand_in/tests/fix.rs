// A builder's task holds the round arbiter's tooling fix, made in `rust/`. The hand-in's first pass refuses an open fix, `make
// arbiter-fix-done LANDING=` wants the fix committed, and a builder makes no commit by hand in a pool tree. So the hand-in takes
// the fix, and its done row rides in the hand-in's commit.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_core::Reply;
use serde_json::Value;

use super::super::super::tests::{has, Fx};
use super::super::{fix_of, pass_with, run, Fix};
use super::{
    at_hand_in, commit, handed_in, handed_out, landed, refused_by_the_first_pass,
    refused_by_the_tick, REFS_DONE,
};

const FIX_TEST: &str = "rust/x/src/tests.rs";
const PENDING: &str = ".git/arbiter-fix-landing.json";

// `make builder-done T=T1 F=449 ARBITER_FIX=ask:449-fix NOTE= TEST=`, the real first pass over the fixture's landing.
fn handed_in_with(fx: &Fx, tree: &Path, test: &str) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    super::at_head(tree);
    let fix = Fix {
        triggers: "ask:449-fix".to_owned(),
        note: "the thing built".to_owned(),
        test: test.to_owned(),
    };
    run(&args, tree, ("449 T1: the work", "", ""), &|a| {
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
        &[("specs/open/features/449-x/arbiter.jsonl", open)],
    );
    handed_out(&fx.root, &tree);
    put(&tree, FIX_TEST, "fn t() {}\n");
    // with no fix named, the tick's refusal, which names the builder's form
    let held = handed_in(&fx, &tree);
    refused_by_the_tick(&fx, &held, "the round arbiter's tooling fix is open");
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
    // named: the hand-in commits the work and the fix's done row, naming its task, in one commit, and keeps nothing in the clone's
    // git directory
    let said = handed_in_with(&fx, &tree, FIX_TEST);
    landed(&said);
    assert!(!fx.root.join(PENDING).exists());
    let done = format!("{REFS_DONE}449-T1");
    let log = karo_records::features::rulings::text_at(&fx.root, &done, "449");
    let row: Value = serde_json::from_str(log.lines().last().unwrap()).unwrap();
    let read = [&row["fix_of"], &row["status"], &row["task"], &row["test"]];
    assert_eq!(read, ["ask:449-fix", "done", "449 T1", FIX_TEST], "{log}");
    let changed = git(&fx.root, &["show", "--name-only", "--format=", &done]);
    assert!(changed.lines().any(|l| l == FIX_TEST), "{changed}");
}

// The row is written before the first pass and stands across a refusal, in the tree, uncommitted, and never in the clone's git
// directory, so no other hand-in or landing reads it. The rerun, here with `ARBITER_FIX=` given again, is excused by it, writes no
// second row and commits it with the work.
#[test]
fn a_refused_hand_in_leaves_the_fix_s_done_row_in_its_tree_for_its_rerun() {
    let (fx, tree) = at_hand_in("hand-in-fix-unended");
    let open =
        "{\"trigger\": \"ask:449-fix\", \"fix\": \"open\", \"tooling_fix\": \"build the thing\"}\n";
    commit(
        &fx.root,
        "a fix ruled",
        &[("specs/open/features/449-x/arbiter.jsonl", open)],
    );
    handed_out(&fx.root, &tree);
    put(&tree, FIX_TEST, "fn t() {}\n");
    let args = ["T1".to_owned(), "449".to_owned()];
    let fix = Fix {
        triggers: "ask:449-fix".to_owned(),
        note: "the thing built".to_owned(),
        test: FIX_TEST.to_owned(),
    };
    super::at_head(&tree);
    let refused = run(&args, &tree, ("449 T1: the work", "", ""), &|a| {
        let mut reasons = pass_with(&fx.land, Some(&fix), a);
        reasons.push("another reason".to_owned());
        reasons
    });
    refused_by_the_first_pass(&fx, &refused, "another reason");
    assert!(!refused.stderr.contains("tooling fix is open"));
    assert!(!fx.root.join(PENDING).exists());
    let log = karo_records::features::rulings::text(&tree.join("specs/open/features/449-x"));
    let rows = log
        .lines()
        .filter(|l| l.contains("ask:449-fix") && l.contains("done"));
    assert_eq!(rows.count(), 1, "{log}");
    // the rerun with the form again: the row found standing, none written twice, and the hand-in commits
    let again = handed_in_with(&fx, &tree, FIX_TEST);
    landed(&again);
    let done = format!("{REFS_DONE}449-T1");
    let log = karo_records::features::rulings::text_at(&fx.root, &done, "449");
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
