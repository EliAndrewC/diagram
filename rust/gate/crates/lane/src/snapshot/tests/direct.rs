//! THE BLOCKING CLASS'S DIRECT ROUTE (feature 461 T232, `direct.rs`): a move of `develop` over a `[blocking]` task's hand-in
//! fast-forwards main (a fixture bare origin, never the real one) to `develop`'s tip at once - a green snapshot's move and a
//! bisection's green prefix alike - the mirror refreshed and one `direct` line written; a non-blocking move pushes nothing; main
//! moved ahead (no ancestor), already holding the tip, or gone, and a refused push each leave it to the batch, the line saying why.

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
    commit(&side, &tasks, &text);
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

#[test]
fn a_green_move_over_a_blocking_hand_in_fast_forwards_main_and_refreshes_the_mirror() {
    let (w, origin) = world("direct-green");
    let before = bare_main(&origin);
    // non-blocking work ahead of the blocking hand-in rides with it: main takes develop's whole tip
    handed_in(&w, "T02", "- [x] T02 [bugfix] an ordinary fix", "");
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

#[test]
fn main_moved_since_staging_took_it_is_no_fast_forward_and_is_left_to_the_batch() {
    let (w, origin) = world("direct-moved");
    let s = handed_in(&w, "T01", BLOCKING, "");
    // while the checks run, another writer moves main on origin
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
    let make = |_: &Path, _: &str| {
        commit(&other, "moved.txt", "m\n");
        git(&other, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        0
    };
    let pushed =
        |_: &Path, _: &str| -> Result<(), String> { panic!("no push where main is no ancestor") };
    assert!(stepped(&w, &make, &pushed, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), s);
    let moved = bare_main(&origin);
    assert_ne!(moved, s);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], false);
    assert_eq!(l["main"], moved.as_str());
    let why = l["why"].as_str().unwrap();
    assert!(
        why.contains("is not an ancestor of develop") && why.contains("left to the batch"),
        "{why}"
    );
    assert!(l["mirror"].is_null());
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

#[test]
fn the_direct_route_ticks_every_hand_in_it_put_on_main_and_drops_their_done_refs() {
    let (w, origin) = world("direct-tick");
    // a non-blocking hand-in develop carried ahead of the blocking one, and a box no hand-in names (left open)
    let ahead = handed_in(
        &w,
        "T02",
        "- [ ] T02 [bugfix] an ordinary fix\n- [ ] T08 nobody's yet",
        "",
    );
    let s = handed_in(&w, "T01", BLOCKING, "");
    done_ref(&w, "T02", &ahead);
    done_ref(&w, "T01", &s);
    // 463 T155: and T01's handout's task branch, dropped as its done ref is
    git(&w.root, &["update-ref", "refs/heads/task/77-T01", &s]);
    let mirrored = Cell::new(0);
    let mirror = |_: &Path| {
        mirrored.set(mirrored.get() + 1);
        Ok(())
    };
    assert!(stepped(&w, &|_, _| 0, &direct::push, &mirror));
    // main took develop's tip, then ONE tick commit on it
    let main = bare_main(&origin);
    assert_eq!(git(&origin, &["rev-parse", &format!("{main}^")]), s);
    let boxes = main_boxes(&origin);
    assert!(boxes.contains("- [x] T01 [blocking]"), "{boxes}");
    assert!(boxes.contains("- [x] T02 [bugfix]"), "{boxes}");
    assert!(boxes.contains("- [ ] T08 nobody's yet"), "{boxes}");
    assert_eq!(mirrored.get(), 1);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T02", "77 T01"]));
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(done_refs_left(&w), "");
    assert_eq!(git(&w.root, &["for-each-ref", "refs/heads/task/"]), "");
}

/// 468 T148: the direct route's tick of the feature's last open box, with no report.md, writes the report first and its tick commit
/// carries it to main (the tick refused "has no report.md" before, the batch's session writing it by hand: 471 T26, 474 T51, 464 T178).
#[test]
fn the_direct_routes_tick_of_the_last_box_writes_the_feature_report_into_its_tick_commit() {
    let (w, origin) = world("direct-tick-report");
    // a three-digit feature, as `make feature-report` finds a spec directory (`specs/<NNN>-*`)
    let s = handed_in_to(&w, "770-x", "T01", BLOCKING, "");
    let done = format!("{}770-T01", l7r_gate_task::builder_done::REFS);
    git(&w.root, &["update-ref", &done, &s]);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["770 T01"]), "{l}");
    let files = git(
        &origin,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            "refs/heads/main",
            "specs/770-x/",
        ],
    );
    assert!(files.contains("specs/770-x/report.md"), "{files}");
    let ticked = git(
        &origin,
        &["show", "refs/heads/main:specs/770-x/tasks-done.md"],
    );
    assert!(ticked.contains("- [x] T01 [blocking]"), "{ticked}");
}

/// 464 T129: a repair spanning features (`77 T02,78:T01`, filed under 77 once 78's T01 was ejected, 464 T111) is read per
/// feature on the direct route - its blocking task found in 78's tasks.md, and each task ticked in its own feature's.
#[test]
fn a_hand_in_spanning_features_is_blocking_by_its_other_feature_s_box_and_ticks_each_in_its_own() {
    let (w, origin) = world("direct-spanning");
    // 78's tasks.md on main from the start, its T01 box blocking
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/78-y")).unwrap();
    // each feature keeps a box open, so neither tick is its feature's last (which owes the closing check)
    std::fs::write(
        side.join("specs/78-y/tasks.md"),
        format!("{BLOCKING}\n- [ ] T08 left open\n"),
    )
    .unwrap();
    commit(
        &side,
        "specs/77-x/tasks.md",
        "- [ ] T02 [bugfix] its own feature's part\n- [ ] T08 left open\n",
    );
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": "77 T02,78:T01",
        "commit": sha, "handed_in": true});
    std::fs::write(
        w.common.join(l7r_shared::builder_queue::LOG),
        format!("{line}\n"),
    )
    .unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    let main = bare_main(&origin);
    assert_eq!(
        git(&origin, &["rev-parse", &format!("{main}^")]),
        sha,
        "{l}"
    );
    assert_eq!(l["tasks"], serde_json::json!(["77 T02,78:T01"]));
    assert_eq!(l["ticked"], serde_json::json!(["77 T02", "78 T01"]));
    assert!(l["tick_why"].is_null(), "{l}");
    assert!(main_boxes(&origin).contains("- [x] T02 [bugfix]"));
    let done78 = git(
        &origin,
        &["show", "refs/heads/main:specs/78-y/tasks-done.md"],
    );
    assert!(done78.contains("- [x] T01 [blocking]"), "{done78}");
}

/// The `owed` lines of the direct route's ticks.
fn tick_owed(w: &World) -> Vec<Value> {
    of(w, "owed")
        .into_iter()
        .filter(|l| l["why"] == direct::TICK_OWED)
        .collect()
}

#[test]
fn a_tick_refused_is_said_once_and_the_rest_still_tick() {
    let (w, origin) = world("direct-tick-refused");
    // a hand-in naming a task with no box: its tick refuses
    handed_in(&w, "T09", "- [ ] T04 another task's box", "");
    let s = handed_in(&w, "T01", BLOCKING, "");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let main = bare_main(&origin);
    assert_eq!(git(&origin, &["rev-parse", &format!("{main}^")]), s);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]));
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(why.starts_with("77 T09: "), "{why}");
    let owed = tick_owed(&w);
    assert_eq!(owed.len(), 1, "{owed:?}");
    let said = owed[0]["line"].as_str().unwrap();
    assert!(
        said.contains("77 T09") && said.contains("make tick"),
        "{said}"
    );
}

#[test]
fn the_ticks_push_refused_leaves_main_at_the_tip_and_the_done_ref_standing() {
    let (w, origin) = world("direct-tick-push");
    // a box left open, so the tick is no feature's last (whose close asks a report.md)
    let line = format!("- [ ] T08 still open\n{BLOCKING}");
    let s = handed_in(&w, "T01", &line, "");
    done_ref(&w, "T01", &s);
    // the route's push goes; the ticks' push (a commit on the tip) loses a race
    let push = |tree: &Path, to: &str| {
        if to == s {
            direct::push(tree, to)
        } else {
            Err("! [rejected] (fetch first)".to_owned())
        }
    };
    assert!(stepped(&w, &|_, _| 0, &push, &|_| Ok(())));
    assert_eq!(bare_main(&origin), s);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["pushed"], true);
    assert_eq!(l["ticked"], serde_json::json!([]));
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(
        why.contains("did not reach main: ! [rejected]") && why.contains("77 T01"),
        "{why}"
    );
    assert_eq!(tick_owed(&w).len(), 1);
    assert!(!done_refs_left(&w).is_empty());
}

/// 468 T69: the ticks' push that LOSES A RACE (main moved by another push between the route's push and the ticks') is not handed
/// to the session: the tree fetches main, ticks again on the new tip and pushes, so main holds both the racing commit and the ticks,
/// the done ref is dropped and no `owed` line is written (2026-12-02, after 4e986e34b5: eight ticks handed over as `make tick` calls).
#[test]
fn the_ticks_push_that_loses_a_race_is_ticked_again_on_the_new_main_and_pushed() {
    let (w, origin) = world("direct-tick-race");
    let line = format!("- [ ] T08 still open\n{BLOCKING}");
    let s = handed_in(&w, "T01", &line, "");
    done_ref(&w, "T01", &s);
    let race = w.root.with_file_name("race");
    let raced = Cell::new(false);
    // the route's push goes; before the ticks' first push another push moves main (a racing commit on the route's tip)
    let push = |tree: &Path, to: &str| {
        if to != s && !raced.replace(true) {
            git(
                &w.root,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "--detach",
                    &race.to_string_lossy(),
                    &s,
                ],
            );
            commit(&race, "race.txt", "raced\n");
            git(&race, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        }
        direct::push(tree, to)
    };
    assert!(stepped(&w, &|_, _| 0, &push, &|_| Ok(())));
    assert!(raced.get());
    let main = bare_main(&origin);
    let racing = git(&race, &["rev-parse", "HEAD"]);
    assert_eq!(git(&origin, &["rev-parse", &format!("{main}^")]), racing);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    assert!(main_boxes(&origin).contains("- [x] T01 [blocking]"));
    assert!(tick_owed(&w).is_empty());
    assert_eq!(done_refs_left(&w), "");
}

/// 468 T69: a race lost on every try - main moved before each of the ticks' pushes - is said once the tries run out, naming the
/// race, and owed as before; the tries are bounded.
#[test]
fn the_ticks_push_that_loses_every_race_is_said_naming_the_race() {
    let (w, origin) = world("direct-tick-races");
    let line = format!("- [ ] T08 still open\n{BLOCKING}");
    let s = handed_in(&w, "T01", &line, "");
    done_ref(&w, "T01", &s);
    let race = w.root.with_file_name("race");
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &race.to_string_lossy(),
            &s,
        ],
    );
    let raced = Cell::new(0);
    let push = |tree: &Path, to: &str| {
        if to != s {
            raced.set(raced.get() + 1);
            commit(&race, "race.txt", &format!("raced {}\n", raced.get()));
            git(&race, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        }
        direct::push(tree, to)
    };
    assert!(stepped(&w, &|_, _| 0, &push, &|_| Ok(())));
    assert_eq!(raced.get(), direct::RACE_TRIES);
    assert_eq!(bare_main(&origin), git(&race, &["rev-parse", "HEAD"]));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!([]));
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(
        why.contains("did not reach main: ") && why.contains("3 pushes, each lost a race"),
        "{why}"
    );
    assert_eq!(tick_owed(&w).len(), 1);
    assert!(!done_refs_left(&w).is_empty());
}

#[test]
fn a_hand_in_of_no_feature_and_a_tick_commit_refused_are_each_said() {
    let (w, origin) = world("direct-tick-commit");
    handed_in(&w, "T02", "- [ ] T08 still open\n- [ ] T02 a fix", "");
    // a hand-in of feature 78, which has no spec directory: its done line rewritten so
    handed_in(&w, "T03", "- [ ] T03 elsewhere", "");
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, text.replace("\"77 T03\"", "\"78 T03\"")).unwrap();
    let s = handed_in(&w, "T01", BLOCKING, "");
    // every commit refused by a hook: the route's push goes, the tick commit is never made
    let hooks = w.root.with_file_name("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    l7r_gate_core::write_executable(&hooks.join("pre-commit"), "#!/bin/sh\nexit 1\n");
    git(
        &w.root,
        &["config", "core.hooksPath", &hooks.to_string_lossy()],
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(bare_main(&origin), s);
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!([]));
    let why: Vec<&str> = l["tick_why"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(why[0], "78: no single specs/78* directory", "{why:?}");
    assert!(why[1].contains("77 T02, 77 T01"), "{why:?}");
    assert!(
        why[1].contains("the tick commit could not be made"),
        "{why:?}"
    );
}

/// 461 T247: a hand-in whose commit's message cannot be read (no such object) keeps its done line's tasks, as before.
#[test]
fn a_hand_in_whose_message_cannot_be_read_keeps_its_tasks() {
    let (w, _origin) = world("direct-completed-unread");
    let h = crate::log::HandIn {
        feature: "77".into(),
        tasks: vec!["T01".into(), "T02".into()],
        commit: "0".repeat(40),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    assert_eq!(direct::completed(&w.root, &h), h);
}

/// 464 T161: a round arbiter's tooling fix kept pending on the blocking hand-in's task (`make builder-done ... ARBITER_FIX=`, or
/// `make arbiter-fix-done LANDING=`) is settled by the direct route's tick: its done row rides in the tick commit, so the fix stands
/// open on main no longer (ask:lane-43-end, pending on 464 T158, held every tick of 464 until re-recorded by hand, 2026-12-01).
#[test]
fn the_direct_routes_tick_settles_the_arbiter_fix_pending_on_its_hand_in() {
    use l7r_gate_reviews::reviews::closing::{landing, open_fixes};
    let (w, origin) = world("direct-arbiter-fix");
    // the fix opened in 77's arbiter log, committed with the hand-in
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    let open = serde_json::json!({"trigger": "ask:lane-43-end", "fix": "open", "tooling_fix": "settle it on the direct route"});
    std::fs::write(side.join("specs/77-x/arbiter.jsonl"), format!("{open}\n")).unwrap();
    let s = handed_in(&w, "T01", &format!("- [ ] T08 still open\n{BLOCKING}"), "");
    let entry = serde_json::json!({"trigger": "ask:lane-43-end", "feature": "77-x", "task": "T01", "home": "77-x",
        "note": "built", "test": "tests/t.rs", "files": ["f.rs"], "utc": "2026-12-01T02:40:00Z", "commit": s});
    landing::add(&w.root, entry).unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]), "{l}");
    let log = git(
        &origin,
        &["show", "refs/heads/main:specs/77-x/arbiter.jsonl"],
    );
    assert!(
        log.contains("\"fix_of\":\"ask:lane-43-end\"") && log.contains("landed with 77-x T01"),
        "{log}"
    );
    let main_tree = w.root.with_file_name("main-view");
    git(
        &w.root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &main_tree.to_string_lossy(),
        ],
    );
    git(&main_tree, &["fetch", "-q", "origin", "main"]);
    git(&main_tree, &["checkout", "-q", "--detach", "FETCH_HEAD"]);
    assert!(open_fixes(&main_tree.join("specs/77-x")).is_empty());
    assert!(landing::pending(&w.root).is_empty());
}

/// 464 T161: a fix pending on a task whose tick is refused stays pending, its row put back at once - the tick that goes settles it.
#[test]
fn a_refused_tick_leaves_its_pending_arbiter_fix_open_and_pending() {
    use l7r_gate_reviews::reviews::closing::landing;
    let (w, origin) = world("direct-arbiter-fix-refused");
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    let open = serde_json::json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix"});
    std::fs::write(side.join("specs/77-x/arbiter.jsonl"), format!("{open}\n")).unwrap();
    // T09 has no box: its tick refuses, and T01's with it - the fix still open, carried by no tick that goes (feature 379)
    let t09 = handed_in(&w, "T09", "- [ ] T08 still open", "");
    handed_in(&w, "T01", BLOCKING, "");
    let entry = serde_json::json!({"trigger": "ask:x", "feature": "77-x", "task": "T09", "home": "77-x",
        "note": "built", "test": "tests/t.rs", "files": ["f.rs"], "utc": "2026-12-01T02:40:00Z", "commit": t09});
    landing::add(&w.root, entry).unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!([]), "{l}");
    assert!(
        l["tick_why"][1].as_str().unwrap().starts_with("77 T01: "),
        "{l}"
    );
    let log = git(
        &origin,
        &["show", "refs/heads/main:specs/77-x/arbiter.jsonl"],
    );
    assert!(!log.contains("fix_of"), "{log}");
    let here = std::fs::read_to_string(
        w.root
            .with_file_name("clone-check")
            .join("specs/77-x/arbiter.jsonl"),
    )
    .unwrap();
    assert!(!here.contains("fix_of"), "{here}");
    assert_eq!(landing::pending(&w.root).len(), 1);
}

/// 468 T167's fixture: feature 78's arbiter log holding the open fix `ask:home` and each feature's tasks.md with a box left open
/// (no tick is its feature's last), committed on `staging`; the side tree's path.
fn home_and_carrier(w: &World) -> PathBuf {
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/78-y")).unwrap();
    let open = serde_json::json!({"trigger": "ask:home", "fix": "open", "tooling_fix": "the fix"});
    std::fs::write(side.join("specs/78-y/arbiter.jsonl"), format!("{open}\n")).unwrap();
    std::fs::write(side.join("specs/78-y/tasks.md"), "- [ ] T08 still open\n").unwrap();
    commit(&side, "specs/77-x/tasks.md", "- [ ] T08 still open\n");
    git(
        &w.root,
        &["update-ref", STAGING, &git(&side, &["rev-parse", "HEAD"])],
    );
    side
}

/// A hand-in of one commit on `staging` holding each `(spec, box)`'s box, its `done` line's detail `detail`; its commit.
fn handed_in_as(w: &World, side: &Path, boxes: &[(&str, &str)], detail: &str) -> String {
    git(side, &["checkout", "-q", "--detach", STAGING]);
    for (spec, line) in boxes {
        let path = side.join(format!("specs/{spec}/tasks.md"));
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        std::fs::write(&path, format!("{text}{line}\n")).unwrap();
    }
    commit(side, "hand.txt", detail);
    let sha = git(side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": detail,
        "commit": sha, "handed_in": true});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let all = format!(
        "{}{line}\n",
        std::fs::read_to_string(&log).unwrap_or_default()
    );
    std::fs::write(log, all).unwrap();
    sha
}

/// The fix `ask:home` pending on 77's `task`, its home 78, carried by `commit`.
fn pend_home_fix(w: &World, task: &str, commit: &str) {
    let entry = serde_json::json!({"trigger": "ask:home", "feature": "77-x", "task": task, "home": "78-y",
        "note": "built", "test": "tests/t.rs", "files": ["f.rs"], "utc": "2026-12-05T02:40:00Z", "commit": commit});
    l7r_gate_reviews::reviews::closing::landing::add(&w.root, entry).unwrap();
}

/// 78's arbiter log on main.
fn home_log_on_main(origin: &Path) -> String {
    git(
        origin,
        &["show", "refs/heads/main:specs/78-y/arbiter.jsonl"],
    )
}

/// 468 T167 (f235): a home's hand-in that comes BEFORE its carrier's in the move is refused by the hold at first, then ticked
/// again once the carrier's tick has gone - both ticked in one commit, chain order kept, the row written once and the fix forgotten.
#[test]
fn a_home_hand_in_before_its_carrier_s_is_ticked_once_the_carrier_s_tick_goes() {
    use l7r_gate_reviews::reviews::closing::landing;
    let (w, origin) = world("direct-home-first");
    let side = home_and_carrier(&w);
    // the blocking hand-in at the tip: a blocking one ahead of others is taken first, alone (468 T44)
    handed_in_as(
        &w,
        &side,
        &[("78-y", "- [ ] T01 the home's task")],
        "78 T01",
    );
    let carrier = handed_in_as(
        &w,
        &side,
        &[("77-x", "- [ ] T02 [blocking] the carrier")],
        "77 T02",
    );
    pend_home_fix(&w, "T02", &carrier);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01", "77 T02"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    let log = home_log_on_main(&origin);
    assert_eq!(log.matches("\"fix_of\":\"ask:home\"").count(), 1, "{log}");
    assert!(log.contains("landed with 77-x T02"), "{log}");
    assert!(landing::pending(&w.root).is_empty());
}

/// 468 T167 (f235): one hand-in owning both features, its home's feature first - the home held until the carrier's tick goes in
/// the same hand-in, then ticked; one row.
#[test]
fn a_hand_in_owning_home_and_carrier_ticks_the_home_after_the_carrier() {
    use l7r_gate_reviews::reviews::closing::landing;
    let (w, origin) = world("direct-home-same-hand-in");
    let side = home_and_carrier(&w);
    let both = handed_in_as(
        &w,
        &side,
        &[("78-y", BLOCKING), ("77-x", "- [ ] T02 the carrier")],
        "78 T01,77:T02",
    );
    pend_home_fix(&w, "T02", &both);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01", "77 T02"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    let log = home_log_on_main(&origin);
    assert_eq!(log.matches("\"fix_of\":\"ask:home\"").count(), 1, "{log}");
    assert!(landing::pending(&w.root).is_empty());
}

/// 468 T167 (f235): one hand-in owning both features whose carrier's tick is refused (no box) - the home's hold is not excused, so
/// no row for the fix is written into the home's log, on main or in the tree, and the fix stays pending; the home is held with it
/// (379: a fix carried by no tick that goes holds the others).
#[test]
fn a_carrier_s_refused_tick_leaves_no_row_in_its_home_s_log_and_the_fix_pending() {
    use l7r_gate_reviews::reviews::closing::landing;
    let (w, origin) = world("direct-home-carrier-refused");
    let side = home_and_carrier(&w);
    let both = handed_in_as(&w, &side, &[("78-y", BLOCKING)], "78 T01,77:T09");
    pend_home_fix(&w, "T09", &both);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!([]), "{l}");
    let why: Vec<&str> = l["tick_why"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(why.iter().any(|w| w.starts_with("78 T01: ")), "{why:?}");
    assert!(why.iter().any(|w| w.starts_with("77 T09: ")), "{why:?}");
    assert!(!home_log_on_main(&origin).contains("fix_of"));
    let here = std::fs::read_to_string(
        w.root
            .with_file_name("clone-check")
            .join("specs/78-y/arbiter.jsonl"),
    )
    .unwrap();
    assert!(!here.contains("fix_of"), "{here}");
    assert_eq!(landing::pending(&w.root).len(), 1);
}

/// 468 T171 (f236): a carrier whose box is already ticked at the tree's HEAD (ticked in an earlier step, archived, so never ticked
/// again and never in the move's ticks gone) still counts as gone - its home's hold is excused and its fix settled, once.
#[test]
fn a_carrier_already_ticked_on_main_excuses_its_home_s_hold_and_settles_the_fix() {
    use l7r_gate_reviews::reviews::closing::landing;
    let (w, origin) = world("direct-carrier-ticked");
    let side = home_and_carrier(&w);
    let both = handed_in_as(
        &w,
        &side,
        &[("78-y", BLOCKING), ("77-x", "- [x] T02 the carrier")],
        "78 T01,77:T02",
    );
    pend_home_fix(&w, "T02", &both);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    let log = home_log_on_main(&origin);
    assert_eq!(log.matches("\"fix_of\":\"ask:home\"").count(), 1, "{log}");
    assert!(log.contains("landed with 77-x T02"), "{log}");
    assert!(landing::pending(&w.root).is_empty());
}

/// 465 T01: a log the refused tick's undo cannot put back is said in `why`, beside the feature; a settled fix whose ticks all went
/// hands its triggers on, and no fix does nothing.
#[test]
fn a_log_the_undo_cannot_put_back_is_said_and_a_settled_fix_hands_on_its_triggers() {
    use l7r_gate_reviews::reviews::closing::landing::Settled;
    let gone = std::env::temp_dir().join("l7r-465-t01-no-such-dir/arbiter.jsonl");
    let settled = || Settled {
        triggers: vec!["ask:x".to_owned()],
        rows: Vec::new(),
        homes: vec![(gone.clone(), Vec::new())],
    };
    let (mut why, mut triggers) = (Vec::new(), Vec::new());
    direct::after_ticks(Some(settled()), false, "77", &mut why, &mut triggers);
    assert_eq!(why.len(), 1, "{why:?}");
    let first = &why[0];
    let said = "77: arbiter-fix-landing.json: ";
    assert!(first.starts_with(said), "{first}");
    assert!(triggers.is_empty());
    direct::after_ticks(Some(settled()), true, "77", &mut why, &mut triggers);
    direct::after_ticks(None, false, "77", &mut why, &mut triggers);
    assert_eq!(triggers, ["ask:x"]);
    assert_eq!(why.len(), 1, "{why:?}");
}

/// 465 T01: a fix pending on the ticked task whose home's log cannot be written (here a link to a read-only file) is said in
/// `tick_why` and left pending; the task still ticks.
#[test]
fn a_pending_fix_whose_log_cannot_be_written_is_said_and_the_task_still_ticks() {
    use l7r_gate_reviews::reviews::closing::landing;
    use std::os::unix::fs::PermissionsExt;
    let (w, _origin) = world("direct-arbiter-fix-unwritable");
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    let open = serde_json::json!({"trigger": "ask:ro", "fix": "open", "tooling_fix": "the fix"});
    let target = w.root.with_file_name("read-only.jsonl");
    std::fs::write(&target, format!("{open}\n")).unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o444)).unwrap();
    std::os::unix::fs::symlink(&target, side.join("specs/77-x/arbiter.jsonl")).unwrap();
    let s = handed_in(&w, "T01", &format!("- [ ] T08 still open\n{BLOCKING}"), "");
    let entry = serde_json::json!({"trigger": "ask:ro", "feature": "77-x", "task": "T01", "home": "77-x",
        "note": "built", "test": "tests/t.rs", "files": ["f.rs"], "utc": "2026-12-01T02:40:00Z", "commit": s});
    landing::add(&w.root, entry).unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]), "{l}");
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(why.starts_with("77: arbiter-fix-landing.json: "), "{why}");
    assert_eq!(landing::pending(&w.root).len(), 1);
    assert_eq!(tick_owed(&w).len(), 1);
}

/// 465 T01: the pending file that cannot be written once the ticks pushed is said in `tick_why`; the ticks stand on main.
#[test]
fn a_pending_file_that_cannot_be_written_after_the_ticks_pushed_is_said() {
    use l7r_gate_reviews::reviews::closing::landing;
    use std::os::unix::fs::PermissionsExt;
    let (w, _origin) = world("direct-forget-unwritable");
    let s = handed_in(&w, "T01", &format!("- [ ] T08 still open\n{BLOCKING}"), "");
    // a fix pending on another feature's task: kept, so the file is written again, and it is read-only
    let entry = serde_json::json!({"trigger": "ask:other", "feature": "78-y", "task": "T05", "home": "78-y",
        "note": "built", "test": "tests/t.rs", "files": ["f.rs"], "utc": "2026-12-01T02:40:00Z", "commit": s});
    landing::add(&w.root, entry).unwrap();
    let file = w.common.join(landing::PENDING);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]), "{l}");
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(why.starts_with("arbiter-fix-landing.json: "), "{why}");
    assert_eq!(landing::pending(&w.root).len(), 1);
}
