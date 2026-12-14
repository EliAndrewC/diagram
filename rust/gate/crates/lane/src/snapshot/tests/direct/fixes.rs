//! THE DIRECT ROUTE'S TICKS AND THE ROUND ARBITER'S FIXES (464 T161, 468 T167, 468 T171; read from the tracked rows since 486 T16,
//! plan D8): a tooling fix pending on a ticked hand-in's task holds no tick and is done where the task is ticked, nothing written
//! for it; a home's hold excused once its carrier's tick goes; a refused carrier's fix still open.

use super::*;

/// 464 T161, as 486 T16 reads it: a round arbiter's tooling fix pending on the blocking hand-in's task (`make arbiter-fix-done
/// LANDING=`'s `pending` row) holds no tick of it, and once the direct route ticks the task the fix is done on main - the tick
/// commit writes no row of its own (ask:lane-43-end, pending on 464 T158, held every tick of 464 until re-recorded by hand, 2026-12-01).
#[test]
fn the_direct_routes_tick_of_the_task_a_fix_is_pending_on_leaves_it_done_on_main() {
    use l7r_gate_reviews::reviews::closing::open_fixes;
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
    let rows = format!("{open}\n{}\n", pending("ask:lane-43-end", "77 T01"));
    std::fs::write(side.join("specs/77-x/arbiter.jsonl"), &rows).unwrap();
    handed_in(&w, "T01", &format!("- [ ] T08 still open\n{BLOCKING}"), "");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T01"]), "{l}");
    let log = git(
        &origin,
        &["show", "refs/heads/main:specs/77-x/arbiter.jsonl"],
    );
    assert_eq!(log, rows.trim_end());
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
}

/// 464 T161: a fix pending on a task whose tick is refused stays open, holding the tick of its feature's other task; nothing is
/// written for it.
#[test]
fn a_refused_tick_leaves_its_pending_arbiter_fix_open() {
    let (w, origin) = world("direct-arbiter-fix-refused");
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    let open = serde_json::json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix"});
    let rows = format!("{open}\n{}\n", pending("ask:x", "77 T09"));
    std::fs::write(side.join("specs/77-x/arbiter.jsonl"), &rows).unwrap();
    // T09 has no box: its tick would refuse - the fix still open, carried by no tick that goes (feature 379), so T01's is refused;
    // T09 after T01 (468 T199: a non-blocking change ahead of it would be left to the batch, never ticked here), so T01 is taken
    // first and moved alone
    handed_in(&w, "T01", BLOCKING, "");
    handed_in(&w, "T09", "- [ ] T08 still open", "");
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
    assert_eq!(log, rows.trim_end());
}

/// 468 T167's fixture: feature 78's arbiter log holding the open fix `ask:home`, pending on 77's T02 (486 T16: its `pending` row), and each feature's tasks.md with a box left open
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
    let rows = format!("{open}\n{}\n", pending("ask:home", "77 T02"));
    std::fs::write(side.join("specs/78-y/arbiter.jsonl"), rows).unwrap();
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

/// A `pending` row of `trigger` on `task` (`<feature number> <task>`), as `make arbiter-fix-done LANDING=` writes it (486 T11).
fn pending(trigger: &str, task: &str) -> Value {
    serde_json::json!({"fix_of": trigger, "status": "pending", "note": "built", "test": "tests/t.rs", "task": task})
}

/// 78's arbiter log on main.
fn home_log_on_main(origin: &Path) -> String {
    git(
        origin,
        &["show", "refs/heads/main:specs/78-y/arbiter.jsonl"],
    )
}

/// 468 T167 (f235): a home's hand-in that comes BEFORE its carrier's in the move is refused by the hold at first, then ticked
/// again once the carrier's tick has gone - both ticked in one commit, chain order kept, no row written (486 T16).
#[test]
fn a_home_hand_in_before_its_carrier_s_is_ticked_once_the_carrier_s_tick_goes() {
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
    handed_in_as(
        &w,
        &side,
        &[("77-x", "- [ ] T02 [blocking] the carrier")],
        "77 T02",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01", "77 T02"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(home_log_on_main(&origin).matches("ask:home").count(), 2);
}

/// 468 T167 (f235): one hand-in owning both features, its home's feature first - the home held until the carrier's tick goes in
/// the same hand-in, then ticked; no row written (486 T16).
#[test]
fn a_hand_in_owning_home_and_carrier_ticks_the_home_after_the_carrier() {
    let (w, origin) = world("direct-home-same-hand-in");
    let side = home_and_carrier(&w);
    handed_in_as(
        &w,
        &side,
        &[("78-y", BLOCKING), ("77-x", "- [ ] T02 the carrier")],
        "78 T01,77:T02",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01", "77 T02"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(home_log_on_main(&origin).matches("ask:home").count(), 2);
}

/// 468 T167 (f235), AS 486 T16 READS IT: one hand-in owning both features whose carrier's tick is refused (no box). 477 T518 read
/// the fix landed once main held its commit, whatever its tick (lane-469's deadlock of landing ticks, 2026-12-14); since 486 T16
/// the fix is done only where its task's hand-in ticks it (plan D8), and a landing ticks nothing (486 T07) - so the home stays held
/// with the carrier, nothing written, the fix open on main.
#[test]
fn a_carrier_s_refused_tick_leaves_its_fix_open_and_its_home_held() {
    let (w, origin) = world("direct-home-carrier-refused");
    let side = home_and_carrier(&w);
    let open = serde_json::json!({"trigger": "ask:home", "fix": "open", "tooling_fix": "the fix"});
    let rows = format!("{open}\n{}\n", pending("ask:home", "77 T09"));
    std::fs::write(side.join("specs/78-y/arbiter.jsonl"), &rows).unwrap();
    handed_in_as(&w, &side, &[("78-y", BLOCKING)], "78 T01,77:T09");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!([]), "{l}");
    let why = l["tick_why"].to_string();
    assert!(
        why.contains("78 T01: ") && why.contains("77 T09: "),
        "{why}"
    );
    assert_eq!(home_log_on_main(&origin), rows.trim_end());
}

/// 468 T171 (f236): a carrier whose box is already ticked at the tree's HEAD (ticked in an earlier step, archived, so never ticked
/// again and never in the move's ticks gone) still counts as gone - its home's hold is excused, no row written (486 T16).
#[test]
fn a_carrier_already_ticked_on_main_excuses_its_home_s_hold() {
    let (w, origin) = world("direct-carrier-ticked");
    let side = home_and_carrier(&w);
    handed_in_as(
        &w,
        &side,
        &[("78-y", BLOCKING), ("77-x", "- [x] T02 the carrier")],
        "78 T01,77:T02",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, direct::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["78 T01"]), "{l}");
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(home_log_on_main(&origin).matches("ask:home").count(), 2);
}
