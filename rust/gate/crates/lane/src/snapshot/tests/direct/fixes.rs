//! THE DIRECT ROUTE'S TICKS AND THE ROUND ARBITER'S FIXES (464 T161, 468 T167, 468 T171, 465 T01): a tooling fix pending on a ticked
//! hand-in's task settled into its tick commit, a home's hold excused once its carrier's tick goes, a refused tick's fix put back.

use super::*;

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
    // T09 has no box: its tick would refuse - the fix still open, carried by no tick that goes (feature 379), so T01's is refused;
    // T09 after T01 (468 T199: a non-blocking change ahead of it would be left to the batch, never ticked here), so T01 is taken
    // first and moved alone
    handed_in(&w, "T01", BLOCKING, "");
    let t09 = handed_in(&w, "T09", "- [ ] T08 still open", "");
    let entry = serde_json::json!({"trigger": "ask:x", "feature": "77-x", "task": "T09", "home": "77-x",
        "note": "built", "test": "tests/t.rs", "files": ["f.rs"], "utc": "2026-12-01T02:40:00Z", "commit": t09});
    landing::add(&w.root, entry).unwrap();
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!([]), "{l}");
    assert!(
        l["tick_why"][0].as_str().unwrap().starts_with("77 T01: "),
        "{l}"
    );
    let log = git(
        &origin,
        &["show", "refs/heads/main:specs/77-x/arbiter.jsonl"],
    );
    assert!(!log.contains("fix_of"), "{log}");
    let here = std::fs::read_to_string(w.check_tree().join("specs/77-x/arbiter.jsonl")).unwrap();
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
    // its own subject, as a real hand-in's: the carried rule reads a commit by its author time and subject
    std::fs::write(side.join("hand.txt"), detail).unwrap();
    git(side, &["add", "-A"]);
    git(side, &["commit", "-qm", &format!("{detail} handed in")]);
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
    // both blocking (468 T199: a non-blocking change is left to the batch, never ticked here), the home's read as a prefix already
    // run red, so it is not taken first alone (468 T44) and the move holds both, home first
    let home = handed_in_as(
        &w,
        &side,
        &[("78-y", "- [ ] T01 [blocking] the home's task")],
        "78 T01",
    );
    not_first(&w, &home);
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

/// 468 T167 (f235), AS 477 T518 CHANGED IT: one hand-in owning both features whose carrier's tick is refused (no box). Before T518
/// the home was held with it and the fix stayed pending - the deadlock of lane-469 (2026-12-14), where each task on main had its
/// tick refused for another's fix. The push put the fix's commit on `origin/main`, so the fix has landed whatever its tick: the
/// home ticks, its row (`landed with 77-x T09`) is written once into the home's log on main, and nothing stays pending; the
/// carrier's own tick is still refused for its missing box.
#[test]
fn a_carrier_s_refused_tick_still_settles_its_fix_on_main_and_ticks_the_home() {
    use l7r_gate_reviews::reviews::closing::landing;
    let (w, origin) = world("direct-home-carrier-refused");
    let side = home_and_carrier(&w);
    let both = handed_in_as(&w, &side, &[("78-y", BLOCKING)], "78 T01,77:T09");
    pend_home_fix(&w, "T09", &both);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01"]), "{l}");
    let why: Vec<&str> = l["tick_why"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(why.iter().all(|w| w.starts_with("77 T09: ")), "{why:?}");
    let log = home_log_on_main(&origin);
    assert_eq!(log.matches("\"fix_of\":\"ask:home\"").count(), 1, "{log}");
    assert!(log.contains("landed with 77-x T09"), "{log}");
    assert!(landing::pending(&w.root).is_empty());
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
        in_clone: Vec::new(),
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
