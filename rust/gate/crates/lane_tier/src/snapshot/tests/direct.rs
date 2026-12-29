// The blocking class's direct route (`direct.rs`): a move of `develop` over a `[blocking]` task's hand-in fast-forwards main (a
// fixture bare origin, never the real one) to `develop`'s tip at once - a green snapshot's move and a bisection's green prefix
// alike - the mirror refreshed and one `direct` line written; a non-blocking move pushes nothing. A non-blocking change main lacks,
// or main moved ahead (no ancestor), makes it a pick of the blocking change alone, and one that does not apply is left to the
// batch, the others still picked (`direct/passed_over.rs`). Main already holding the tip or the change is nothing to do; main gone and a refused push each leave it to the batch, the
// line saying why.

use std::cell::Cell;

use super::super::direct;
use super::*;

// The clone with a bare `origin` holding its `main`, fetched into `origin/main`.
pub(super) fn world(tag: &str) -> (World, PathBuf) {
    with_origin(World::new(tag))
}

fn with_origin(w: World) -> (World, PathBuf) {
    let origin = w.root.with_file_name("origin.git");
    git(
        &w.root,
        &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            &origin.to_string_lossy(),
        ],
    );
    git(
        &w.root,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    git(&w.root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin", "main"]);
    (w, origin)
}

// The worktree the hand-ins are committed in, made at the first ask: a file left there goes into the next hand-in.
fn hand(w: &World) -> PathBuf {
    let side = w.root.with_file_name("hand");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    side
}

// A hand-in of feature 77's `task`: a commit on `staging` holding the feature's open `tasks`, one a line, its `done` line on the
// pool's log.
pub(super) fn handed_in(w: &World, task: &str, tasks: &str, extra: &str) -> String {
    handed_in_to(w, "77-x", task, tasks, extra)
}

// Each of `tasks` (`T01 its title`, one a line) filed under `side` as an open task of the feature whose spec directory is `spec`.
pub(super) fn file_tasks(side: &Path, spec: &str, tasks: &str) {
    let home = format!("specs/open/features/{spec}");
    let tasks: Vec<&str> = tasks.lines().collect();
    karo_gate_core::ci::fixtures::tasks(side, &home, &tasks);
}

// [`handed_in`] of the feature whose spec directory is `spec` (`<feature>-<slug>`).
pub(super) fn handed_in_to(w: &World, spec: &str, task: &str, tasks: &str, extra: &str) -> String {
    let feature = spec.split('-').next().unwrap_or_default();
    let side = hand(w);
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    file_tasks(&side, spec, tasks);
    if !extra.is_empty() {
        std::fs::write(side.join(extra), "x\n").unwrap();
    }
    // each hand-in its own subject, as a real one's is: the carried rule (`builder_done::held_by`) reads a commit by its author
    // time and subject, and one second's "c" commits would read as one another
    git(&side, &["add", "-A"]);
    git(
        &side,
        &["commit", "-qm", &format!("{feature} {task} handed in")],
    );
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": format!("{feature} {task}"),
        "commit": sha, "handed_in": true});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let all = format!(
        "{}{line}\n",
        std::fs::read_to_string(&log).unwrap_or_default()
    );
    std::fs::write(&log, all).unwrap();
    sha
}

pub(super) fn bare_main(origin: &Path) -> String {
    git(origin, &["rev-parse", "refs/heads/main"])
}

// One step: `make` each check's exit (and its side effect), `push` the route's push, the mirror's calls counted.
pub(super) fn stepped(
    w: &World,
    make: &dyn Fn(&Path, &str) -> i32,
    push: &dyn Fn(&Path, &str) -> Result<(), String>,
    mirror: &dyn Fn(&Path) -> Result<(), String>,
) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let m = |tree: &Path, target: &str, attempt: &Path| {
        let text = std::fs::read_to_string(attempt).unwrap_or_default();
        std::fs::write(attempt, format!("{text}ran {target}\n")).unwrap();
        make(tree, target)
    };
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &m,
        push,
        mirror,
        refresh: &|_: &Path| {},
        env: &|_: &str| None,
        second: None,
    };
    step(&tier, &mut None).unwrap()
}

pub(super) const BLOCKING: &str = "T01 [blocking] the lane is broken";

// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
// Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
#[test]
fn a_green_move_over_a_blocking_hand_in_fast_forwards_main_and_refreshes_the_mirror() {
    let (w, origin) = world("direct-green");
    let before = bare_main(&origin);
    // every change main lacks is blocking, so main takes develop's whole tip (a non-blocking one is left to the batch,
    // `a_blocking_hand_in_behind_a_change_develop_already_holds_reaches_main_alone`)
    let s = handed_in(&w, "T01", BLOCKING, "");
    let mirrored = Cell::new(0);
    let mirror = |_: &Path| {
        mirrored.set(mirrored.get() + 1);
        Ok(())
    };
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    assert_eq!(w.tip(DEVELOP), s);
    assert_eq!(bare_main(&origin), s);
    assert_eq!(mirrored.get(), 1);
    let lines = of(&w, direct::EVENT);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let l = &lines[0];
    assert_eq!(l["tier"], TIER);
    assert_eq!(l["id"], "check-1");
    assert_eq!(l["develop"], s.as_str());
    assert_eq!(l["main"], before.as_str());
    assert_eq!(l["tasks"], serde_json::json!(["77 T01"]));
    assert_eq!(l["pushed"], true);
    assert_eq!(l["mirror"], true);
    assert!(l["why"].is_null());
}

// A blocking hand-in reaches `develop` behind a non-blocking change `develop` took in an earlier move, its develop-to-main batch
// not landed yet. A push of `develop`'s tip would carry that change to main ungated and unreviewed, so main takes a pick of the
// blocking change alone, and the change ahead is left to the batch.
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_blocking_hand_in_behind_a_change_develop_already_holds_reaches_main_alone() {
    reaches_main_alone(World::new("direct-alone"));
}

pub(super) fn reaches_main_alone(w: World) {
    let (w, origin) = with_origin(w);
    let before = bare_main(&origin);
    // the non-blocking change: on develop by a move of its own, which writes no direct line and pushes nothing
    let ahead = handed_in_to(
        &w,
        "78-y",
        "T02",
        "T02 [bugfix] an ordinary fix",
        "ahead.txt",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), ahead);
    assert_eq!(bare_main(&origin), before);
    let s = handed_in(&w, "T01", &format!("T08 still open\n{BLOCKING}"), "fix.txt");
    let mirrored = Cell::new(0);
    let mirror = |_: &Path| {
        mirrored.set(mirrored.get() + 1);
        Ok(())
    };
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    assert_eq!(w.tip(DEVELOP), s);
    // main: its old tip and the blocking change picked onto it, no tick commit of the route's own
    let main = bare_main(&origin);
    let picked = main.clone();
    assert_ne!(picked, s);
    assert_eq!(git(&origin, &["rev-parse", &format!("{picked}^")]), before);
    let files = git(&origin, &["ls-tree", "-r", "--name-only", &main]);
    assert!(
        files.contains("fix.txt") && !files.contains("ahead.txt"),
        "{files}"
    );
    assert_eq!(mirrored.get(), 1);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], true, "{l}");
    assert_eq!(l["develop"], s.as_str());
    assert_eq!(l["picked"], picked.as_str());
    assert_eq!(l["left"], serde_json::json!(["78 T02"]));
    assert!(l["ticked"].is_null(), "{l}");
    // the change left is the batch's: main does not hold it by the carried rule, and its box stays open
    let held = karo_gate_task_base::held::held_by(&w.root, MAIN, &[ahead, s]);
    assert_eq!(held.len(), 1, "{held:?}");
}

// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_move_with_no_blocking_hand_in_pushes_nothing_and_writes_no_line() {
    let (w, origin) = world("direct-none");
    let before = bare_main(&origin);
    // a task that only QUOTES the tag is not blocking; a hand-in whose task has no box neither
    handed_in(&w, "T03", "T03 fix what [blocking] said", "");
    handed_in(&w, "T09", "T04 [blocking] another task's box", "");
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("no push owed") };
    assert!(stepped(&w, &|_, _| 0, &pushed, &|_| Ok(())));
    assert_eq!(bare_main(&origin), before);
    assert!(of(&w, direct::EVENT).is_empty());
}

// Another writer of `origin`'s main: a tree beside the world's at the main it holds.
fn another(w: &World) -> PathBuf {
    let other = w.root.with_file_name("other");
    let at = other.to_string_lossy();
    git(&w.root, &["worktree", "add", "-q", "--detach", &at, MAIN]);
    other
}

// The other writer's work pushed to `origin`, by its path: the world's own `origin/main` stays where it was.
fn pushed_by(other: &Path, origin: &Path) {
    let to = origin.to_string_lossy();
    git(other, &["push", "-q", &to, "HEAD:refs/heads/main"]);
}

// Main moved since `staging` took it: it is no ancestor of the tip, so nothing can be fast-forwarded, and it takes a pick of the
// blocking change alone.
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn main_moved_since_staging_took_it_takes_a_pick_of_the_blocking_change() {
    let (w, origin) = world("direct-moved");
    let s = handed_in(&w, "T01", &format!("T08 still open\n{BLOCKING}"), "fix.txt");
    // while the checks run, another writer moves main on origin
    let other = another(&w);
    let moved = Cell::new(String::new());
    let make = |_: &Path, _: &str| {
        if moved.take().is_empty() {
            commit(&other, "moved.txt", "m\n");
            pushed_by(&other, &origin);
        }
        moved.set(git(&other, &["rev-parse", "HEAD"]));
        0
    };
    assert!(stepped(&w, &make, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), s);
    let moved = moved.take();
    let main = bare_main(&origin);
    let picked = main.clone();
    assert_eq!(git(&origin, &["rev-parse", &format!("{picked}^")]), moved);
    let files = git(&origin, &["ls-tree", "-r", "--name-only", &main]);
    assert!(
        files.contains("fix.txt") && files.contains("moved.txt"),
        "{files}"
    );
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], true, "{l}");
    assert_eq!(l["main"], moved.as_str());
    assert_eq!(l["picked"], picked.as_str());
    assert_eq!(l["left"], serde_json::json!([]));
    assert!(l["ticked"].is_null(), "{l}");
    assert!(l["why"].is_null(), "{l}");
}

// A blocking change built on the change it would leave does not apply to main alone: nothing is pushed, the `why` names it, and the
// batch lands both.
// Asserts COVERAGE_FLOOR_FULL.direct_route_unasked.
#[test]
fn a_blocking_change_built_on_a_change_it_leaves_is_left_to_the_batch() {
    let (w, origin) = world("direct-built-on");
    let before = bare_main(&origin);
    handed_in_to(&w, "78-y", "T02", "T02 an ordinary task", "both.txt");
    // T01 changes the file T02 added
    std::fs::write(hand(&w).join("both.txt"), "x\ny\n").unwrap();
    let s = handed_in_to(&w, "78-y", "T01", BLOCKING, "");
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("no push owed") };
    assert!(stepped(&w, &|_, _| 0, &pushed, &|_| Ok(())));
    // develop is at the move itself, and main where it stood
    assert_eq!(develop_at(&w), s);
    assert_eq!(bare_main(&origin), before);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], false);
    assert_eq!(l["left"], serde_json::json!(["78 T02"]));
    assert!(l["picked"].is_null(), "{l}");
    let why = l["why"].as_str().unwrap();
    assert!(
        why.contains(&format!(
            "change(s) develop holds ahead of it; tried now: {} (78 T01) - left to the batch",
            &s[..10]
        )) && why.starts_with("none of 1 blocking change(s) applies to origin/main"),
        "{why}"
    );
}

// Main already holding the blocking change by a pick (another route's, made while the checks ran) is nothing to do.
#[test]
fn a_blocking_change_main_holds_by_a_pick_is_nothing_to_do() {
    let (w, origin) = world("direct-held-pick");
    let next = handed_in(&w, "T05", "T05 [blocking] again", "next.txt");
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("no push owed") };
    let other = another(&w);
    let make = |_: &Path, _: &str| {
        if git(&other, &["log", "-1", "--format=%s"]) != "77 T05 handed in" {
            // main moved first, so the pick is a copy (an identical commit would be the tip itself)
            commit(&other, "moved.txt", "m\n");
            git(&other, &["cherry-pick", "--no-commit", &next]);
            git(&other, &["commit", "-q", "-C", &next]);
            pushed_by(&other, &origin);
        }
        0
    };
    assert!(stepped(&w, &make, &pushed, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), next);
    assert_ne!(bare_main(&origin), next);
    assert!(of(&w, direct::EVENT).is_empty());
}

// Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
#[test]
fn a_refused_push_and_a_failed_mirror_are_each_recorded() {
    let (w, origin) = world("direct-refused");
    let before = bare_main(&origin);
    handed_in(&w, "T01", BLOCKING, "");
    let refused = |_: &Path, _: &str| Err("! [rejected] (non-fast-forward)".to_owned());
    assert!(stepped(&w, &|_, _| 0, &refused, &|_| Ok(())));
    assert_eq!(bare_main(&origin), before);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], false);
    let why = l["why"].as_str().unwrap();
    assert!(why.contains("refused or failed: ! [rejected]"), "{why}");
    // the next blocking move pushes, its mirror refresh fails: pushed, mirror false and why
    let s = handed_in(&w, "T05", "T05 [blocking] [bugfix] the runner stops", "");
    let mirror = |_: &Path| Err("mirror busy".to_owned());
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    // main took the tip, and no tick commit on it
    assert_eq!(bare_main(&origin), s);
    let l = &of(&w, direct::EVENT)[1];
    assert_eq!(l["pushed"], true);
    assert_eq!(l["mirror"], false);
    assert_eq!(l["mirror_why"], "mirror busy");
    assert_eq!(l["tasks"], serde_json::json!(["77 T05"]));
}

#[test]
fn main_already_holding_the_tip_writes_nothing_and_main_gone_is_left_to_the_batch() {
    let (w, origin) = world("direct-held");
    let s = handed_in(&w, "T01", BLOCKING, "");
    // the tip reaches main by hand while the checks run: nothing to do
    let to_main = |tree: &Path, _: &str| {
        git(
            tree,
            &["push", "-q", "origin", &format!("{s}:refs/heads/main")],
        );
        0
    };
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("main holds it") };
    assert!(stepped(&w, &to_main, &pushed, &|_| Ok(())));
    assert_eq!(bare_main(&origin), s);
    assert!(of(&w, direct::EVENT).is_empty());
    // origin/main gone while the checks run (and origin with no main to fetch)
    handed_in(&w, "T06", "T06 [blocking] again", "");
    let gone = |tree: &Path, _: &str| {
        git(&origin, &["update-ref", "-d", "refs/heads/main"]);
        git(tree, &["update-ref", "-d", MAIN]);
        0
    };
    assert!(stepped(&w, &gone, &pushed, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], false);
    assert_eq!(l["main"], "");
    assert!(l["why"].as_str().unwrap().contains("names no commit"));
}

#[test]
fn a_bisections_green_prefix_over_a_blocking_hand_in_fast_forwards_main_to_it() {
    let (w, origin) = world("direct-prefix");
    let good = handed_in(&w, "T01", BLOCKING, "");
    handed_in(&w, "T07", "T07 an ordinary task", "bad.txt");
    // red wherever the tree holds bad.txt, and no Phase line to place it: bisected by prefix
    let make = |tree: &Path, _: &str| i32::from(tree.join("bad.txt").exists()) * 2;
    assert!(stepped(&w, &make, &direct::push, &|_| Ok(())));
    assert_eq!(bare_main(&origin), good);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["develop"], good.as_str());
    assert_eq!(l["pushed"], true);
    assert_eq!(l["tasks"], serde_json::json!(["77 T01"]));
}

// Asserts SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout.
#[test]
fn the_production_push_and_mirror_say_their_failures() {
    let dir = karo_os::tempdir::TempDir::new("direct-prod");
    let tree = dir.join("t");
    std::fs::create_dir_all(&tree).unwrap();
    git(&tree, &["init", "-q", "-b", "main"]);
    // no remote: the push fails, its last line said
    let e = direct::push(&tree, "HEAD").unwrap_err();
    assert!(e.contains("origin"), "{e}");
    // no script: the refresh cannot start
    assert!(direct::mirror(&tree).is_err());
    let script = tree.join("scripts/sync-with-main.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(&script, "#!/bin/sh\n[ \"$1\" = mirror ] || exit 9\necho 'sync-with-main: mirror cannot fast-forward' >&2\nexit 1\n");
    assert_eq!(
        direct::mirror(&tree),
        Err("sync-with-main: mirror cannot fast-forward".to_owned())
    );
    karo_gate_core::write_executable(&script, "#!/bin/sh\n[ \"$1\" = mirror ]\n");
    assert_eq!(direct::mirror(&tree), Ok(()));
    karo_gate_core::write_executable(&script, "#!/bin/sh\nexit 3\n");
    assert_eq!(
        direct::mirror(&tree),
        Err("the mirror refresh failed".to_owned())
    );
    // a project that holds none of our scripts: the running build's
    // Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
    let kept = dir.join("kept");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::rename(tree.join("scripts"), kept.join("scripts")).unwrap();
    let script = kept.join("scripts/sync-with-main.sh");
    karo_gate_core::write_executable(&script, "#!/bin/sh\necho \"kept ${PWD##*/}\" >&2\nexit 1\n");
    karo_text::env::set("KARO_GATE_STARTED", kept.join("karo-gate"));
    assert_eq!(direct::mirror(&tree), Err("kept t".to_owned()));
}

// A done ref for `task` at `sha`.
fn done_ref(w: &World, task: &str, sha: &str) {
    let name = format!("{}77-{task}", karo_gate_task_base::held::REFS);
    git(&w.root, &["update-ref", &name, sha]);
}

fn done_refs_left(w: &World) -> String {
    git(
        &w.root,
        &[
            "for-each-ref",
            "--format=%(refname)",
            karo_gate_task_base::held::REFS,
        ],
    )
}

// Every `owed` line of the lane's log: the route owes the session no tick.
fn owed_lines(w: &World) -> Vec<Value> {
    of(w, "owed")
}

// The route ticks nothing: main takes each hand-in's own tick with its work, a fast-forward's or a pick's.
mod ticks;

// A picked hand-in whose box main lacks: picked, and ticked by no one but its own hand-in.
mod carried;

// The audit register's delta check, asked of what main would take before the push.
mod audited;

// A blocking change that cannot be picked, or that the audit register refuses, passed over for the ones after it.
mod passed_over;
