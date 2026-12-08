//! THE BLOCKING CLASS'S DIRECT ROUTE (feature 461 T232, `direct.rs`): a move of `develop` over a `[blocking]` task's hand-in
//! fast-forwards main (a fixture bare origin, never the real one) to `develop`'s tip at once - a green snapshot's move and a
//! bisection's green prefix alike - the mirror refreshed and one `direct` line written; a non-blocking move pushes nothing; a
//! non-blocking change main lacks, or main moved ahead (no ancestor), makes it a pick of the blocking change alone (468 T199), one
//! that does not apply left to the batch; main already holding the tip or the change is nothing, and main gone and a refused push
//! each leave it to the batch, the line saying why.

use std::cell::Cell;

use super::super::direct;
use super::*;

/// The clone with a bare `origin` holding its `main`, fetched into `origin/main`.
pub(super) fn world(tag: &str) -> (World, PathBuf) {
    let w = World::new(tag);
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

/// A hand-in of feature 77's `task`: a commit on `staging` holding the feature's tasks.md with `box_line`, its `done` line on the
/// pool's log.
pub(super) fn handed_in(w: &World, task: &str, box_line: &str, extra: &str) -> String {
    handed_in_to(w, "77-x", task, box_line, extra)
}

/// [`handed_in`] of the feature whose spec directory is `spec` (`<feature>-<slug>`).
pub(super) fn handed_in_to(
    w: &World,
    spec: &str,
    task: &str,
    box_line: &str,
    extra: &str,
) -> String {
    let feature = spec.split('-').next().unwrap_or_default();
    let side = w.root.with_file_name("hand");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    let tasks = format!("specs/{spec}/tasks.md");
    let path = side.join(&tasks);
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    text.push_str(box_line);
    text.push('\n');
    if !extra.is_empty() {
        std::fs::write(side.join(extra), "x\n").unwrap();
    }
    // each hand-in its own subject, as a real one's is: the carried rule (`builder_done::held_by`) reads a commit by its author
    // time and subject, and one second's "c" commits would read as one another
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, &text).unwrap();
    git(&side, &["add", "-A"]);
    git(
        &side,
        &["commit", "-qm", &format!("{feature} {task} handed in")],
    );
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": format!("{feature} {task}"),
        "commit": sha, "handed_in": true});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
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

/// One step: `make` each check's exit (and its side effect), `push` the route's push, the mirror's calls counted.
pub(super) fn stepped(
    w: &World,
    make: &dyn Fn(&Path, &str) -> i32,
    push: &dyn Fn(&Path, &str) -> Result<(), String>,
    mirror: &dyn Fn(&Path) -> Result<(), String>,
) -> bool {
    let checks = vec!["rust-test".to_owned()];
    let clock = || 100.0;
    let t = |c: &str| tree(&w.common, c);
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
    };
    step(&tier, &mut None).unwrap()
}

pub(super) const BLOCKING: &str = "- [ ] T01 [blocking] the lane is broken";

/// A blocking hand-in `sha` read as a prefix already run red (a `run` line of the tier naming it), so it is not taken first alone
/// (468 T44) and one move holds it and the blocking hand-in after it.
fn not_first(w: &World, sha: &str) {
    super::super::line(
        &w.common,
        "run",
        &serde_json::json!({"id": "check-0", "snapshot": sha, "code": 2}),
    )
    .unwrap();
}

#[test]
fn a_green_move_over_a_blocking_hand_in_fast_forwards_main_and_refreshes_the_mirror() {
    let (w, origin) = world("direct-green");
    let before = bare_main(&origin);
    // every change main lacks is blocking, so main takes develop's whole tip (468 T199: a non-blocking one is left to the batch,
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

/// 468 T199, RED FIRST (2026-12-05, check-1199): a blocking hand-in reaching `develop` behind a non-blocking change `develop` took
/// in an earlier move (463 T194 there, its develop-to-main batch lane-208 still gating) carried that change to main with it,
/// ungated and unreviewed. Main now takes a pick of the blocking change alone, and the change ahead is left to the batch.
#[test]
fn a_blocking_hand_in_behind_a_change_develop_already_holds_reaches_main_alone() {
    let (w, origin) = world("direct-alone");
    let before = bare_main(&origin);
    // the non-blocking change: on develop by a move of its own, which writes no direct line and pushes nothing
    let ahead = handed_in_to(
        &w,
        "78-y",
        "T02",
        "- [ ] T02 [bugfix] an ordinary fix",
        "ahead.txt",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), ahead);
    assert_eq!(bare_main(&origin), before);
    let s = handed_in(
        &w,
        "T01",
        &format!("- [ ] T08 still open\n{BLOCKING}"),
        "fix.txt",
    );
    let mirrored = Cell::new(0);
    let mirror = |_: &Path| {
        mirrored.set(mirrored.get() + 1);
        Ok(())
    };
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    assert_eq!(w.tip(DEVELOP), s);
    // main: its old tip, the blocking change picked onto it, its tick commit
    let main = bare_main(&origin);
    let picked = git(&origin, &["rev-parse", &format!("{main}^")]);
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
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]));
    // the change left is the batch's: main does not hold it by the carried rule, and its box stays open
    let held = l7r_gate_task::builder_done::held_by(&w.root, MAIN, &[ahead, s]);
    assert_eq!(held.len(), 1, "{held:?}");
}

#[test]
fn a_move_with_no_blocking_hand_in_pushes_nothing_and_writes_no_line() {
    let (w, origin) = world("direct-none");
    let before = bare_main(&origin);
    // a task that only QUOTES the tag is not blocking; a hand-in whose task has no box neither
    handed_in(&w, "T03", "- [ ] T03 fix what [blocking] said", "");
    handed_in(&w, "T09", "- [ ] T04 [blocking] another task's box", "");
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("no push owed") };
    assert!(stepped(&w, &|_, _| 0, &pushed, &|_| Ok(())));
    assert_eq!(bare_main(&origin), before);
    assert!(of(&w, direct::EVENT).is_empty());
}

/// A clone of `origin` beside the world's, committing as the fixtures do.
fn other_clone(w: &World, origin: &Path) -> PathBuf {
    let other = w.root.with_file_name("other");
    git(
        &w.root,
        &[
            "clone",
            "-q",
            &origin.to_string_lossy(),
            &other.to_string_lossy(),
        ],
    );
    git(&other, &["config", "user.email", "t@t"]);
    git(&other, &["config", "user.name", "t"]);
    other
}

/// 468 T199: main moved since `staging` took it (no ancestor of the tip, so no fast-forward) takes a pick of the blocking change
/// alone, where until then the route left it to the batch.
#[test]
fn main_moved_since_staging_took_it_takes_a_pick_of_the_blocking_change() {
    let (w, origin) = world("direct-moved");
    let s = handed_in(
        &w,
        "T01",
        &format!("- [ ] T08 still open\n{BLOCKING}"),
        "fix.txt",
    );
    // while the checks run, another writer moves main on origin
    let other = other_clone(&w, &origin);
    let moved = Cell::new(String::new());
    let make = |_: &Path, _: &str| {
        if moved.take().is_empty() {
            commit(&other, "moved.txt", "m\n");
            git(&other, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        }
        moved.set(git(&other, &["rev-parse", "HEAD"]));
        0
    };
    assert!(stepped(&w, &make, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), s);
    let moved = moved.take();
    let main = bare_main(&origin);
    let picked = git(&origin, &["rev-parse", &format!("{main}^")]);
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
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]));
    assert!(l["why"].is_null(), "{l}");
}

/// 468 T199: a blocking change built on the change it would leave does not apply to main alone - nothing pushed, the `why` naming
/// it, the batch landing both.
#[test]
fn a_blocking_change_built_on_a_change_it_leaves_is_left_to_the_batch() {
    let (w, origin) = world("direct-built-on");
    let before = bare_main(&origin);
    handed_in_to(&w, "78-y", "T02", "- [ ] T02 an ordinary task", "");
    let s = handed_in_to(&w, "78-y", "T01", BLOCKING, "");
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("no push owed") };
    assert!(stepped(&w, &|_, _| 0, &pushed, &|_| Ok(())));
    // develop: the move, and the promotion's tick of both on it (477 T198)
    assert_eq!(develop_at(&w), s);
    assert_eq!(bare_main(&origin), before);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], false);
    assert_eq!(l["left"], serde_json::json!(["78 T02"]));
    assert!(l["picked"].is_null(), "{l}");
    let why = l["why"].as_str().unwrap();
    assert!(
        why.contains(&format!(
            "the blocking change {} (78 T01) does not apply to origin/main",
            &s[..10]
        )) && why.ends_with("left to the batch"),
        "{why}"
    );
}

/// 468 T199: main already holding the blocking change by a pick (another route's, made while the checks ran) is nothing to do.
#[test]
fn a_blocking_change_main_holds_by_a_pick_is_nothing_to_do() {
    let (w, origin) = world("direct-held-pick");
    let next = handed_in(&w, "T05", "- [ ] T05 [blocking] again", "next.txt");
    let pushed = |_: &Path, _: &str| -> Result<(), String> { panic!("no push owed") };
    let other = other_clone(&w, &origin);
    let make = |_: &Path, _: &str| {
        git(&other, &["fetch", "-q", &w.root.to_string_lossy(), STAGING]);
        if git(&other, &["log", "-1", "--format=%s"]) != "77 T05 handed in" {
            // main moved first, so the pick is a copy (an identical commit would be the tip itself)
            commit(&other, "moved.txt", "m\n");
            git(&other, &["cherry-pick", &next]);
            git(&other, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        }
        0
    };
    assert!(stepped(&w, &make, &pushed, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), next);
    assert_ne!(bare_main(&origin), next);
    assert!(of(&w, direct::EVENT).is_empty());
}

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
    let s = handed_in(
        &w,
        "T05",
        "- [ ] T05 [blocking] [bugfix] the runner stops",
        "",
    );
    let mirror = |_: &Path| Err("mirror busy".to_owned());
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    // main took the tip, then its tick commit (461 T233)
    let main = bare_main(&origin);
    assert_eq!(git(&origin, &["rev-parse", &format!("{main}^")]), s);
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
    handed_in(&w, "T06", "- [ ] T06 [blocking] again", "");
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
    handed_in(&w, "T07", "- [ ] T07 an ordinary task", "bad.txt");
    // red wherever the tree holds bad.txt, and no Phase line to place it: bisected by prefix
    let make = |tree: &Path, _: &str| i32::from(tree.join("bad.txt").exists()) * 2;
    assert!(stepped(&w, &make, &direct::push, &|_| Ok(())));
    assert_eq!(bare_main(&origin), good);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["develop"], good.as_str());
    assert_eq!(l["pushed"], true);
    assert_eq!(l["tasks"], serde_json::json!(["77 T01"]));
}

#[test]
fn the_production_push_and_mirror_say_their_failures() {
    let dir = l7r_shared::tempdir::TempDir::new("direct-prod");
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
    l7r_gate_core::write_executable(&script, "#!/bin/sh\n[ \"$1\" = mirror ] || exit 9\necho 'sync-with-main: mirror cannot fast-forward' >&2\nexit 1\n");
    assert_eq!(
        direct::mirror(&tree),
        Err("sync-with-main: mirror cannot fast-forward".to_owned())
    );
    l7r_gate_core::write_executable(&script, "#!/bin/sh\n[ \"$1\" = mirror ]\n");
    assert_eq!(direct::mirror(&tree), Ok(()));
    l7r_gate_core::write_executable(&script, "#!/bin/sh\nexit 3\n");
    assert_eq!(
        direct::mirror(&tree),
        Err("the mirror refresh failed".to_owned())
    );
}

/// Feature 77's open boxes and its ticked ones (archived in tasks-done.md by the tick) as origin's main holds them.
fn main_boxes(origin: &Path) -> String {
    let at = |f: &str| {
        git(
            origin,
            &["show", &format!("refs/heads/main:specs/77-x/{f}")],
        )
    };
    format!("{}\n{}", at("tasks.md"), at("tasks-done.md"))
}

/// A done ref for `task` at `sha`.
fn done_ref(w: &World, task: &str, sha: &str) {
    let name = format!("{}77-{task}", l7r_gate_task::builder_done::REFS);
    git(&w.root, &["update-ref", &name, sha]);
}

fn done_refs_left(w: &World) -> String {
    git(
        &w.root,
        &[
            "for-each-ref",
            "--format=%(refname)",
            l7r_gate_task::builder_done::REFS,
        ],
    )
}

/// The `owed` lines of the direct route's ticks.
fn tick_owed(w: &World) -> Vec<Value> {
    of(w, "owed")
        .into_iter()
        .filter(|l| l["why"] == direct::TICK_OWED)
        .collect()
}

/// The route's ticks (461 T233): each hand-in put on main ticked, a refusal said, the ticks' push and its races.
mod ticks;

/// A picked hand-in whose box main lacks, ticked on develop (468 T278).
mod carried;

/// The ticks' round-arbiter fixes pending on a hand-in (464 T161, 468 T167, 468 T171) and their undo (465 T01).
mod fixes;

/// THE BLOCKING CHANGES' PICK ONTO MAIN LAYS NO BOX MAIN HOLDS AGAIN (477 T186): main holds T27 mid-file, and a filing (T26 appended)
/// then the change (T27 appended after it) picked onto it are git's clean merge laying T27 at the end again - `pick` goes through
/// `land`'s `pick_copy` as the hold-out's does (477 T183), the change's subject kept.
#[test]
fn the_blocking_pick_lays_no_box_main_already_holds_again() {
    let dir = l7r_gate_core::ci::fixtures::repo("direct-pick-box");
    let rel = "specs/484-x/tasks.md";
    let at = |text: &str| {
        commit(&dir, rel, text);
        git(&dir, &["rev-parse", "HEAD"])
    };
    let b0 = at("- [ ] T01 one\n- [ ] T02 two\n");
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    let main = at(&format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"));
    git(&dir, &["checkout", "-q", "--detach", &b0]);
    let filed = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T26 four\n";
    let filing = at(filed);
    let change = at(&format!("{filed}{boxed}"));
    let of = |sha: &str| crate::log::HandIn {
        feature: "484".to_owned(),
        tasks: vec!["T27".to_owned()],
        commit: sha.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let (f, c) = (of(&filing), of(&change));
    let tip = direct::pick(&dir, &main, &[&f, &c]).unwrap();
    let text = git(&dir, &["show", &format!("{tip}:{rel}")]);
    assert_eq!(text.matches("T27").count(), 1, "{text}");
    let subject = |s: &str| git(&dir, &["log", "-1", "--format=%s%x00%at", s]);
    assert_eq!(subject(&tip), subject(&change));
}
