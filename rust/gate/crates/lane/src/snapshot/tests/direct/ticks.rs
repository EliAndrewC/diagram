//! THE DIRECT ROUTE'S TICKS (461 T233, `direct.rs` step 4): every hand-in the route put on main ticked in one commit and pushed,
//! its done refs dropped; a refused tick, a closing tick's report, a spanning hand-in, the ticks' push refused or racing.

use std::cell::Cell;

use super::*;

#[test]
fn the_direct_route_ticks_every_hand_in_it_put_on_main_and_drops_their_done_refs() {
    let (w, origin) = world("direct-tick");
    // a blocking hand-in develop carried ahead of the other (468 T199: a non-blocking one is left to the batch), and a box no
    // hand-in names (left open)
    let ahead = handed_in(
        &w,
        "T02",
        "- [ ] T02 [blocking] [bugfix] an earlier fix\n- [ ] T08 nobody's yet",
        "",
    );
    not_first(&w, &ahead);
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
    assert!(boxes.contains("- [x] T02 [blocking] [bugfix]"), "{boxes}");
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
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    std::fs::write(
        side.join("specs/77-x/tasks.md"),
        "- [ ] T02 [bugfix] its own feature's part\n- [ ] T08 left open\n",
    )
    .unwrap();
    // its own subject, as a real hand-in's: the carried rule reads a commit by its author time and subject
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", "77 T02,78:T01 handed in"]);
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

#[test]
fn a_tick_refused_is_said_once_and_the_rest_still_tick() {
    let (w, origin) = world("direct-tick-refused");
    // the blocking hand-in also names a task with no box: that tick refuses
    let s = handed_in(
        &w,
        "T01,T09",
        &format!("- [ ] T04 another task's box\n{BLOCKING}"),
        "",
    );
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
    // a blocking hand-in spanning feature 78, which has no spec directory (468 T199: a non-blocking one would be left to the batch)
    let ahead = handed_in(
        &w,
        "T02,78:T03",
        "- [ ] T08 still open\n- [ ] T02 [blocking] a fix",
        "",
    );
    not_first(&w, &ahead);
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

/// 468 T69: the ticks' push refused where `origin`'s main cannot be fetched is no race - nothing to tick again on - so the refusal
/// is said as it came, after one push.
#[test]
fn the_ticks_push_refused_with_main_unfetchable_is_said_as_it_came() {
    let (w, _origin) = world("direct-tick-unfetched");
    let line = format!("- [ ] T08 still open\n{BLOCKING}");
    let s = handed_in(&w, "T01", &line, "");
    done_ref(&w, "T01", &s);
    let tries = Cell::new(0);
    // the route's push goes; the ticks' push is refused and origin is gone before the fetch that looks for a race
    let push = |tree: &Path, to: &str| {
        if to == s {
            return direct::push(tree, to);
        }
        tries.set(tries.get() + 1);
        git(
            tree,
            &["remote", "set-url", "origin", "/nonexistent-origin"],
        );
        Err("! [rejected] (fetch first)".to_owned())
    };
    assert!(stepped(&w, &|_, _| 0, &push, &|_| Ok(())));
    assert_eq!(tries.get(), 1);
    let l = &of(&w, direct::EVENT)[0];
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(
        why.contains("did not reach main: ! [rejected]") && !why.contains("lost a race"),
        "{why}"
    );
    assert_eq!(tick_owed(&w).len(), 1);
}
