// A tooling fix built in Rust inside the task being landed is recorded as landing with that task. No other route takes it: a plain
// `make arbiter-fix-done` wants the test on main, its `LAND=` runs `make land-tooling`, which refuses `rust/`, and the task's own
// landing is refused by the open fix. `LANDING=<task>` takes a fix whose files and test are committed in the clone and leaves it open
// with a pending row that names the task; a hand-in's fix has its done row.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::verbs::committed;
use super::{clone_at, open_fixes, run};

const TEST: &str = "rust/x/src/tests.rs";
const FIX: &str = "rust/x/src/x.rs";

// An open fix `ask:e1` in 999-x, whose T01 is open and T02 ticked, and the fix's file and test written but not committed.
fn fixture(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    let root = clone_at(tag);
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"ask:e1\", \"fix\": \"open\", \"tooling_fix\": \"e\"}\n",
    )
    .unwrap();
    task_files(
        &root.join("specs/open/features/999-x"),
        "# Tasks\n\n- [ ] T01 a\n- [x] T02 b\n",
    );
    std::fs::create_dir_all(root.join("rust/x/src")).unwrap();
    std::fs::write(root.join(FIX), "fn x() {}\n").unwrap();
    std::fs::write(root.join(TEST), "fn t() {}\n").unwrap();
    root
}

fn done(root: &Path, extra: &[&str]) -> crate::Reply {
    let mut args = vec!["fix", "done", "ask:e1", "the fix built here", TEST];
    args.extend_from_slice(extra);
    run(root, &args)
}

// An entry for the fix in the clone's git directory, where no branch carries it: `Null` where none stands, as none should.
fn pending(root: &Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root.join(".git/arbiter-fix-landing.json")).unwrap_or_default(),
    )
    .unwrap_or(Value::Null)
}

// The rows of `feature`'s rulings under `root`, oldest first.
fn rows(root: &Path, feature: &str) -> Vec<Value> {
    karo_records::features::rulings::text(&root.join("specs/open/features").join(feature))
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

// The last row of `feature`'s log, which is the fix's, its `utc` left out; and no entry in the git directory beside it.
fn fix_row(root: &Path, feature: &str) -> Value {
    assert_eq!(pending(root), Value::Null);
    let mut row = rows(root, feature).pop().unwrap();
    row.as_object_mut().unwrap().remove("utc");
    row
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_state_in_tracked_row.
#[test]
fn a_fix_committed_with_its_task_waits_for_that_landing() {
    let root = fixture("landing");
    // not on main and no LANDING: the refusal names the route
    let r = done(&root, &[]);
    assert_eq!(r.code, 1);
    assert!(
        r.stderr
            .contains("LANDING=<the task> FILES=\"<the fix's files>\""),
        "{}",
        r.stderr
    );
    // the fix's files and test committed as they stand, first
    let r = done(&root, &["--landing", "T01", "--files", FIX]);
    assert_eq!(r.code, 1);
    assert!(
        r.stderr
            .contains(&format!("{FIX} is not committed as it stands")),
        "{}",
        r.stderr
    );
    committed(&root, FIX);
    committed(&root, TEST);
    for (extra, said) in [
        (vec!["--landing", "T01"], "FILES= names the fix's files"),
        (
            vec!["--landing", "T09", "--files", FIX],
            "T09 is no open task of 999-x",
        ),
        (
            vec!["--landing", "T01", "--files", FIX, "--feature", "998"],
            "no feature 998 under specs/",
        ),
    ] {
        let r = done(&root, &extra);
        assert_eq!(r.code, 1, "{extra:?}: {}", r.stderr);
        assert!(r.stderr.contains(said), "{extra:?}: {}", r.stderr);
    }
    let r = run(
        &root,
        &[
            "fix",
            "declined",
            "ask:e1",
            "it overhauls things",
            "--landing",
            "T01",
        ],
    );
    assert!(
        r.stderr.contains("LANDING= settles a fix that is done"),
        "{}",
        r.stderr
    );
    let r = done(&root, &["--bogus", "x"]);
    assert_eq!(r.code, 2, "{}", r.stderr);
    // pending: no done row, the fix still open, its pending row in the tracked log naming its task, no entry in the git directory
    let r = done(
        &root,
        &["--landing", "T01", "--files", FIX, "--feature", "999"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "arbiter-fix-done: 1 fix(es) pending - ask:e1: each a pending row naming 999 T01, beside its ruling in this tree for its filing onto staging; done where that task's hand-in is (486 T11)\n"
    );
    assert_eq!(open_fixes(&root.join("specs/open/features/999-x")).len(), 1);
    assert_eq!(
        fix_row(&root, "999-x"),
        json!({"fix_of": "ask:e1", "status": "pending", "note": "the fix built here", "test": TEST, "task": "999 T01"})
    );
}

// The task's own hand-in records the fix where it stands uncommitted, the hand-in's commit carrying it.
fn at_hand_in(root: &Path, trigger: &str, note: &str, test: &str) -> Result<(), String> {
    let rooted = karo_text::env::Rooted::with(root, &[]);
    let files = [FIX.to_owned(), TEST.to_owned()];
    crate::arbiter::pend_at_hand_in(&rooted, trigger, (note, test), ("999", "T01"), &files)
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_state_in_tracked_row.
#[test]
fn a_hand_in_pends_a_fix_that_stands_uncommitted_in_its_tree() {
    let root = fixture("landing-hand-in");
    // each refusal of the landing form but the committed one, in its words
    for (trigger, note, test, said) in [
        (
            "ask:e9",
            "the fix built here",
            TEST,
            "ask:e9 has no open tooling fix in 999-x",
        ),
        (
            "ask:e1",
            "short",
            TEST,
            "the NOTE (or REASON) needs two words",
        ),
        (
            "ask:e1",
            "read-only",
            FIX,
            "is not a file under tests/ or a Rust crate's tests",
        ),
    ] {
        let why = at_hand_in(&root, trigger, note, test).unwrap_err();
        assert!(why.contains(said), "{why}");
        assert_eq!(pending(&root), Value::Null);
        assert_eq!(rows(&root, "999-x").len(), 1);
    }
    // a ticked task settles a committed fix at once, never a hand-in's, which stands uncommitted
    let rooted = karo_text::env::Rooted::with(&root, &[]);
    let said = ("the fix built here", TEST);
    let why =
        crate::arbiter::pend_at_hand_in(&rooted, "ask:e1", said, ("999", "T02"), &[FIX.to_owned()])
            .unwrap_err();
    assert!(
        why.contains("T02 of 999-x is ticked - a hand-in's fix is kept on the open task it builds, its hand-in writing its done row"),
        "{why}"
    );
    assert_eq!(open_fixes(&root.join("specs/open/features/999-x")).len(), 1);
    assert_eq!(
        at_hand_in(&root, "ask:e1", "the fix built here", TEST),
        Ok(())
    );
    // its done row, naming the task, in the tree for the hand-in's commit: the fix is done here, with no entry in the git directory
    assert!(open_fixes(&root.join("specs/open/features/999-x")).is_empty());
    let row = json!({"fix_of": "ask:e1", "status": "done", "note": "the fix built here", "test": TEST, "task": "999 T01"});
    assert_eq!(fix_row(&root, "999-x"), row);
    // a rerun after a refused first pass finds its row standing: nothing written twice
    assert_eq!(
        at_hand_in(&root, "ask:e1", "the fix built here", TEST),
        Ok(())
    );
    assert_eq!(rows(&root, "999-x").len(), 2);
    // ...but another task's hand-in of it, the fix done, is refused
    let rooted = karo_text::env::Rooted::with(&root, &[]);
    let other = crate::arbiter::pend_at_hand_in(&rooted, "ask:e1", said, ("999", "T03"), &[]);
    assert!(other.unwrap_err().contains("no open tooling fix"));
}

// [`fixture`] with the fix committed and a second feature, 998-y, whose T05 is open and T06 ticked (archived): the fix's ruling
// stands in 999-x, its task in 998-y.
fn across(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    let root = fixture(tag);
    committed(&root, FIX);
    committed(&root, TEST);
    std::fs::create_dir_all(root.join("specs/open/features/998-y")).unwrap();
    task_files(
        &root.join("specs/open/features/998-y"),
        "# Tasks\n\n- [ ] T05 open\n",
    );
    std::fs::write(
        root.join("specs/open/features/998-y/tasks-done.md"),
        "# Done\n\n- [x] T06 ticked\n",
    )
    .unwrap();
    root
}

// `F=` names the task's feature, and is easily given as the ruling's: the refusal says where the task is open, and
// `LANDING=<feature>:<task>` names the two in one word.
#[test]
fn landing_names_another_features_task() {
    let root = across("landing-across");
    // F= the ruling's feature, by its whole directory name: the refusal names where the task is open, and the form that lands it
    let r = done(
        &root,
        &["--landing", "T05", "--files", FIX, "--feature", "999-x"],
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("T05 is no open task of 999-x - LANDING= names the task whose hand-in carries the fix, F= the task's own feature, not the ruling's: T05 is open in 998-y (LANDING=998-y:T05)"), "{}", r.stderr);
    // the feature named twice, differently
    let r = done(
        &root,
        &["--landing", "998:T05", "--files", FIX, "--feature", "999"],
    );
    assert_eq!(r.code, 1);
    assert!(
        r.stderr.contains(
            "LANDING=998:T05 names feature 998 and F=999 another - name the task's feature once"
        ),
        "{}",
        r.stderr
    );
    // <feature>:<task>: pending on 998-y's T05, its done row due in 999-x, the ruling's
    let r = done(&root, &["--landing", "998:T05", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("a pending row naming 998 T05"),
        "{}",
        r.stdout
    );
    let row = fix_row(&root, "999-x");
    assert_eq!(
        (&row["status"], &row["task"]),
        (&json!("pending"), &json!("998 T05"))
    );
    assert_eq!(open_fixes(&root.join("specs/open/features/999-x")).len(), 1);
}

// `F=` and `LANDING=`'s feature are each resolved to a directory before they are compared, so one feature named by its number in one
// and by its directory in the other (`F=998-y LANDING=998:T05`) is not refused as two.
#[test]
fn landing_and_f_name_one_feature_two_ways() {
    for (tag, landing, feature) in [
        ("landing-two-ways-a", "998:T05", "998-y"),
        ("landing-two-ways-b", "998-y:T05", "998"),
    ] {
        let root = across(tag);
        let r = done(
            &root,
            &["--landing", landing, "--files", FIX, "--feature", feature],
        );
        assert_eq!(r.code, 0, "{landing} F={feature}: {}", r.stderr);
        let row = fix_row(&root, "999-x");
        assert_eq!(
            (&row["status"], &row["task"]),
            (&json!("pending"), &json!("998 T05"))
        );
    }
}

// Catches a fix ruled with the standalone tasks found by no command where another feature is the active one, its rerun refused, and the
// refusal of `F=` silent on a standalone task.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_state_in_tracked_row.
#[test]
fn a_fix_ruled_with_the_standalone_tasks_is_found_and_so_is_one_of_them() {
    let root = across("landing-alone");
    let home = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        home.join("arbiter.jsonl"),
        "{\"trigger\": \"ask:s7\", \"fix\": \"open\", \"tooling_fix\": \"e\"}\n",
    )
    .unwrap();
    let task = "---\nid: S7\ntitle: the fix\ntype: Lane\n---\n\ntext\n";
    std::fs::write(home.join("S7.md"), task).unwrap();
    // listed among the open ones
    let none = run(&root, &["fix", "done", "ask:none", "a note here"]);
    assert!(
        none.stderr.contains("open now: ask:e1, ask:s7"),
        "{}",
        none.stderr
    );
    // the hint names the standalone task, and the form it gives is taken
    let r = done(&root, &["--landing", "S7", "--files", FIX]);
    assert!(
        r.stderr
            .contains("S7 is open in standalone-tasks (LANDING=standalone-tasks:S7)"),
        "{}",
        r.stderr
    );
    let r = done(&root, &["--landing", "standalone-tasks:S7", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(fix_row(&root, "999-x")["task"], "standalone S7");
    // the hand-in finds the fix, and its rerun the row that the first pass left
    at_hand_in(&root, "ask:s7", "the fix built here", TEST).unwrap();
    let named = |row: &Value| (row["fix_of"].clone(), row["task"].clone());
    let alone = karo_records::features::rulings::text(&home);
    let last: Value = serde_json::from_str(alone.lines().last().unwrap()).unwrap();
    assert_eq!(named(&last), (json!("ask:s7"), json!("999 T01")));
    let settled = "{\"fix_of\": \"ask:s7\", \"status\": \"done\", \"task\": \"999 T01\"}\n";
    std::fs::write(home.join("arbiter.jsonl"), settled).unwrap();
    assert_eq!(
        at_hand_in(&root, "ask:s7", "the fix built here", TEST),
        Ok(())
    );
}

// A fix whose task is already ticked is settled at once: its done row is written to the ruling's feature and names the tick. Refused,
// it would stay open with nothing left to land it.
#[test]
fn landing_on_a_ticked_task_settles_the_fix_now() {
    let root = across("landing-ticked");
    let r = done(&root, &["--landing", "998:T05", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let r = done(&root, &["--landing", "998:T06", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "arbiter-fix-done: 1 fix(es) settled - ask:e1: 998-y T06 is ticked, its done row written beside its ruling in feature 999\n"
    );
    assert!(open_fixes(&root.join("specs/open/features/999-x")).is_empty());
    let log = karo_records::features::rulings::text(&root.join("specs/open/features/999-x"));
    let row: Value = serde_json::from_str(log.lines().last().unwrap()).unwrap();
    assert_eq!(row["fix_of"], "ask:e1");
    assert_eq!(row["status"], "done");
    assert_eq!(row["note"], "the fix built here (ticked with 998-y T06)");
    assert_eq!(row["test"], TEST);
    assert_eq!(row["task"], "998 T06");
    assert_eq!(pending(&root), Value::Null);
    // settled once: asked again, there is no open fix to settle
    let r = done(&root, &["--landing", "T02", "--files", FIX]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no open tooling fix"), "{}", r.stderr);
}

// A pool tree `<root>/<name>` of the clone `root`: its `.git` file naming a worktree of the clone's git directory, holding the
// active feature 999-x with T01 open and the fix's test - and no 998-y, the directory `make file-staged` held back.
fn pool_of(root: &Path, name: &str) -> PathBuf {
    let tree = root.join(name);
    let gitdir = root.join(".git/worktrees").join(name);
    std::fs::create_dir_all(&gitdir).unwrap();
    std::fs::write(gitdir.join("commondir"), "../..\n").unwrap();
    for (rel, text) in [
        (".git", format!("gitdir: {}\n", gitdir.display())),
        (
            ".tooling/feature.json",
            r#"{"feature_directory": "specs/open/features/999-x"}"#.to_owned(),
        ),
        (
            "specs/open/features/999-x/tasks/F999.T01.md",
            "---\nid: F999.T01\ntitle: a\ntype: Lane\n---\n\nWhy.\n".to_owned(),
        ),
        (TEST, "fn t() {}\n".to_owned()),
    ] {
        let p = tree.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    tree
}

// A ruling may stand in a feature that `make file-staged` held back, for that very open fix, so that its row is in the clone alone and
// a pool tree at staging's tip has no such feature. The hand-in finds the ruling in the clone and names its home, and refuses with the
// route to take, because its done row cannot ride a commit whose tree lacks that home.
#[test]
fn a_hand_in_finds_a_ruling_held_back_in_the_clone_and_names_its_route() {
    let root = clone_at("landing-held-home");
    std::fs::create_dir_all(root.join("specs/open/features/998-y")).unwrap();
    std::fs::write(
        root.join("specs/open/features/998-y/arbiter.jsonl"),
        "{\"trigger\": \"ask:h1\", \"fix\": \"open\", \"tooling_fix\": \"h\"}\n",
    )
    .unwrap();
    let pool = pool_of(&root, "pool");
    let rooted = karo_text::env::Rooted::with(&pool, &[]);
    let said = ("the fix built here", TEST);
    let files = [TEST.to_owned()];
    // found in the clone, and refused: its done row cannot ride the hand-in's commit, whose tree has no 998-y, and the route is named
    let why = crate::arbiter::pend_at_hand_in(&rooted, "ask:h1", said, ("999", "T01"), &files);
    let why = why.unwrap_err();
    assert!(why.contains("ask:h1's ruling stands in 998-y, a feature directory make file-staged held back from staging, so its done row cannot ride this hand-in's commit (486 T11): the fix stays open until 998-y stands on staging (make file-staged files it once nothing holds it back), then a hand-in with ARBITER_FIX= carries its done row with the work; where 998-y is held back for this very fix, the session asks the round arbiter (make arbiter-ask)"), "{why}");
    // nothing written: the fix open in the clone, no row, no entry
    assert_eq!(rows(&root, "998-y").len(), 1);
    assert_eq!(pending(&root), Value::Null);
    // a trigger the clone holds open nowhere is refused
    let why = crate::arbiter::pend_at_hand_in(&rooted, "ask:h9", said, ("999", "T01"), &files);
    assert!(why
        .unwrap_err()
        .contains("ask:h9 has no open tooling fix in 999-x"));
}
