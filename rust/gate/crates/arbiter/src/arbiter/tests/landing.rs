//! RED FIRST (feature 451 T182): a tooling fix built in Rust inside the task being landed is recorded as landing with that task. Observed
//! 2026-11-23 (451 T177, `ask:guard-wordings-sleep-and-slot`): `make arbiter-fix-done` wanted the test on main, `LAND=` runs `make
//! land-tooling`, which rightly refuses `rust/`, and the task's own `make land` was refused by the open fix. `LANDING=<task>` takes a fix
//! whose files and test are committed in the clone, writes no done row, and leaves it pending on that task - since 486 T11 its pending row
//! in the tracked log, a hand-in's fix its done row, the clone's git-directory entry retired.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::verbs::committed;
use super::{clone_at, open_fixes, run};

const TEST: &str = "rust/x/src/tests.rs";
const FIX: &str = "rust/x/src/x.rs";

/// An open fix `ask:e1` in 999-x, whose T01 is open and T02 ticked, and the fix's file and test written but not committed.
fn fixture(tag: &str) -> l7r_shared::tempdir::Held<PathBuf> {
    let root = clone_at(tag);
    std::fs::write(
        root.join("specs/999-x/arbiter.jsonl"),
        "{\"trigger\": \"ask:e1\", \"fix\": \"open\", \"tooling_fix\": \"e\"}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("specs/999-x/tasks.md"),
        "# Tasks\n\n- [ ] T01 a\n- [x] T02 b\n",
    )
    .unwrap();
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

/// The clone's git-directory entries `pend_fix` kept before 486 T11 retired them: `Null` where none stands.
fn pending(root: &Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root.join(".git/arbiter-fix-landing.json")).unwrap_or_default(),
    )
    .unwrap_or(Value::Null)
}

/// The rows of `feature`'s `arbiter.jsonl` under `root`, oldest first.
fn rows(root: &Path, feature: &str) -> Vec<Value> {
    let log = root.join("specs").join(feature).join("arbiter.jsonl");
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The last row of `feature`'s log: the fix's row, its `utc` left out; and no git-directory entry beside it (486 T11).
fn fix_row(root: &Path, feature: &str) -> Value {
    assert_eq!(pending(root), Value::Null);
    let mut row = rows(root, feature).pop().unwrap();
    row.as_object_mut().unwrap().remove("utc");
    row
}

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
    // pending: no done row, the fix still open, its PENDING ROW in the tracked log naming its task (486 T11), no git-directory entry
    let r = done(
        &root,
        &["--landing", "T01", "--files", FIX, "--feature", "999"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "arbiter-fix-done: 1 fix(es) pending - ask:e1: each a pending row naming 999 T01, in this tree's arbiter.jsonl for its filing onto staging; done where that task's hand-in is (486 T11)\n"
    );
    assert_eq!(open_fixes(&root.join("specs/999-x")).len(), 1);
    assert_eq!(
        fix_row(&root, "999-x"),
        json!({"fix_of": "ask:e1", "status": "pending", "note": "the fix built here", "test": TEST, "task": "999 T01"})
    );
}

/// 461 T144: the task's own hand-in pends the fix where it stands uncommitted, the hand-in's commit carrying it.
fn at_hand_in(root: &Path, trigger: &str, note: &str, test: &str) -> Result<(), String> {
    let rooted = l7r_shared::env::Rooted::with(root, &[]);
    let files = [FIX.to_owned(), TEST.to_owned()];
    crate::arbiter::pend_at_hand_in(&rooted, trigger, (note, test), ("999", "T01"), &files)
}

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
            "the fix built here",
            FIX,
            "is not a file under tests/ or a Rust crate's tests",
        ),
    ] {
        let why = at_hand_in(&root, trigger, note, test).unwrap_err();
        assert!(why.contains(said), "{why}");
        assert_eq!(pending(&root), Value::Null);
        assert_eq!(rows(&root, "999-x").len(), 1);
    }
    // 477 T250: a ticked task settles a committed fix at once, never a hand-in's, which stands uncommitted
    let rooted = l7r_shared::env::Rooted::with(&root, &[]);
    let said = ("the fix built here", TEST);
    let why =
        crate::arbiter::pend_at_hand_in(&rooted, "ask:e1", said, ("999", "T02"), &[FIX.to_owned()])
            .unwrap_err();
    assert!(
        why.contains("T02 of 999-x is ticked - a hand-in's fix is kept on the open task it builds, its hand-in writing its done row"),
        "{why}"
    );
    assert_eq!(open_fixes(&root.join("specs/999-x")).len(), 1);
    assert_eq!(
        at_hand_in(&root, "ask:e1", "the fix built here", TEST),
        Ok(())
    );
    // 486 T11: its DONE row, naming the task, in the tree for the hand-in's commit - the fix done here, no git-directory entry
    assert!(open_fixes(&root.join("specs/999-x")).is_empty());
    let row = json!({"fix_of": "ask:e1", "status": "done", "note": "the fix built here", "test": TEST, "task": "999 T01"});
    assert_eq!(fix_row(&root, "999-x"), row);
    // a rerun after a refused first pass finds its row standing: nothing written twice
    assert_eq!(
        at_hand_in(&root, "ask:e1", "the fix built here", TEST),
        Ok(())
    );
    assert_eq!(rows(&root, "999-x").len(), 2);
    // ...but another task's hand-in of it, the fix done, is refused as before
    let rooted = l7r_shared::env::Rooted::with(&root, &[]);
    let other = crate::arbiter::pend_at_hand_in(&rooted, "ask:e1", said, ("999", "T03"), &[]);
    assert!(other.unwrap_err().contains("no open tooling fix"));
}

/// [`fixture`] with the fix committed and a second feature, 998-y, whose T05 is open and T06 ticked (archived): the fix's ruling
/// stands in 999-x, its task in 998-y.
fn across(tag: &str) -> l7r_shared::tempdir::Held<PathBuf> {
    let root = fixture(tag);
    committed(&root, FIX);
    committed(&root, TEST);
    std::fs::create_dir_all(root.join("specs/998-y")).unwrap();
    std::fs::write(
        root.join("specs/998-y/tasks.md"),
        "# Tasks\n\n- [ ] T05 open\n",
    )
    .unwrap();
    std::fs::write(
        root.join("specs/998-y/tasks-done.md"),
        "# Done\n\n- [x] T06 ticked\n",
    )
    .unwrap();
    root
}

/// RED FIRST (477 T250): `ask:report-over-size-bar`'s ruling stands in 484 and its fix was 477 T245. `LANDING=T245 F=484` was refused
/// "T245 is no open task of 484" with no word that F= names the TASK's feature; `LANDING=<feature>:<task>` names it in one word.
#[test]
fn landing_names_another_features_task() {
    let root = across("landing-across");
    // F= the ruling's feature, by its whole directory name: the refusal names where the task is open, and the form that lands it
    let r = done(
        &root,
        &["--landing", "T05", "--files", FIX, "--feature", "999-x"],
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("T05 is no open task of 999-x - LANDING= names the task whose make land carries the fix, F= the task's own feature, not the ruling's: T05 is open in 998-y (LANDING=998-y:T05)"), "{}", r.stderr);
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
    assert_eq!(open_fixes(&root.join("specs/999-x")).len(), 1);
}

/// RED FIRST (477 T259, tier finding f422): `F=` and `LANDING=`'s feature were compared as written, so one feature named by its
/// number in one and its directory in the other (`F=998-y LANDING=998:T05`) was refused as two. Both resolve to their directory first.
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

/// RED FIRST (477 T250): a fix whose task is already ticked - 477 T245 was, so `LANDING=T245 F=477` too was refused and the fix
/// stayed open in 484 until its test reached main - is settled at once: its done row written to the ruling's feature, naming the
/// tick, as a hand tick settles one pending (477 T204), and any entry pending for it forgotten.
#[test]
fn landing_on_a_ticked_task_settles_the_fix_now() {
    let root = across("landing-ticked");
    let r = done(&root, &["--landing", "998:T05", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let r = done(&root, &["--landing", "998:T06", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "arbiter-fix-done: 1 fix(es) settled - ask:e1: 998-y T06 is ticked, its done row written to specs/999-x/arbiter.jsonl\n"
    );
    assert!(open_fixes(&root.join("specs/999-x")).is_empty());
    let log = std::fs::read_to_string(root.join("specs/999-x/arbiter.jsonl")).unwrap();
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

/// A pool tree `<root>/<name>` of the clone `root`: its `.git` file naming a worktree of the clone's git directory, holding the
/// active feature 999-x with T01 open and the fix's test - and no 998-y, the directory `make file-staged` held back.
fn pool_of(root: &Path, name: &str) -> PathBuf {
    let tree = root.join(name);
    let gitdir = root.join(".git/worktrees").join(name);
    std::fs::create_dir_all(&gitdir).unwrap();
    std::fs::write(gitdir.join("commondir"), "../..\n").unwrap();
    for (rel, text) in [
        (".git", format!("gitdir: {}\n", gitdir.display())),
        (
            ".specify/feature.json",
            r#"{"feature_directory": "specs/999-x"}"#.to_owned(),
        ),
        (
            "specs/999-x/tasks.md",
            "# Tasks\n\n- [ ] T01 a\n".to_owned(),
        ),
        (TEST, "fn t() {}\n".to_owned()),
    ] {
        let p = tree.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    tree
}

/// RED FIRST (477 T254, the remainder of T250): `ask:report-over-size-bar`'s ruling stood in 484, a closed feature `make file-staged`
/// held back for that very open fix, so its `arbiter.jsonl` row was the clone's alone (d1a44b8f3d); 477 T245's pool tree at
/// staging's tip had no 484, and `make builder-done ARBITER_FIX=` was refused "no open tooling fix in 477". The ruling a pool tree
/// lacks is read from the clone, its home named as ever - and since 486 T11 the hand-in refused, naming the route, as its done row
/// cannot ride a commit whose tree lacks the home.
#[test]
fn a_hand_in_finds_a_ruling_held_back_in_the_clone_and_names_its_route() {
    let root = clone_at("landing-held-home");
    std::fs::create_dir_all(root.join("specs/998-y")).unwrap();
    std::fs::write(
        root.join("specs/998-y/arbiter.jsonl"),
        "{\"trigger\": \"ask:h1\", \"fix\": \"open\", \"tooling_fix\": \"h\"}\n",
    )
    .unwrap();
    let pool = pool_of(&root, "pool");
    let rooted = l7r_shared::env::Rooted::with(&pool, &[]);
    let said = ("the fix built here", TEST);
    let files = [TEST.to_owned()];
    // found in the clone, and refused (486 T11): its done row cannot ride the hand-in's commit, whose tree has no 998-y - the route named
    let why = crate::arbiter::pend_at_hand_in(&rooted, "ask:h1", said, ("999", "T01"), &files);
    let why = why.unwrap_err();
    assert!(why.contains("ask:h1's ruling stands in 998-y, a feature directory make file-staged held back from staging, so its done row cannot ride this hand-in's commit (486 T11): the fix stays open until 998-y stands on staging (make file-staged files it once nothing holds it back), then a hand-in with ARBITER_FIX= carries its done row with the work; where 998-y is held back for this very fix, the session asks the round arbiter (make arbiter-ask)"), "{why}");
    // nothing written: the fix open in the clone, no row, no entry
    assert_eq!(rows(&root, "998-y").len(), 1);
    assert_eq!(pending(&root), Value::Null);
    // a trigger the clone holds open nowhere is refused as before
    let why = crate::arbiter::pend_at_hand_in(&rooted, "ask:h9", said, ("999", "T01"), &files);
    assert!(why
        .unwrap_err()
        .contains("ask:h9 has no open tooling fix in 999-x"));
}
