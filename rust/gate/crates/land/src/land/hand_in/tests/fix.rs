//! RED FIRST (461 T144): a builder's task holds the round arbiter's tooling fix, made in `rust/`. Observed 2026-11-28 (461 T125): the
//! hand-in's first pass refused the open fix, `make arbiter-fix-done LANDING=` wanted the fix committed, and a builder makes no
//! commit by hand in a pool tree - so the session carried it by hand. The hand-in takes the fix and keeps it pending on its task.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_shared::builder_pool;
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
    run(&args, tree, "449 T1: the work", "", &CLONE, &|a| {
        pass_with(&fx.land, Some(&fix), a)
    })
}

#[test]
fn a_hand_in_given_the_arbiter_s_fix_keeps_it_pending_on_its_task_for_the_landing() {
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
    // named: pending on the hand-in's task in the clone's git directory, its files the hand-in's delta, and the hand-in commits
    let said = handed_in_with(&fx, &tree, FIX_TEST);
    landed(&said);
    has(
        &said.stdout,
        &format!(
            "arbiter-fix: ask:449-old is no longer pending on 449-x T1 - {} hands the task in, and the hand-in that asked it in another tree never ended; ",
            tree.display()
        ),
    );
    let kept = std::fs::read_to_string(fx.root.join(PENDING)).unwrap();
    let kept: Value = serde_json::from_str(&kept).unwrap();
    // (461 T151) the one entry, tied to the hand-in's commit and to no tree: the landing that holds that commit settles it
    assert_eq!(kept.as_array().map(Vec::len), Some(1));
    let done = git(&fx.root, &["rev-parse", &format!("{REFS_DONE}449-T1")]);
    assert_eq!(kept[0]["commit"], done.trim());
    assert!(kept[0].get("tree").is_none(), "{kept}");
    let read = [&kept[0]["trigger"], &kept[0]["feature"], &kept[0]["task"]];
    assert_eq!(read, ["ask:449-fix", "449-x", "T1"]);
    assert_eq!(
        kept[0]["files"],
        serde_json::json!(["rust/held.rs", FIX_TEST])
    );
    // no done row: the fix is still open on the commit, the landing's to settle
    let log = git(
        &fx.root,
        &[
            "show",
            &format!("{REFS_DONE}449-T1:specs/449-x/arbiter.jsonl"),
        ],
    );
    assert!(!log.contains("fix_of"), "{log}");
}

/// RED FIRST (461 T151, raised by T144's plan review, 2026-11-28): the entry is written before the first pass and kept across a
/// refusal, so a builder that gave the form and never handed in - its tree released - left an entry the task's NEXT hand-in was
/// excused by and its landing would settle, with the first builder's note and test, for work that never landed. The entry is the
/// hand-in's that wrote it: it goes with the tree's release, said in one line, and the next hand-in meets the open fix.
#[test]
fn a_fix_kept_by_a_hand_in_that_never_ends_goes_with_its_tree_s_release() {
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
    // the form given, the pass refusing for another reason: the entry stands, this tree's, and its rerun is excused without the form
    let args = ["T1".to_owned(), "449".to_owned()];
    let fix = Fix {
        triggers: "ask:449-fix".to_owned(),
        note: "the thing built".to_owned(),
        test: FIX_TEST.to_owned(),
    };
    let refused = run(&args, &tree, "449 T1: the work", "", &CLONE, &|a| {
        let mut reasons = pass_with(&fx.land, Some(&fix), a);
        reasons.push("another reason".to_owned());
        reasons
    });
    refused_by_the_first_pass(&fx, &refused, "another reason");
    assert!(!refused.stderr.contains("tooling fix is open"));
    assert!(fx.root.join(PENDING).exists());
    // the builder never hands in: its tree is released, and the entry goes with it, said
    let freed = l7r_gate_task::builder_tree::cli(
        &["release".to_owned(), "T1".to_owned(), "449".to_owned()],
        &tree,
    );
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    has(
        &freed.stdout,
        &format!(
            "arbiter-fix: ask:449-fix is no longer pending on 449-x T1 - {} was released with the hand-in that asked it never ended; the hand-in that carries the fix names it again (ARBITER_FIX=, NOTE=, TEST=)\n",
            tree.display()
        ),
    );
    assert!(!fx.root.join(PENDING).exists());
    // the task's next builder, in the tree again, meets the open fix: nothing excuses it
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "449".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&fx.root.join(".git"), &[held]).unwrap();
    let next = handed_in(&fx, &tree);
    refused_by_the_first_pass(&fx, &next, "the round arbiter's tooling fix is open");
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
