// A repair's hold grown: a later ejection joins repair r1 while its builder holds its tree for T01 alone, and the restart's brief names
// T01 and T02 and both ejected changes. A bundle is one hold, taken whole, so the tree would be refused for T02 (`holder_of`); it is
// grown instead - its edits carried onto `staging`'s tip as it now stands, the joined change applied there, the hold T01,T02.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};

use crate::builder_tree::Env;
use crate::told::{doors, layout_world, staged, Told};
use crate::world::{common_of, pool_of, words};

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

// `make builder-brief T=<tasks> F=9001 KIND=fix REPAIR=r1` in `root` under `e`.
fn brief(root: &Path, tasks: &str, e: &Env) -> karo_gate_core::Reply {
    crate::builder_brief::run(
        &words(&[tasks, "9001", "fix", "", "", "", "", "", "r1"]),
        root,
        e,
        "",
    )
}

// The world as the join leaves it: C1 (T01) and C2 (T02) committed, `staging` at C1's revert when r1's tree was handed out for
// T01 (C2 still committed there) and its builder edited it; then C2 ejected too - reverted on `staging` (and, with `clash`, a
// later commit there adding the file C1 adds), and joined to r1. The tree, C1, C2 and the tip it was handed out at.
fn joined(tag: &str, clash: bool) -> (Told, PathBuf, PathBuf, [String; 3]) {
    joined_in(layout_world(tag), staged, clash)
}

// [`joined`] in the fixture given, described or real, its briefs under `env` of its directory.
fn joined_in<D: std::ops::Deref<Target = karo_os::tempdir::TempDir>>(
    (dir, root): (D, PathBuf),
    env: fn(&Path) -> Env,
    clash: bool,
) -> (D, PathBuf, PathBuf, [String; 3]) {
    let back = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&root, &["update-ref", MAIN, "HEAD"]);
    commit(&root, "scripts/n.py", "n = 1\n");
    let c1 = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "scripts/m.py", "m = 1\n");
    let c2 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["revert", "--no-edit", &c1]);
    let s1 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &s1]);
    git(&root, &["reset", "-q", "--hard", MAIN]);
    let lane = common_of(&root).join("karo-lane");
    let entry = |tasks: &str| {
        format!("{{\"utc\": \"2026-12-05T10:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [{tasks}], \"kind\": \"fix\", \"ejected\": [\"{c1}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"a red\"], \"attempt\": \"a.log\"}}\n")
    };
    let eject = |c: &str| {
        format!("{{\"utc\": \"2026-12-05T10:00:01Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{c}\", \"repair\": \"r1\", \"why\": \"red\"}}\n")
    };
    put(&lane, "repairs.jsonl", &entry("\"T01\""));
    put(&lane, "lane.jsonl", &eject(&c1));
    let e = env(&dir);
    let r = brief(&root, "T01", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
    // the builder's work: C1's file fixed, and a new file of its own
    std::fs::write(tree.join("scripts/n.py"), "n = 1\nfixed\n").unwrap();
    std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
    // C2 ejected later and joined to r1: reverted on staging
    git(&root, &["checkout", "-q", "--detach", &s1]);
    git(&root, &["revert", "--no-edit", &c2]);
    if clash {
        commit(&root, "scripts/n.py", "n = 9\n");
    }
    let s2 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &s2]);
    git(&root, &["checkout", "-q", &back]);
    put(&lane, "repairs.jsonl", &entry("\"T01\", \"T02\""));
    put(
        &lane,
        "lane.jsonl",
        &format!("{}{}", eject(&c1), eject(&c2)),
    );
    (dir, root, tree, [c1, c2, s1])
}

#[test]
fn a_restart_s_brief_grows_its_tree_s_hold_and_carries_its_work_onto_staging_with_the_joined_change(
) {
    // not refused by holder_of, though the tree is held by 9001 T01, which does not hold T02
    let (dir, root, tree, [c1, c2, _]) = joined("pool-grow", false);
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains(&format!("TREE={}", tree.display())),
        "{}",
        r.stdout
    );
    assert!(
        r.stderr.contains("grown from 9001 T01 to 9001 T01,T02"),
        "{}",
        r.stderr
    );
    // at staging's tip as it now stands, the work, C1 and C2 all in it uncommitted
    assert_eq!(
        git(&tree, &["rev-parse", "HEAD"]),
        git(&root, &["rev-parse", STAGING])
    );
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/n.py")).unwrap(),
        "n = 1\nfixed\n"
    );
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/m.py")).unwrap(),
        "m = 1\n"
    );
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/new.py")).unwrap(),
        "new\n"
    );
    let status = git(&tree, &["status", "--porcelain"]);
    let holds = status.contains("A  scripts/m.py") && status.contains("A  scripts/n.py");
    assert!(holds, "{status}");
    let held: Vec<_> = pool_of(&root)
        .into_iter()
        .filter(|t| t.tree == tree)
        .collect();
    assert_eq!(held[0].tasks, ["T01", "T02"]);
    // the hold's take, then what it builds on under its new holder - C1 again, C2 new
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let lines: Vec<&str> = log.lines().collect();
    let grown = lines
        .iter()
        .rposition(|l| l.contains("\"event\":\"take\"") && l.contains("9001 T01,T02"))
        .unwrap();
    for c in [&c1, &c2] {
        let on = lines.iter().skip(grown).any(|l| {
            l.contains("\"event\":\"builds-on\"")
                && l.contains("9001 T01,T02")
                && l.contains(c.as_str())
        });
        assert!(on, "{log}");
    }
    // asked again, held whole: handed back as it stands
    let again = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        again.stderr.contains("already holds it"),
        "{}",
        again.stderr
    );
}

#[test]
fn an_apply_that_cannot_end_puts_the_tree_back_as_it_stood_and_grows_no_hold() {
    let (dir, root, tree, [_, c2, s1]) = joined("pool-grow-back", false);
    let stood = |why: &str| {
        assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1, "{why}");
        let n = std::fs::read_to_string(tree.join("scripts/n.py")).unwrap();
        assert_eq!(n, "n = 1\nfixed\n", "{why}");
        assert_eq!(
            std::fs::read_to_string(tree.join("scripts/new.py")).unwrap(),
            "new\n"
        );
        assert!(
            !tree.join("scripts/m.py").exists()
                || git(&tree, &["status", "--porcelain", "scripts/m.py"]).is_empty()
        );
        let held: Vec<_> = pool_of(&root)
            .into_iter()
            .filter(|t| t.tree == tree)
            .collect();
        assert_eq!(held[0].tasks, ["T01"], "{why}");
    };
    // the joined change's apply fails: refused, the tree put back
    dir.refuse(&c2);
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    stood(&r.stderr);
    // the work's own apply fails: refused, the tree put back
    let failing = Env {
        apply: vec!["false".to_owned()],
        ..staged(&dir)
    };
    let r = brief(&root, "T01,T02", &failing);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("uncommitted work ("), "{}", r.stderr);
    stood(&r.stderr);
    // the hold's reading under its old holder finds C1 again
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let holds = log
        .lines()
        .last()
        .unwrap()
        .contains("\"detail\":\"9001 T01\"");
    assert!(holds, "{log}");
}

// The hold under `tree` in `root`'s registry.
fn hold(root: &Path, tree: &Path) -> Vec<String> {
    pool_of(root)
        .into_iter()
        .find(|t| t.tree == tree)
        .unwrap()
        .tasks
}

#[test]
fn a_tree_with_no_work_and_no_change_new_to_it_is_grown_at_staging_s_tip_with_nothing_carried() {
    let (dir, root, tree, [c1, _, _]) = joined("pool-grow-bare", false);
    // nothing uncommitted: not the builder's work, nor the change its handout applied
    git(&tree, &["reset", "-q", "--hard"]);
    git(&tree, &["clean", "-fdq"]);
    // the join named a task but no change the tree does not build on
    put(
        &common_of(&root).join("karo-lane"),
        "lane.jsonl",
        &format!("{{\"utc\": \"2026-12-05T10:00:01Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{c1}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"),
    );
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr.contains("grown from 9001 T01 to 9001 T01,T02"),
        "{}",
        r.stderr
    );
    assert!(!r.stderr.contains("its uncommitted work ("), "{}", r.stderr);
    assert_eq!(
        git(&tree, &["rev-parse", "HEAD"]),
        git(&root, &["rev-parse", STAGING])
    );
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert_eq!(hold(&root, &tree), ["T01", "T02"]);
}

#[test]
fn work_that_cannot_be_kept_as_a_commit_is_refused_and_grows_no_hold() {
    // the tree gone from under its registry line: git runs but writes no commit of its work
    let (dir, root, tree, _) = joined("pool-grow-gone", false);
    let away = dir.path().join("away");
    std::fs::rename(&tree, &away).unwrap();
    let r = brief(&root, "T01,T02", &staged(&dir));
    std::fs::rename(&away, &tree).unwrap();
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("'s uncommitted work could not be kept (git commit-tree failed), so it was not grown to 9001 T01,T02"),
        "{}",
        r.stderr
    );
    assert_eq!(hold(&root, &tree), ["T01"]);
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/n.py")).unwrap(),
        "n = 1\nfixed\n"
    );
}

// The ref `tree`'s HEAD names, "" where it stands detached.
fn on_ref(tree: &Path) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(tree).args(["symbolic-ref", "-q", "HEAD"]);
    let out = karo_gate_core::spawn::output(&mut cmd).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// The commit the ref `name` stands at in `tree`, "" where none stands.
fn at_ref(tree: &Path, name: &str) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(tree)
        .args(["rev-parse", "-q", "--verify", name]);
    let out = karo_gate_core::spawn::output(&mut cmd).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

const T01_BRANCH: &str = "refs/heads/task/9001-T01";

// A grow moves the tree to `staging`'s tip, which holds the joined change's revert. A tree standing on its task branch (as the handout
// leaves it) must not take the branch there with it, by a `reset --hard`: its hand-in would read that revert
// as T01's done commit not carried.
#[test]
fn a_grow_moves_no_task_branch_onto_staging_s_tip_and_drops_the_branch_its_hold_started_on() {
    let (dir, root, tree, [_, _, s1]) = joined("pool-grow-branch", false);
    assert_eq!(on_ref(&tree), T01_BRANCH);
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tip = git(&root, &["rev-parse", STAGING]);
    assert_ne!(tip, s1);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), tip);
    // the tree on the grown hold's branch, and the one it left - at its hold's base, nothing of its own - dropped, never moved to
    // the revert; the new branch's start is the hold's recorded one, so that no hand-in reads it as a done commit that waits
    assert_eq!(on_ref(&tree), "refs/heads/task/9001-T01+T02");
    let at = karo_text::builder_pool::started(&common_of(&root), &tree).unwrap();
    assert_eq!(at.base, tip);
    assert_eq!(at_ref(&tree, T01_BRANCH), "");
}

// A grow refused puts the tree back on the task branch it stood on, the branch where it was.
#[test]
fn a_refused_grow_leaves_the_tree_on_its_task_branch_where_it_stood() {
    let (dir, root, tree, [_, c2, s1]) = joined("pool-grow-branch-back", false);
    assert_eq!(on_ref(&tree), T01_BRANCH);
    dir.refuse(&c2);
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert_eq!(on_ref(&tree), T01_BRANCH);
    assert_eq!(at_ref(&tree, T01_BRANCH), s1);
}

#[test]
fn work_that_conflicts_with_staging_s_tip_is_kept_for_the_builder_and_the_joined_change_named_in_the_rest(
) {
    let (dir, root, tree, [_, c2, _]) = joined("pool-grow-conflict", true);
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("IN CONFLICT - left unmerged for the builder: scripts/n.py"),
        "{}",
        r.stderr
    );
    assert_eq!(
        git(&tree, &["diff", "--name-only", "--diff-filter=U"]),
        "scripts/n.py"
    );
    let rest =
        std::fs::read_to_string(karo_gate_task_tree::dones::rest::path(&tree).unwrap()).unwrap();
    assert_eq!(rest, format!("make carry-stacked COMMIT={c2}\n"));
    // a tree holding an unmerged path is not grown again: its builder resolves it first
    let mut held = karo_text::builder_pool::read_all(&common_of(&root));
    for t in held.iter_mut().filter(|t| t.tree == tree) {
        t.tasks = vec!["T01".to_owned()];
    }
    karo_text::builder_pool::write(&common_of(&root), &held).unwrap();
    let r = brief(&root, "T01,T02", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr.contains("with unmerged paths (scripts/n.py)"),
        "{}",
        r.stderr
    );
    assert_eq!(
        git(&tree, &["diff", "--name-only", "--diff-filter=U"]),
        "scripts/n.py"
    );
}

#[test]
fn work_whose_conflict_its_rules_resolve_is_carried_uncommitted_and_the_joined_change_applied_after_it(
) {
    let (dir, root, tree, _) = joined("pool-grow-resolved", true);
    let e = Env {
        land: doors(""),
        ..staged(&dir)
    };
    let r = brief(&root, "T01,T02", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("IN CONFLICT"), "{}", r.stderr);
    assert!(r.stderr.contains(") carried onto "), "{}", r.stderr);
    assert_eq!(git(&tree, &["diff", "--name-only", "--diff-filter=U"]), "");
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/m.py")).unwrap(),
        "m = 1\n"
    );
    assert_eq!(hold(&root, &tree), ["T01", "T02"]);
}

mod e2e;
