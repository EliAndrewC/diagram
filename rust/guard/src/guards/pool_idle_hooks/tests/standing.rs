//! RED FIRST (468 T107; the GM 2026-12-03: "make each say a thing once until it changes ... block only when a decision is new"): an
//! escape the session gave over a free tree and a pick STANDS - a later stop of the same session over the same free trees and the
//! same pick is not held again - until a tree frees that was not free at the escape, the pick changes, or a compaction forgets it.
// GUARD_EDIT_OK: feature 468 T107 - the standing escape's tests

use std::path::Path;

use serde_json::{json, Value};

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said, GUARD};
use crate::protocol::{run, Event};

fn of(session: &str, message: &str) -> Value {
    let mut s = stop(message);
    s["session_id"] = json!(session);
    s
}

fn held(said: &Said) -> bool {
    refusal(said).is_some_and(|r| r.contains("is free"))
}

/// The pool: `c-b0` held by T5, `c-b1` free, and `c-b2` free since `since` where it is given (else held by T9).
fn pool(dir: &Path, clone: &Path, since: Option<&str>) {
    std::fs::create_dir_all(dir.join("c-b2")).unwrap();
    let b2 = since.map_or_else(
        || json!({"tree": dir.join("c-b2"), "feature": "451", "tasks": ["T9"], "since": ""}),
        |s| json!({"tree": dir.join("c-b2"), "feature": "", "tasks": [], "since": s}),
    );
    let pool = json!({"trees": [
        {"tree": dir.join("c-b0"), "feature": "451", "tasks": ["T5"], "since": ""},
        {"tree": dir.join("c-b1"), "feature": "", "tasks": [], "since": ""},
        b2,
    ]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
}

#[test]
fn an_escaped_pick_holds_no_later_stop_until_a_tree_frees_or_the_pick_changes() {
    let (dir, clone) = world(
        "standing",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n- [ ] T9 open\n",
    );
    pool(&dir, &clone, Some("2026-12-03T04:00:00Z"));
    let at = |message: &str| judge(&of("s1", message), Some(&clone), 4);
    assert!(held(&at("done")));
    let plan = "POOL_IDLE_OK: the GM's structural-first plan";
    assert_eq!(
        at(plan),
        Said::Escaped("the GM's structural-first plan".to_owned())
    );
    // the same free trees and pick: the escape stands, stop after stop
    assert_eq!(refusal(&at("done")), None);
    assert_eq!(refusal(&at("Waiting.")), None);
    // another session gave no escape: held
    assert!(held(&judge(&of("s2", "done"), Some(&clone), 4)));
    // a tree TAKEN frees nothing new: still standing
    pool(&dir, &clone, None);
    assert_eq!(refusal(&at("done")), None);
    // GUARD_EDIT_OK: feature 468 T130 - a tree freed since the escape over the same pick and next picks is no new decision
    // a tree freed since the escape (a new `since`) over the same pick and the same next picks: no new decision, still standing
    pool(&dir, &clone, Some("2026-12-03T05:00:00Z"));
    assert_eq!(refusal(&at("done")), None);
    // a tree freed since, and a next pick changed (an entry queued): held, a new decision
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\nT9 fix crates=rust/x files=-\n",
    );
    pool(&dir, &clone, Some("2026-12-03T05:30:00Z"));
    assert!(held(&at("done")));
    assert_eq!(refusal(&at(plan)), None);
    assert_eq!(refusal(&at("done")), None);
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    // the next pick changed back, no tree freed since: standing (the pick is the same)
    assert_eq!(refusal(&at("done")), None);
    // the pick changes: held, naming the new pick
    put(
        &clone.join("specs/451-x/queue.txt"),
        "T4 fix crates=rust/gate files=-\n",
    );
    assert!(matches!(at("done"), Said::Held(i) if i.tasks == "451 T4"));
    // a SCHED_OK that passes over the only pick stands as POOL_IDLE_OK does
    assert_eq!(at("SCHED_OK: 451 T4 waits on the GM's word"), Said::Quiet);
    assert_eq!(refusal(&at("done")), None);
    // GUARD_EDIT_OK: feature 468 T163 - a SCHED_OK is remembered in make pool-hold's record, which a compaction does not forget
    // the SCHED_OK is remembered beyond the session (468 T163): lifted, and a compaction forgets what was said: held in full again
    let common = clone.join(".git");
    assert_eq!(crate::shared::pool_hold::clear(&common, &[]), ["451 T4"]);
    let file = crate::shared::once::file(&common, &of("s1", "")).unwrap();
    crate::shared::once::forget(Some(&file), "compact");
    assert!(held(&at("done")));
}

// GUARD_EDIT_OK: feature 468 T130 - a record kept before T130, with no next picks, keeps T107's rule
/// 468 T130: a record kept before the next picks were (no `next`) stands only while no tree is freed since - T107's rule - so a
/// session's record from an older build is never read as "the same next picks".
#[test]
fn a_record_with_no_next_picks_holds_a_freed_tree_as_before() {
    let (dir, clone) = world(
        "standing-old",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n- [ ] T9 open\n",
    );
    pool(&dir, &clone, Some("2026-12-03T04:00:00Z"));
    let at = |message: &str| judge(&of("s1", message), Some(&clone), 4);
    assert!(matches!(
        at("POOL_IDLE_OK: the GM's structural-first plan"),
        Said::Escaped(_)
    ));
    let common = clone.join(".git");
    let file = crate::shared::once::file(&common, &of("s1", "")).unwrap();
    let mut k = crate::shared::once::kept(Some(&file), "pool-idle-standing").unwrap();
    assert!(k["next"].is_array(), "{k}");
    k.as_object_mut().unwrap().remove("next");
    crate::shared::once::keep(Some(&file), "pool-idle-standing", k);
    // no tree freed since: stands
    assert_eq!(refusal(&at("done")), None);
    // a tree freed since, the next picks unchanged but unrecorded: held, as T107 held it
    pool(&dir, &clone, Some("2026-12-03T05:00:00Z"));
    assert!(held(&at("done")));
}

// GUARD_EDIT_OK: feature 468 T130 - a pick the session holds for the GM's go (make pool-hold) is passed over by the policy
/// 468 T130: a pick the session holds for the GM's go (`make pool-hold`) is passed over, the next named in its place; with every pick
/// held, nothing holds the stop - and no `POOL_IDLE_OK` is asked, turn after turn; the hold cleared, the pick is named again.
#[test]
fn a_pick_held_for_the_gm_s_go_is_passed_over_with_no_escape_said() {
    use crate::shared::pool_hold;
    let (_dir, clone) = world(
        "pool-hold",
        "T3 fix crates=rust/guard files=-\nT4 fix crates=rust/gate files=-\n",
    );
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    let common = clone.join(".git");
    let at = || judge(&of("s1", "done"), Some(&clone), 4);
    assert!(matches!(at(), Said::Held(i) if i.tasks == "451 T3"));
    let names = pool_hold::parse("451 T3").unwrap();
    pool_hold::set(
        &common,
        &names,
        "a round-two pick, the GM's go",
        "2026-12-03T11:10:00Z",
    )
    .unwrap();
    assert!(matches!(at(), Said::Held(i) if i.tasks == "451 T4"));
    pool_hold::set(
        &common,
        &pool_hold::parse("451 T4").unwrap(),
        "the GM's go too",
        "2026-12-03T11:11:00Z",
    )
    .unwrap();
    assert_eq!(at(), Said::Quiet);
    assert_eq!(at(), Said::Quiet);
    let _ = pool_hold::clear(&common, &[]);
    assert!(matches!(at(), Said::Held(i) if i.tasks == "451 T3"));
}

#[test]
fn the_guard_passes_a_stop_under_a_standing_escape() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("standing-run", "T3 fix crates=rust/guard files=-\n");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |message: &str| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: of("s1", message),
        };
        run(&mut event, &[GUARD]).stdout
    };
    assert!(ask("done").contains("\"decision\":\"block\""));
    assert_eq!(ask("POOL_IDLE_OK: the count is held for a measurement"), "");
    let again = ask("done");
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert_eq!(again, "");
}

/// The pick an escape stands over: the first unlisted task where the policy names one, else the READY entry.
#[test]
fn the_pick_is_the_first_unlisted_task_else_the_entry() {
    use crate::guards::pool_idle_hooks::standing::pick;
    use crate::shared::builder_queue::{Idle, Unlisted};
    let mut i = Idle {
        tree: "t".into(),
        tasks: "451 T3".to_owned(),
        command: "make builder-brief T=T3".to_owned(),
        flag: String::new(),
        why: String::new(),
        unlisted: Vec::new(),
        next: Vec::new(),
        blocking: false,
    };
    assert_eq!(pick(&i), "451 T3 make builder-brief T=T3");
    i.unlisted.push(Unlisted {
        tasks: "451 T7".to_owned(),
        kind: "fix".to_owned(),
        command: "make queue-add F=451 T=T7 KIND=fix".to_owned(),
    });
    assert_eq!(pick(&i), "451 T7 make queue-add F=451 T=T7 KIND=fix");
}
