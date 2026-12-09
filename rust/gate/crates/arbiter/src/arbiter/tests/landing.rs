//! RED FIRST (feature 451 T182): a tooling fix built in Rust inside the task being landed is recorded as landing with that task. Observed
//! 2026-11-23 (451 T177, `ask:guard-wordings-sleep-and-slot`): `make arbiter-fix-done` wanted the test on main, `LAND=` runs `make
//! land-tooling`, which rightly refuses `rust/`, and the task's own `make land` was refused by the open fix. `LANDING=<task>` takes a fix
//! whose files and test are committed in the clone, writes no done row, and leaves it pending for that task's landing to settle.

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

fn pending(root: &Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(root.join(".git/arbiter-fix-landing.json")).unwrap_or_default(),
    )
    .unwrap_or(Value::Null)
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
    // pending: no done row, the fix still open, its entry kept for the landing
    let r = done(
        &root,
        &["--landing", "T01", "--files", FIX, "--feature", "999"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "arbiter-fix-done: 1 fix(es) pending - ask:e1: each settles as `make land F=999-x T=T01` pushes, its done row in that landing's tick commit\n"
    );
    assert_eq!(open_fixes(&root.join("specs/999-x")).len(), 1);
    let got = pending(&root);
    let entry = &got[0];
    assert_eq!(entry["trigger"], "ask:e1");
    assert_eq!(entry["feature"], "999-x");
    assert_eq!(entry["task"], "T01");
    assert_eq!(entry["home"], "999-x");
    assert_eq!(entry["test"], TEST);
    assert_eq!(entry["files"], json!([FIX]));
    assert_eq!(entry["note"], "the fix built here");
    // 461 T151: tied to the commit its files stand in (here HEAD, the test's own commit; 477 T172) - the landing that holds it settles it
    let head = l7r_gate_core::ci::fixtures::git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(entry["commit"], head.trim());
    assert!(entry.get("tree").is_none());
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
    }
    // 477 T250: a ticked task settles a committed fix at once, never a hand-in's, which stands uncommitted
    let rooted = l7r_shared::env::Rooted::with(&root, &[]);
    let said = ("the fix built here", TEST);
    let why =
        crate::arbiter::pend_at_hand_in(&rooted, "ask:e1", said, ("999", "T02"), &[FIX.to_owned()])
            .unwrap_err();
    assert!(
        why.contains("T02 of 999-x is ticked - a hand-in's fix is kept on the open task"),
        "{why}"
    );
    assert_eq!(open_fixes(&root.join("specs/999-x")).len(), 1);
    assert_eq!(
        at_hand_in(&root, "ask:e1", "the fix built here", TEST),
        Ok(())
    );
    // nothing committed, no done row: the entry as LANDING= keeps one, its files the hand-in's delta
    assert_eq!(open_fixes(&root.join("specs/999-x")).len(), 1);
    let got = pending(&root);
    let entry = &got[0];
    let read = (&entry["trigger"], &entry["feature"], &entry["task"]);
    assert_eq!(read, (&json!("ask:e1"), &json!("999-x"), &json!("T01")));
    assert_eq!(entry["files"], json!([FIX, TEST]));
    assert_eq!(entry["test"], TEST);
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
        r.stdout.contains("`make land F=998-y T=T05`"),
        "{}",
        r.stdout
    );
    let entry = &pending(&root)[0];
    let read = (&entry["feature"], &entry["task"], &entry["home"]);
    assert_eq!(read, (&json!("998-y"), &json!("T05"), &json!("999-x")));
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
        let entry = &pending(&root)[0];
        let read = (&entry["feature"], &entry["task"], &entry["home"]);
        assert_eq!(read, (&json!("998-y"), &json!("T05"), &json!("999-x")));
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
    assert_eq!(pending(&root), Value::Null);
    // settled once: asked again, there is no open fix to settle
    let r = done(&root, &["--landing", "T02", "--files", FIX]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no open tooling fix"), "{}", r.stderr);
}

/// RED FIRST (477 T172): `LANDING=` run in the coordinator's tree, whose HEAD is a file-staged commit made beside staging, recorded that
/// HEAD (c8f87f3c15), which no tier holds - so the lane's first pass never carried the entry and refused 484 T11's tick
/// (`ask:t11-held-by-open-fix`, lane-313 and lane-314 landed nothing). Where staging holds the fix's own commit (the newest one at
/// HEAD that touched its files or test) the entry names it.
#[test]
fn landing_names_the_fixs_own_commit_not_a_later_head() {
    let root = fixture("landing-own-commit");
    committed(&root, FIX);
    committed(&root, TEST);
    let fix = l7r_gate_core::ci::fixtures::git(&root, &["rev-parse", "HEAD"]);
    l7r_gate_core::ci::fixtures::git(&root, &["branch", "staging", &fix]);
    // a later commit beside the fix (the coordinator's file-staged commit), touching none of its files
    std::fs::write(root.join("specs/999-x/notes.md"), "filed\n").unwrap();
    committed(&root, "specs/999-x/notes.md");
    let head = l7r_gate_core::ci::fixtures::git(&root, &["rev-parse", "HEAD"]);
    assert_ne!(head, fix);
    let r = done(&root, &["--landing", "T01", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(pending(&root)[0]["commit"], fix.trim());
}

/// REVIEW f381 (477 T172): in the coordinator's shape the fix's own commit is the clone's, which `make file-staged` copies onto
/// staging under a new subject and author time, so no tier holds it by `builder_done::holds` (d3b7946635, filed as f84f1fc690). The
/// entry names the filed copy, and a staging tree carries it.
#[test]
fn landing_in_the_coordinators_tree_names_the_copy_staging_holds() {
    let root = fixture("landing-filed");
    let git = |args: &[&str]| l7r_gate_core::ci::fixtures::git(&root, args);
    let commit = |args: &[&str]| {
        let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q"];
        all.extend_from_slice(args);
        git(&all);
    };
    git(&["add", "specs/999-x/spec.md"]);
    commit(&["-m", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    git(&["branch", "staging"]);
    // the coordinator commits the fix in the clone
    git(&["add", FIX, TEST]);
    commit(&["--date=2026-01-01T00:00:00Z", "-m", "the fix"]);
    let own = git(&["rev-parse", "HEAD"]);
    // make file-staged: an earlier filing (of the base) and the fix's, each a new commit on staging, then the clone's merge beside it
    let file = |x: &str, tree: &str| {
        let on = git(&["rev-parse", "refs/heads/staging"]);
        let subject = format!(
            "file-staged: the clone's {} filed onto staging {}, 1 feature directory held back",
            &x[..10],
            &on[..10]
        );
        let tree = format!("{tree}^{{tree}}");
        let copy = git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit-tree",
            &tree,
            "-p",
            &on,
            "-m",
            &subject,
        ]);
        git(&["update-ref", "refs/heads/staging", &copy]);
        copy
    };
    file(&base, &base);
    let filed = file(&own, &own);
    let beside = format!(
        "file-staged: the clone's {} beside staging {}",
        &own[..10],
        &filed[..10]
    );
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "merge",
        "-q",
        "--no-edit",
        "-m",
        &beside,
        "staging",
    ]);
    let r = done(&root, &["--landing", "T01", "--files", FIX]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(pending(&root)[0]["commit"], filed);
    // a staging tree carries the entry by the landing's one rule; the clone's own commit it never held
    let d = l7r_shared::tempdir::TempDir::new("gate-arbiter-staging-tree");
    let tree = std::fs::canonicalize(&d).unwrap().join("t");
    git(&[
        "worktree",
        "add",
        "-q",
        "--detach",
        &tree.to_string_lossy(),
        "staging",
    ]);
    assert!(l7r_gate_task::builder_done::holds(&tree, &filed));
    assert!(!l7r_gate_task::builder_done::holds(&tree, &own));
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
/// lacks is read from the clone, its home named as ever.
#[test]
fn a_hand_in_finds_a_ruling_held_back_in_the_clone() {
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
    let got = crate::arbiter::pend_at_hand_in(&rooted, "ask:h1", said, ("999", "T01"), &files);
    assert_eq!(got, Ok(()));
    let entry = &pending(&root)[0];
    let read = (&entry["feature"], &entry["task"], &entry["home"]);
    assert_eq!(read, (&json!("999-x"), &json!("T01"), &json!("998-y")));
    assert_eq!(entry["tree"], json!(pool.to_string_lossy()));
    // still open in the clone: the landing writes its done row
    assert_eq!(open_fixes(&root.join("specs/998-y")).len(), 1);
    // a trigger the clone holds open nowhere is refused as before
    let why = crate::arbiter::pend_at_hand_in(&rooted, "ask:h9", said, ("999", "T01"), &files);
    assert!(why
        .unwrap_err()
        .contains("ask:h9 has no open tooling fix in 999-x"));
}
