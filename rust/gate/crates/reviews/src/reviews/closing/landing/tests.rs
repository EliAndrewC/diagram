//! A fix pending on its landing (feature 451 T182): the hold it lifts, the rows it writes, put back and forgotten. The landing's own
//! flow - T177's sequence, a fix carried into the tick commit - is the `land` crate's test (`land/tests/fix.rs`).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::super::tests::{dir, put};
use super::super::open_fixes;
use super::{
    add, built_on, fix_hold_landing, forget, kept, of, pending, refiled, released, settle_landing,
    settle_ticked, waiting, Ticked, MAIN, PENDING,
};

/// `t` of 200-a, as a landing of it ticks them.
fn mine(t: &[&str]) -> Vec<Ticked> {
    t.iter()
        .map(|s| ("200-a".to_owned(), (*s).to_owned()))
        .collect()
}

fn tasks(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

/// A landing whose HEAD holds no commit asked of it.
fn none(_: &Path, _: &str, _: &str) -> bool {
    false
}

/// Every task is the one a hand-in hands in.
fn any(_: &str, _: &str) -> bool {
    true
}

/// A clone with open fixes `t1` and `t2` in 200-a, its log's last line unterminated.
fn clone(tag: &str) -> l7r_shared::tempdir::Held<PathBuf> {
    let root = dir(tag);
    std::fs::create_dir_all(root.join(".git")).unwrap();
    put(
        &root,
        "specs/200-a/arbiter.jsonl",
        &format!(
            "{}\n{}",
            json!({"trigger": "t1", "fix": "open", "tooling_fix": "one"}),
            json!({"trigger": "t2", "fix": "open", "tooling_fix": "two"})
        ),
    );
    root
}

fn entry(trigger: &str, task: &str, home: &str) -> Value {
    json!({"trigger": trigger, "feature": "200-a", "task": task, "home": home, "note": format!("{trigger} built"), "test": "tests/t.sh"})
}

fn log(root: &Path) -> String {
    std::fs::read_to_string(root.join("specs/200-a/arbiter.jsonl")).unwrap()
}

#[test]
fn a_pending_fix_lifts_its_landing_s_hold_and_settles_as_it_lands() {
    let root = clone("landing-hold");
    let a = root.join("specs/200-a");
    assert!(pending(&root).is_empty());
    let hold = fix_hold_landing(&a, &root, &mine(&["T1"]), &none);
    let both = hold.contains("    t1: one\n") && hold.contains("    t2: two\n");
    assert!(both, "{hold}");
    assert!(hold.contains("LANDING=<the task>"), "{hold}");
    add(&root, json!({"trigger": "t1", "note": "replaced"})).unwrap();
    add(&root, entry("t1", "T1", "200-a")).unwrap();
    add(&root, entry("t9", "T1", "201-gone")).unwrap();
    assert_eq!(pending(&root).len(), 2);
    let hold = fix_hold_landing(&a, &root, &mine(&["T1"]), &none);
    let t2_alone = !hold.contains("t1:") && hold.contains("    t2: two\n");
    assert!(t2_alone, "{hold}");
    assert!(fix_hold_landing(&a, &root, &mine(&["T2"]), &none).contains("    t1: one\n"));
    add(&root, entry("t2", "T1", "200-a")).unwrap();
    assert_eq!(fix_hold_landing(&a, &root, &mine(&["T1"]), &none), "");
    let before = log(&root);
    let settled = settle_landing(&root, &a, &mine(&["T1"]), "2026-11-23T00:00:00Z", &none).unwrap();
    assert_eq!(settled.triggers, ["t1", "t9", "t2"]);
    assert_eq!(
        settled.rows,
        [("t1", "T1"), ("t2", "T1")].map(|(t, k)| (t.to_owned(), k.to_owned()))
    );
    assert!(open_fixes(&a).is_empty());
    let last: Value = serde_json::from_str(log(&root).lines().last().unwrap()).unwrap();
    assert_eq!(
        last,
        json!({"fix_of": "t2", "status": "done", "note": "t2 built (landed with 200-a T1)", "test": "tests/t.sh", "utc": "2026-11-23T00:00:00Z"})
    );
    assert_eq!(settled.homes.len(), 1);
    assert_eq!(
        settled.said(),
        "land: t1 settled in the tick commit (the round arbiter's tooling fix, landed with T1)\n\
         land: t2 settled in the tick commit (the round arbiter's tooling fix, landed with T1)\n"
    );
    settled.undo().unwrap();
    assert_eq!(log(&root), before);
    forget(&root, &tasks(&["t1"])).unwrap();
    assert_eq!(pending(&root).len(), 2);
    forget(&root, &settled.triggers).unwrap();
    assert!(!root.join(".git").join(PENDING).exists());
    forget(&root, &settled.triggers).unwrap();
}

#[test]
fn a_pending_file_unread_or_unwritten_is_said() {
    let root = clone("landing-unwritten");
    put(&root, &format!(".git/{PENDING}"), "not a list");
    assert!(pending(&root).is_empty());
    std::fs::remove_file(root.join(".git").join(PENDING)).unwrap();
    std::fs::create_dir(root.join(".git").join(PENDING)).unwrap();
    assert!(add(&root, entry("t1", "T1", "200-a"))
        .unwrap_err()
        .starts_with(PENDING));
    assert!(forget(&root, &[]).unwrap_err().starts_with(PENDING));
    // a log that cannot be read is said, and nothing settles
    std::fs::remove_dir(root.join(".git").join(PENDING)).unwrap();
    add(&root, entry("t1", "T1", "200-a")).unwrap();
    let a = root.join("specs/200-a");
    let settled = settle_landing(&root, &a, &mine(&["T1"]), "now", &none).unwrap();
    std::fs::remove_file(a.join("arbiter.jsonl")).unwrap();
    std::fs::create_dir(a.join("arbiter.jsonl")).unwrap();
    assert!(settled.undo().unwrap_err().starts_with(PENDING));
}

/// A pool tree of `root`: a directory whose `.git` file names a worktree of the clone's git directory.
fn tree_of(root: &Path, name: &str) -> PathBuf {
    let tree = root.join(name);
    put(root, &format!(".git/worktrees/{name}/commondir"), "../..\n");
    let gitdir = root.join(".git/worktrees").join(name);
    put(&tree, ".git", &format!("gitdir: {}\n", gitdir.display()));
    tree
}

/// `entry` as a hand-in writes it: naming its tree.
fn of_tree(trigger: &str, task: &str, tree: &Path) -> Value {
    let mut e = entry(trigger, task, "200-a");
    e["tree"] = json!(tree.to_string_lossy());
    e
}

fn rows(root: &Path, at: &Path, held: &str) -> Vec<(String, String)> {
    let a = root.join("specs/200-a");
    let settled = settle_landing(at, &a, &mine(&["T1"]), "now", &|_, r, c| {
        r == "HEAD" && c == held
    })
    .unwrap();
    settled.undo().unwrap();
    settled.rows
}

/// 461 T151: the entry a hand-in wrote is that hand-in's - read in its own tree until it ends, then only where its commit is held.
#[test]
fn a_hand_in_s_entry_is_carried_by_its_own_tree_then_by_the_landing_that_holds_its_commit() {
    let root = clone("landing-tied");
    let a = root.join("specs/200-a");
    let (b1, b2) = (tree_of(&root, "b1"), tree_of(&root, "b2"));
    add(&root, of_tree("t1", "T1", &b1)).unwrap();
    // unended: its own tree's first pass is excused, no other landing is, and none settles it
    let hold = |at: &Path, held: &str| {
        fix_hold_landing(&a, at, &mine(&["T1"]), &|_, r, c| r == "HEAD" && c == held)
    };
    assert!(!hold(&b1, "").contains("t1:"));
    assert!(hold(&root, "").contains("    t1: one\n"));
    assert!(hold(&b2, "c1").contains("    t1: one\n"));
    assert!(rows(&root, &root, "c1").is_empty());
    // ended in c1: the tree named no longer, the landing that holds c1 settles it and no other does
    assert_eq!(kept(&root, &b1, "c1", &any).unwrap(), "");
    assert_eq!(pending(&root)[0]["commit"], "c1");
    assert!(pending(&root)[0].get("tree").is_none());
    assert!(fix_hold_landing(&a, &root, &mine(&["T1"]), &none).contains("    t1: one\n"));
    assert!(hold(&b1, "").contains("    t1: one\n"));
    assert!(!hold(&root, "c1").contains("t1:"));
    assert_eq!(rows(&root, &root, "c0"), []);
    assert_eq!(
        rows(&root, &root, "c1"),
        [("t1".to_owned(), "T1".to_owned())]
    );
    // a hold's end leaves an ended entry be, and a hand-in ending with nothing of its tree's writes nothing
    assert_eq!(released(&root, &b1).unwrap(), "");
    assert_eq!(kept(&root, &b2, "c2", &any).unwrap(), "");
    assert_eq!(pending(&root)[0]["commit"], "c1");
}

/// 461 T151: a hand-in that never ended leaves nothing - its entry goes at the tree's release, or as another tree hands the task in.
#[test]
fn an_unended_hand_in_s_entry_is_dropped_at_its_tree_s_release_or_superseded_and_said() {
    let root = clone("landing-unended");
    let (b1, b2) = (tree_of(&root, "b1"), tree_of(&root, "b2"));
    add(&root, of_tree("t1", "T1", &b1)).unwrap();
    add(&root, of_tree("t2", "T2", &b1)).unwrap();
    add(&root, entry("t3", "T1", "200-a")).unwrap();
    // b2 hands T1 in: b1's unended entry on T1 goes; its entry on T2, and LANDING='s on T1, stay
    let said = kept(&root, &b2, "c2", &|f, t| f == "200-a" && t == "T1").unwrap();
    assert_eq!(
        said,
        format!("arbiter-fix: t1 is no longer pending on 200-a T1 - {} hands the task in, and the hand-in that asked it in another tree never ended; the hand-in that carries the fix names it again (ARBITER_FIX=, NOTE=, TEST=)\n", b2.display())
    );
    let left: Vec<String> = pending(&root)
        .iter()
        .map(|e| super::text(e, "trigger"))
        .collect();
    assert_eq!(left, ["t2", "t3"]);
    // b1 released: its unended entry goes, said; LANDING='s names no tree and is no pool tree's to drop
    let said = released(&root, &b1).unwrap();
    assert_eq!(
        said,
        format!("arbiter-fix: t2 is no longer pending on 200-a T2 - {} was released with the hand-in that asked it never ended; the hand-in that carries the fix names it again (ARBITER_FIX=, NOTE=, TEST=)\n", b1.display())
    );
    assert_eq!(pending(&root), [entry("t3", "T1", "200-a")]);
    assert_eq!(released(&root, &b1).unwrap(), "");
    // a file that cannot be written is said
    add(&root, of_tree("t1", "T1", &b1)).unwrap();
    let file = root.join(".git").join(PENDING);
    let mut perms = std::fs::metadata(&file).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&file, perms).unwrap();
    assert!(released(&root, &b1).unwrap_err().starts_with(PENDING));
    assert!(kept(&root, &b1, "c1", &any)
        .unwrap_err()
        .starts_with(PENDING));
    assert!(kept(&root, &b2, "c1", &any)
        .unwrap_err()
        .starts_with(PENDING));
}

/// 461 T151: a tree handed out to build on a hand-in's commit (461 T09) holds that work uncommitted, so the entry is read there
/// too; its own hand-in ties the entry to the new commit, and its release with none leaves the first commit's entry as it was.
#[test]
fn an_entry_follows_its_commit_into_the_tree_built_on_it() {
    let root = clone("landing-built-on");
    let a = root.join("specs/200-a");
    let (b1, b2) = (tree_of(&root, "b1"), tree_of(&root, "b2"));
    add(&root, of_tree("t1", "T1", &b1)).unwrap();
    kept(&root, &b1, "c1", &any).unwrap();
    built_on(&root, &b2, "c0").unwrap();
    assert!(pending(&root)[0].get("tree").is_none());
    built_on(&root, &b2, "c1").unwrap();
    let hold = |at: &Path, held: &str| {
        fix_hold_landing(&a, at, &mine(&["T1"]), &|_, r, c| r == "HEAD" && c == held)
    };
    assert!(!hold(&b2, "").contains("t1:"));
    assert!(!hold(&root, "c1").contains("t1:"));
    // released with no commit of its own: the first commit's entry stands, the tree named no longer
    assert_eq!(released(&root, &b2).unwrap(), "");
    assert_eq!(pending(&root)[0]["commit"], "c1");
    assert!(hold(&b2, "").contains("    t1: one\n"));
    // built on again and handed in: the entry is the new commit's
    built_on(&root, &b2, "c1").unwrap();
    assert_eq!(kept(&root, &b2, "c2", &any).unwrap(), "");
    assert_eq!(pending(&root)[0]["commit"], "c2");
    assert!(pending(&root)[0].get("tree").is_none());
}

/// 468 T167 (ask:468-tick-guard-deadlock): a fix made in one feature's task for ANOTHER feature's ruling (the entry's `feature` and
/// `task` 468 T156, its `home` 463) is carried for its home's hold by a landing that ticks 468:T156 beside 463's tasks and holds its
/// commit - 463's hold passes and its done row is written once, into 463's log, whichever group settles first; a landing of 463's
/// tasks alone is still refused, and writes nothing.
#[test]
fn a_fix_made_in_another_feature_s_task_is_carried_for_its_home_by_the_landing_that_ticks_it() {
    let root = dir("landing-cross-feature");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let open = json!({"trigger": "ask:t", "fix": "open", "tooling_fix": "the fix"});
    put(&root, "specs/463-a/arbiter.jsonl", &format!("{open}\n"));
    put(&root, "specs/468-b/arbiter.jsonl", "");
    let (a, b) = (root.join("specs/463-a"), root.join("specs/468-b"));
    add(
        &root,
        json!({"trigger": "ask:t", "feature": "468-b", "task": "T156", "home": "463-a",
        "note": "built in 468 T156", "test": "tests/t.rs", "commit": "c1"}),
    )
    .unwrap();
    let held = |_: &Path, r: &str, c: &str| r == "HEAD" && c == "c1";
    let both = [of(&a, &tasks(&["T154"])), of(&b, &tasks(&["T156"]))].concat();
    let alone = of(&a, &tasks(&["T154"]));
    // 463:T154 alone: refused, and nothing settles - nor where the commit is not held
    assert!(fix_hold_landing(&a, &root, &alone, &held).contains("    ask:t: the fix\n"));
    assert!(fix_hold_landing(&a, &root, &both, &none).contains("    ask:t: the fix\n"));
    let nothing = settle_landing(&root, &a, &alone, "now", &held).unwrap();
    assert!(nothing.rows.is_empty() && nothing.triggers.is_empty());
    // 463:T154 and 468:T156: 463's hold passes; 463's group settles it into 463's log, and 468's group then writes no second row
    assert_eq!(fix_hold_landing(&a, &root, &both, &held), "");
    let first = settle_landing(&root, &a, &both, "now", &held).unwrap();
    let second = settle_landing(&root, &b, &both, "now", &held).unwrap();
    assert_eq!(first.rows, [("ask:t".to_owned(), "T156".to_owned())]);
    assert!(second.rows.is_empty() && second.homes.is_empty());
    assert_eq!(first.triggers, ["ask:t"]);
    assert_eq!(second.triggers, ["ask:t"]);
    assert_eq!(first.homes.len(), 1);
    let rows: Vec<Value> = std::fs::read_to_string(a.join("arbiter.jsonl"))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .filter(|r: &Value| r.get("fix_of").is_some())
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0]["note"],
        "built in 468 T156 (landed with 468-b T156)"
    );
    assert!(open_fixes(&a).is_empty());
    assert_eq!(
        std::fs::read_to_string(b.join("arbiter.jsonl")).unwrap(),
        ""
    );
    // the other order: 468's group settles first, into 463's log, and 463's then writes none
    first.undo().unwrap();
    let by_b = settle_landing(&root, &b, &both, "now", &held).unwrap();
    let by_a = settle_landing(&root, &a, &both, "now", &held).unwrap();
    assert_eq!(by_b.rows.len() + by_a.rows.len(), 1);
    assert_eq!(by_b.homes[0].0, a.join("arbiter.jsonl"));
}

/// 477 T173: a filing that held a directory back re-points each entry naming a commit of the clone's work it says is unfiled to the
/// copy `staging` took, a line each; an entry naming another commit, or none, or the copy itself, is left.
#[test]
fn a_held_filing_re_points_only_the_entries_naming_its_unfiled_work() {
    let root = clone("landing-refiled");
    let with = |trigger: &str, commit: &str| {
        let mut e = entry(trigger, "T01", "");
        e["commit"] = json!(commit);
        e
    };
    add(&root, with("t1", "own0123456789")).unwrap();
    add(&root, with("t2", "filed")).unwrap();
    add(&root, with("t3", "copy")).unwrap();
    add(&root, entry("t4", "T01", "")).unwrap();
    let said = refiled(&root, &|c| c.starts_with("own") || c == "copy", "copy").unwrap();
    let commits: Vec<String> = pending(&root)
        .iter()
        .map(|e| e["commit"].as_str().unwrap_or("").to_owned())
        .collect();
    assert_eq!(commits, ["copy", "filed", "copy", ""]);
    assert_eq!(said, "arbiter-fix: t1, pending on 200-a T01 (LANDING=), now names copy, the commit staging holds its fix in, in place of the clone's own own0123456, which no tier holds\n");
    // nothing unfiled: nothing changed, nothing said
    assert_eq!(refiled(&root, &|_| false, "copy").unwrap(), "");
}

/// 477 T196 (lane-327, 2026-12-08: 484 T25-T27 and T29 refused for `ask:r376-t24-unrevertable`, made and pending on 477 T187 at
/// f90e39e56b, a commit the batch's snapshot lacked): a fix open in this feature and pending on a task this landing does not tick
/// is named with that task and its commit, and [`waiting`] returns its entry; where every fix the hold names is so, the hold tells
/// no one to make it. One pending on a task the landing ticks is carried and named by neither.
#[test]
fn a_fix_pending_on_a_task_the_landing_lacks_is_named_with_that_task_and_nothing_is_asked_made() {
    let root = clone("landing-waiting");
    let a = root.join("specs/200-a");
    let mut e = entry("t1", "T187", "200-a");
    e["feature"] = json!("477-z");
    e["commit"] = json!("f90e39e56b0123");
    add(&root, e.clone()).unwrap();
    // t2 open and not made: the hold asks it made, and names t1's entry beside it
    let hold = fix_hold_landing(&a, &root, &mine(&["T25"]), &none);
    assert!(hold.contains("    t1: one\n      made, pending on 477-z T187 (f90e39e56b): settled by the landing that ticks that task - this tick waits for the batch that carries it\n"), "{hold}");
    assert!(hold.contains("    t2: two\n  made:"), "{hold}");
    assert_eq!(waiting(&a, &root, &mine(&["T25"]), &none), vec![e.clone()]);
    // t2 made and pending on a task of this landing: carried; t1 alone is held, and nothing is asked made
    add(&root, entry("t2", "T25", "200-a")).unwrap();
    let hold = fix_hold_landing(&a, &root, &mine(&["T25"]), &none);
    assert!(hold.starts_with("the round arbiter's tooling fix is open - made, and pending on a task this landing does not tick"), "{hold}");
    let neither = !hold.contains("t2:") && !hold.contains("make arbiter-fix-done");
    assert!(neither, "{hold}");
    // the landing that ticks 477-z T187 carries it: no hold, nothing waiting
    let with = [
        mine(&["T25"]),
        vec![("477-z".to_owned(), "T187".to_owned())],
    ]
    .concat();
    let carried_by = |_: &Path, r: &str, c: &str| r == "HEAD" && c == "f90e39e56b0123";
    assert_eq!(fix_hold_landing(&a, &root, &with, &carried_by), "");
    assert!(waiting(&a, &root, &with, &carried_by).is_empty());
}

/// RED FIRST (477 T204; ask:ticks-blocked-pending-fix): after 477 T198 no lane landing ticks, and 477 T187 was ticked by hand -
/// its box [x] in this tree's tasks-done.md alone, its commit held by no tier this tree asks. A fix pending on a task ticked HERE is
/// carried by any landing (no hold, its row in the landing's tick commit, as the promotion's tick writes it) and settled by a hand
/// tick's [`settle_ticked`]; one pending on a task still open (477 T175) holds until that box ticks, then settles the same way; an
/// entry whose fix its home already settled is forgotten with no row.
#[test]
fn a_fix_pending_on_a_task_ticked_here_is_carried_and_settled_where_its_tick_is_recorded() {
    let root = clone("landing-ticked");
    let a = root.join("specs/200-a");
    let on = |trigger: &str, task: &str| {
        let mut e = entry(trigger, task, "200-a");
        e["feature"] = json!("477-z");
        e["commit"] = json!("f90e39e56b0123");
        e
    };
    add(&root, on("t1", "T187")).unwrap();
    add(&root, on("t2", "T175")).unwrap();
    add(&root, on("t0", "T57")).unwrap();
    put(&root, "specs/477-z/tasks.md", "- [ ] T175 the chain\n");
    put(
        &root,
        "specs/477-z/tasks-done.md",
        "- [x] T57 old\n- [x] T187 the box\n",
    );
    let hold = fix_hold_landing(&a, &root, &mine(&["T33"]), &none);
    let t2_alone = !hold.contains("t1:") && hold.contains("    t2: two\n");
    assert!(t2_alone, "{hold}");
    let s = settle_landing(&root, &a, &mine(&["T33"]), "now", &none).unwrap();
    assert_eq!(s.triggers, ["t1", "t0"]);
    assert_eq!(s.rows, [("t1".to_owned(), "T187".to_owned())]);
    s.undo().unwrap();
    // a hand tick settles t1 and forgets the stale t0 with no row; t2 stays pending on its open box
    let said = settle_ticked(&root, "now", &none).unwrap();
    assert_eq!(said, "arbiter-fix: t1 settled - 477-z T187 is ticked here (its done row written to specs/200-a/arbiter.jsonl)\narbiter-fix: t0 settled - 477-z T57 is ticked here (its home already held it settled)\n");
    let last: Value = serde_json::from_str(log(&root).lines().last().unwrap()).unwrap();
    assert_eq!(last["note"], json!("t1 built (ticked with 477-z T187)"));
    let left: Vec<Value> = pending(&root);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["trigger"], json!("t2"));
    assert_eq!(settle_ticked(&root, "now", &none).unwrap(), "");
    // T175 ticks: settled the same way, and nothing is left pending
    put(&root, "specs/477-z/tasks.md", "- [x] T175 the chain\n");
    assert!(settle_ticked(&root, "now", &none)
        .unwrap()
        .starts_with("arbiter-fix: t2 settled"));
    assert!(pending(&root).is_empty() && open_fixes(&a).is_empty());
    // a log that cannot be written leaves the entry pending
    add(&root, on("t3", "T175")).unwrap();
    put(
        &root,
        "specs/200-a/arbiter.jsonl",
        &json!({"trigger": "t3", "fix": "open", "tooling_fix": "three"}).to_string(),
    );
    let log_path = root.join("specs/200-a/arbiter.jsonl");
    let mut perms = std::fs::metadata(&log_path).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&log_path, perms).unwrap();
    assert!(settle_ticked(&root, "now", &none).is_err());
    assert_eq!(pending(&root).len(), 1);
}

/// RED FIRST (477 T254): a fix whose ruling's feature `make file-staged` held back (484, closed and owing that very fix) has its home
/// in the clone alone, so a landing's tree at staging's tip has no such directory and [`settle_landing`] forgot the entry with no
/// done row anywhere - the fix open for good, and its feature held back for it. The row goes to the clone's log, never into the
/// tick commit (the landing's tree has no such path), and is put back by the undo like any other.
#[test]
fn a_home_held_back_from_the_landing_s_tree_gets_its_row_in_the_clone() {
    let root = clone("landing-held-home");
    let lane = tree_of(&root, "lane");
    put(&lane, "specs/201-b/tasks.md", "- [ ] T1 the fix\n");
    let mut e = entry("t1", "T1", "200-a");
    e["feature"] = json!("201-b");
    add(&root, e).unwrap();
    let before = log(&root);
    let ours = [("201-b".to_owned(), "T1".to_owned())];
    let b = lane.join("specs/201-b");
    let settled = settle_landing(&lane, &b, &ours, "2026-12-09T00:00:00Z", &none).unwrap();
    assert_eq!(settled.rows, [("t1".to_owned(), "T1".to_owned())]);
    assert!(settled.homes.is_empty());
    let last: Value = serde_json::from_str(log(&root).lines().last().unwrap()).unwrap();
    assert_eq!(last["note"], json!("t1 built (landed with 201-b T1)"));
    assert_eq!(open_fixes(&root.join("specs/200-a")).len(), 1);
    assert_eq!(
        settled.said(),
        format!("land: t1 settled in {}, the clone's (200-a held back from staging): its next commit and make file-staged carry the row (the round arbiter's tooling fix, landed with T1)\n", root.join("specs/200-a/arbiter.jsonl").display())
    );
    settled.undo().unwrap();
    assert_eq!(log(&root), before);
    // the lane's tree holding the home itself settles it there, as ever
    put(&lane, "specs/200-a/arbiter.jsonl", &before);
    let settled = settle_landing(&lane, &b, &ours, "now", &none).unwrap();
    assert_eq!(settled.homes.len(), 1);
    assert_eq!(log(&root), before);
}

/// RED FIRST (477 T518; lane-469, 2026-12-14): 477 T476, T480 and T500 reached main with their ticks refused, each tick held by the
/// fixes pending on the OTHER tasks ("made, and pending on a task this landing does not tick"), so the fixes stayed open and
/// refused every tick of 477. A fix whose commit `origin/main` holds has reached main: any landing carries it and settles it
/// (no hold, its row written), whatever task it ticks, and a hand tick settles it too. One only HEAD holds still waits.
#[test]
fn a_fix_whose_commit_main_holds_is_carried_and_settled_whatever_the_landing_ticks() {
    let root = clone("landing-on-main");
    let a = root.join("specs/200-a");
    let on = |trigger: &str, task: &str, commit: &str| {
        let mut e = entry(trigger, task, "200-a");
        e["commit"] = json!(commit);
        e
    };
    add(&root, on("t1", "T476", "d3b226eaab")).unwrap();
    add(&root, on("t2", "T480", "17a200e1f9")).unwrap();
    // on staging's HEAD alone, not main: t1 still waits for the landing that ticks T476
    let head = |_: &Path, r: &str, c: &str| r == "HEAD" && c == "d3b226eaab";
    let hold = fix_hold_landing(&a, &root, &mine(&["T468"]), &head);
    let waits = hold.contains("made, pending on 200-a T476 (d3b226eaab)");
    assert!(waits, "{hold}");
    // both on main: carried by T468's landing, which writes both rows
    let main = |_: &Path, r: &str, c: &str| r == MAIN && (c == "d3b226eaab" || c == "17a200e1f9");
    assert_eq!(fix_hold_landing(&a, &root, &mine(&["T468"]), &main), "");
    assert!(waiting(&a, &root, &mine(&["T468"]), &main).is_empty());
    let s = settle_landing(&root, &a, &mine(&["T468"]), "now", &main).unwrap();
    assert_eq!(s.triggers, ["t1", "t2"]);
    assert!(log(&root).contains("t1 built (landed with 200-a T476)"));
    s.undo().unwrap();
    // a hand tick of any task settles them, a line each; t1's main alone holds nothing more
    let said = settle_ticked(&root, "now", &main).unwrap();
    assert_eq!(said, "arbiter-fix: t1 settled - 200-a T476 reached origin/main (d3b226eaab) (its done row written to specs/200-a/arbiter.jsonl)\narbiter-fix: t2 settled - 200-a T480 reached origin/main (17a200e1f9) (its done row written to specs/200-a/arbiter.jsonl)\n");
    assert!(pending(&root).is_empty() && open_fixes(&a).is_empty());
}
