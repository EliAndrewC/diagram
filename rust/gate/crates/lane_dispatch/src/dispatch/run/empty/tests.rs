// Would catch a sweep that leaves a builder's place empty and says nothing, one that writes the same line at every poll, and a reason
// that is not the one that ended the sweep.

use karo_lane::tiers::{set, BUILDER_COUNT, RUN_DISPATCH, START_ROOM_MIB};
use karo_text::builder_pool::{self, Tree};

use super::super::several::{fill, NO_MEMORY, NO_PICK, USED_UP};
use super::super::tests::{moves_named, run_list, BY};
use super::super::{handouts, CGROUP};
use super::{said, PLACES};
use crate::dispatch::stand::repo;
use crate::dispatch::PROGRAM;

const NOW: &str = "2026-12-26T02:28:13Z";

// `n` trees of `common`'s pool, the first `held` of them held.
fn pool(common: &std::path::Path, n: usize, held: usize) {
    let at = |i: usize| {
        let tree = common.parent().unwrap().join(format!(".worktrees/b{i}"));
        std::fs::create_dir_all(&tree).unwrap();
        let on = i <= held;
        Tree {
            tree,
            feature: if on { "900" } else { "" }.to_owned(),
            tasks: on.then(|| format!("T{i}")).into_iter().collect(),
            since: NOW.to_owned(),
        }
    };
    builder_pool::write(common, &(1..=n).map(at).collect::<Vec<_>>()).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn places_left_empty_are_said_once_with_their_reason_and_once_when_filled() {
    let (t, common) = repo("s1815-places");
    set(t.path(), BUILDER_COUNT, "3", BY).unwrap();
    let line = |why: &str| {
        let made = said(&common, NOW, why, false);
        made.first().map(|l| {
            (
                l["empty"].as_u64().unwrap(),
                l["why"].as_str().unwrap().to_owned(),
            )
        })
    };
    // no pool, then every place filled
    assert_eq!(line(NO_PICK), None);
    pool(&common, 3, 3);
    assert_eq!(line(NO_PICK), None);
    pool(&common, 3, 1);
    assert_eq!(line(NO_MEMORY), Some((2, NO_MEMORY.to_owned())));
    assert_eq!(line(NO_MEMORY), None);
    let (n, why) = line(NO_PICK).unwrap();
    assert!(n == 2 && why.starts_with("no task can start"), "{why}");
    // no tree on disk and as many as the count: none may be made
    for i in 1..=3 {
        std::fs::remove_dir_all(t.path().join(format!(".worktrees/b{i}"))).unwrap();
    }
    assert_eq!(
        line(NO_PICK).unwrap().1,
        "no tree is free and the pool may make none"
    );
    karo_lane::pool_hold::pause(&common, "the GM", NOW).unwrap();
    assert_eq!(line(NO_PICK).unwrap().1, "the pool is paused");
    pool(&common, 3, 3);
    assert_eq!(line(NO_PICK), Some((0, String::new())));
    assert_eq!(moves_named(&common, PLACES).len(), 5);
}

// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_sweep_s_fill_says_why_it_began_no_more() {
    let (t, common) = repo("s1815-fill");
    let why = |env: &(dyn Fn(&str) -> Option<String> + Sync), cmd: &str, most: usize| {
        let pick = |back: &[String]| {
            back.is_empty()
                .then(|| ("900 T1".to_owned(), cmd.to_owned()))
        };
        fill(&common, env, (NOW, 60.0), &pick, most).why
    };
    // a start asks for its program first, on its own thread, which then has the described git the held-back heads are read from
    let share = t.sharing();
    let env = |k: &str| {
        (k == PROGRAM).then(|| {
            share();
            "true".to_owned()
        })
    };
    // no list and no stand-in for one
    assert_eq!(why(&env, "exit 2", 1), NO_PICK);
    run_list(&common, &["900 T1"], NOW);
    assert_eq!(why(&env, "exit 2", 0), USED_UP);
    let refused = why(&env, "echo 'builder-tree: refused - no disk'; exit 2", 2);
    let brief = refused.starts_with("900 T1 started no builder: refused: ");
    assert!(brief && refused.contains("no disk"), "{refused}");
    // the refused task is held back, so there is no pick
    assert_eq!(why(&env, "exit 2", 2), NO_PICK);
    set(t.path(), START_ROOM_MIB, "100", BY).unwrap();
    let cg = t.path().join("cg");
    std::fs::create_dir_all(&cg).unwrap();
    for (name, text) in [
        ("memory.max", "104857600\n"),
        ("memory.stat", "anon 104857600\n"),
    ] {
        std::fs::write(cg.join(name), text).unwrap();
    }
    let full = |k: &str| (k == CGROUP).then(|| cg.to_string_lossy().into_owned());
    assert_eq!(why(&full, "exit 2", 2), NO_MEMORY);
}

// The sweep itself says it, under a wind-down too.
// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_sweep_says_the_places_it_left_and_a_wind_down_says_its_own_reason() {
    let (t, common) = repo("s1815-sweep");
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    set(t.path(), BUILDER_COUNT, "2", BY).unwrap();
    pool(&common, 2, 1);
    let _ = handouts(&common, &|_| None, NOW);
    let last = || {
        moves_named(&common, PLACES).pop().unwrap()["why"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(last().starts_with("no task can start"), "{}", last());
    let hold = karo_lane::lane_hold::Hold {
        utc: NOW.to_owned(),
        reason: "winding".to_owned(),
        who: "test".to_owned(),
        wind_down: true,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    let _ = handouts(&common, &|_| None, NOW);
    assert!(last().starts_with("the lane is wound down"), "{}", last());
}
