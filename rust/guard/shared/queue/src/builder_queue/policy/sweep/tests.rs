use super::super::kept;
use super::super::tests::{names, sweep_world, tree};
use super::*;

// Would catch: a sweep that ranks again for each tree it fills, that starts a task beside a tree it took which its line overlaps, or that
// gives its ranking to whoever asks after it.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_fills_every_place_from_one_ranking_less_what_it_took() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let made = std::cell::Cell::new(0);
    let ask = || {
        let logs = Reading::new(common.clone());
        let r = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        (names(&r.work), r)
    };
    let at = |b: &str| clone.join(b).to_string_lossy().into_owned();
    let take = |taken: &[Tree]| karo_text::builder_pool::write(&common, taken).unwrap();
    take(&[tree(&at("b0"), "", &[]), tree(&at("b1"), "", &[])]);
    let sweep = Sweep::begin();
    let (first, _) = ask();
    for own in ["462 T1", "462 T2", "462 T3", "462 T4", "462 T5"] {
        assert!(first.contains(&own.to_owned()), "{own}: {first:?}");
    }
    assert_eq!(ask().0, first, "nothing taken");
    // T1's tree and T4's: T2 names T1's crate, T5 T4's file
    take(&[
        tree(&at("b0"), "462", &["T1"]),
        tree(&at("b1"), "462", &["T4"]),
    ]);
    let (second, r) = ask();
    assert_eq!(second, ["462 T3"]);
    assert_eq!(r.held.len(), 2);
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).unwrap().why.clone();
    assert!(why("462 T2").starts_with("overlaps 462 T1's held tree at "));
    assert!(why("462 T5").starts_with("overlaps 462 T4's held tree at "));
    assert_eq!(made.get(), 1);
    // a ranking past its bound is made again, and none outlives its sweep
    SWEEP.with_borrow_mut(|s| {
        let made = s.as_mut().unwrap().as_mut().unwrap();
        let back = std::time::Duration::from_secs(kept::HELD_SECS);
        made.at = made.at.checked_sub(back).unwrap();
    });
    assert_eq!((ask().0, made.get()), (second, 2));
    drop(sweep);
    let _ = (ask(), ask());
    assert_eq!(made.get(), 4);
}

// Would catch: the starts of a pass ending the ranking its notices are still to read, each of which then made its own.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_sweep_inside_another_shares_its_ranking_and_leaves_it_standing() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let made = std::cell::Cell::new(0);
    let ask = || {
        let logs = Reading::new(common.clone());
        let _ = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        made.get()
    };
    let pass = Sweep::begin();
    let starts = Sweep::begin();
    assert_eq!(ask(), 1);
    drop(starts);
    assert_eq!(ask(), 1);
    drop(pass);
    assert_eq!(ask(), 2);
}

// Would catch: work filed, landed, held or put first, or a repair owed, while a sweep fills its trees, passed over for the picks of a ranking
// made before it; or a ranking made again only because a tree took the repair.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn work_filed_held_put_first_or_owed_during_a_sweep_is_ranked_at_the_next_pick() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let made = std::cell::Cell::new(0);
    let rankings = || {
        let logs = Reading::new(common.clone());
        let _ = ranked(&clone, &logs, || {
            made.set(made.get() + 1);
            super::super::ranked_in(&clone, "", &logs)
        });
        made.get()
    };
    let git = |args: &[&str]| crate::testkit::git(&clone, args);
    let commit = ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q"];
    let _sweep = Sweep::begin();
    assert_eq!((rankings(), rankings()), (1, 1), "nothing moved");
    git(&["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!((rankings(), rankings()), (2, 2), "staging");
    git(&[&commit[..], &["--allow-empty", "-m", "filed"]].concat());
    assert_eq!((rankings(), rankings()), (3, 3), "the coordinator's HEAD");
    std::fs::write(common.join("pool-priority.json"), "{}").unwrap();
    assert_eq!((rankings(), rankings()), (4, 4), "a priority");
    std::fs::write(common.join("pool-hold.json"), "{}").unwrap();
    assert_eq!((rankings(), rankings()), (5, 5), "a hold");
    // what a start writes is no new work
    std::fs::write(common.join("task-starts.jsonl"), "").unwrap();
    assert_eq!(rankings(), 5, "a start");
    // the world's lane log holds its eject line
    let entry = r#"{"repair": "r1", "feature": "462-efficiency-backlog", "tasks": ["T5"], "kind": "fix", "batch": "462-1", "why": "unplaced", "units": [], "attempt": "a.log"}"#;
    std::fs::write(common.join("karo-lane/repairs.jsonl"), format!("{entry}\n")).unwrap();
    assert_eq!((rankings(), rankings()), (6, 6), "a repair");
    let at = clone.join("b0").to_string_lossy().into_owned();
    karo_text::builder_pool::write(&common, &[tree(&at, "462", &["T5"])]).unwrap();
    assert_eq!(rankings(), 6, "the repair taken");
}

// Would catch: a task whose builder ended too early while a sweep filled its trees, given to the next tree by the ranking made before its
// hold (S1929, 2026-12-26), or a hold lifted meanwhile that keeps its task from the picks.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_task_held_off_during_a_sweep_is_no_later_pick_of_it() {
    let (_dir, clone) = sweep_world();
    let common = clone.join(".git");
    let picks = || {
        let logs = Reading::new(common.clone());
        let r = ranked(&clone, &logs, || super::super::ranked_in(&clone, "", &logs));
        names(&r.work)
    };
    let has = || picks().contains(&"462 T3".to_owned());
    let _sweep = Sweep::begin();
    assert!(has());
    let now = "2026-12-26T14:11:51Z";
    let mv = serde_json::json!({"move": super::super::early::EARLY, "task": "462 T3", "why": "too early", "until": "2999-01-01T00:00:00Z"});
    karo_lane::lane_log::write::append(&common, now, "move", &mv).unwrap();
    assert!(!has(), "held off");
    let lifted = super::super::early::clear(&common, &clone, &["462 T3".to_owned()], now);
    assert_eq!(lifted, ["462 T3"]);
    assert!(has(), "lifted");
}
