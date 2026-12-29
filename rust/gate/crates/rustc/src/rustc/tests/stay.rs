// The builds a run owes, on one place (`once.rs`, `slot/stay.rs`): a run that took a place a build stood in line again for each.

use std::collections::{BTreeMap, BTreeSet};

use karo_os::tool::Held;

use super::alone::{fixture, lane, since};
use super::joined::{all_four, run_on, two_families};
use super::phases::phases;
use super::pool::{comes_to, fifo_of, pool_at, pooled};
use super::slot::quick;
use super::*;
use crate::rustc::once::few_short;
use crate::rustc::slot::critical::wait_mark;
use crate::rustc::slot::pool::Pool;
use crate::rustc::slot::{around, around_small, Slots, STEP};

// A pooled run's slots under the tree's `.git/slots`: the wide, a lane one wide, no critical one.
fn sets(root: &Path) -> [Slots; 3] {
    let dir = root.join(".git/slots");
    let small = Slots {
        pool: Some(pool_at(&dir, 8, 2).lane()),
        ..lane(&dir, 1)
    };
    [pooled(&dir, 1), small, Slots::off()]
}

// Every cargo call's jobserver so far, one name a place taken.
fn joins(world: &World) -> Vec<String> {
    let text = std::fs::read_to_string(world.target.join("joins")).unwrap_or_default();
    text.lines().map(str::to_owned).collect()
}

fn one_place(joins: &[String]) -> bool {
    joins.iter().collect::<BTreeSet<_>>().len() == 1
}

fn test(root: &Path, world: &World) -> (crate::Reply, Vec<String>, Vec<String>) {
    let args = all_four();
    run_on(
        root,
        world,
        (false, &|| sets(root)),
        (&args, "test --no-run"),
    )
}

// Catches a wait a build after a family's joined build went red, and a place held while the tests run.
// Asserts COMPILER_PLACES_SHARED.one_wait_a_run.
#[test]
fn a_run_takes_one_place_for_all_its_builds_a_red_one_s_included_and_none_for_its_tests() {
    let (root, world) = two_families();
    std::fs::write(world.target.join("red"), "lane").unwrap();
    let slot = root.join(".git/slots/slot-0");
    // the look waits: a program another test starts holds a copy of the lock from its fork to its exec, long on a loaded machine,
    // while a place held over the tests is held for as long as the look waits
    let look = format!(
        "#!/bin/sh\nd=\"${{0%/*}}\"\nflock -w 10 {} true && echo free >> \"$d/looks\"\necho 'test result: ok. 1 passed'\n",
        slot.display()
    );
    crate::write_executable(&world.target.join("land-lib"), &look);
    let (done, builds, _) = test(&root, &world);
    assert_eq!(done.code, 1);
    let why = done.stderr;
    assert!(
        why.contains("test FAILED on rust/gate/crates/lane\n") && why.contains("E0308"),
        "{why}"
    );
    assert!(why.contains("1 crate(s) failed test"), "{why}");
    // the red family's crates each by itself, the red one again in cargo's words; then the asks that compile nothing
    let made = [
        "pkg-land+pkg-lane",
        "pkg-guard+pkg-hooks",
        "land",
        "lane",
        "lane",
        "guard",
        "hooks",
    ];
    assert_eq!(builds, made);
    let joins = joins(&world);
    assert_eq!(joins.len(), 5, "{joins:?}");
    assert!(one_place(&joins), "{joins:?}");
    let looks = std::fs::read_to_string(world.target.join("looks"));
    assert_eq!(looks.unwrap(), "free\n");
    assert!(comes_to(&root.join(".git/slots"), 8, 0));
}

// Catches a few short builds sent to the common line, whose wait is several times the lane's.
// Asserts COMPILER_PLACES_SHARED.one_wait_a_run and COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_few_crates_told_alone_build_in_turn_on_one_lane_place() {
    let (root, world) = two_families();
    assert_eq!(test(&root, &world).0.code, 0);
    for c in [
        "gate/crates/land",
        "gate/crates/lane",
        "guard",
        "guard/crates/hooks",
    ] {
        let at = root.join(format!("rust/{c}/src/lib.rs"));
        let old = std::fs::read_to_string(&at).unwrap();
        std::fs::write(&at, format!("{old}pub fn one() {{}}\n")).unwrap();
    }
    let (before, lines) = (joins(&world).len(), phases(&root).len());
    let (done, builds, _) = test(&root, &world);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(builds, ["land", "lane", "guard", "hooks"]);
    let made = &joins(&world)[before..];
    assert!(made.len() == 4 && one_place(made), "{made:?}");
    // one take of the lane, by the first
    let small: Vec<String> = since(&root, lines);
    let taken = small.iter().filter(|l| *l == "slot-small 0").count();
    assert_eq!(taken, 1, "{small:?}");
}

// Catches a long row of short builds, or a long build, let into the lane.
// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_long_row_of_short_builds_and_one_told_wide_are_joined() {
    assert!(few_short(&[true; 8]));
    assert!(!few_short(&[true; 9]));
    assert!(!few_short(&[true, false]));
}

fn args() -> Vec<String> {
    own(&["test", "--no-run"])
}

// The marks written so far, each as its `ev`, and the slot or token it names.
fn marks(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join(".git/slots/holds.jsonl")).unwrap();
    text.lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .map(|v| {
            let what = v["slot"].as_str().or_else(|| v["token"].as_str());
            format!("{} {}", v["ev"].as_str().unwrap(), what.unwrap())
        })
        .collect()
}

#[test]
fn a_kept_place_is_marked_for_each_build_and_let_go_with_the_stay() {
    let (root, a) = fixture();
    let [slots, small, _] = sets(&root);
    let world = world_with(&root, "exit 0").map(|w| World { slots, small, ..w });
    let take = |short: bool| {
        let mut env = BTreeMap::new();
        let held = if short {
            around_small(&world, &a, &args(), &mut env)
        } else {
            around(&world, &args(), &mut env)
        };
        (held.unwrap(), fifo_of(&env), env)
    };
    // with no stay open, a place a call
    let first = take(false).1;
    let open = world.stay.open();
    let (held, wide, env) = take(false);
    assert_ne!(wide, first);
    drop(held);
    // a short build serves itself of a long one's place, and has all it gave the first
    let waits = || {
        let lines = phases(&root);
        lines.iter().filter(|l| l["step"] == STEP).count()
    };
    let before = waits();
    let (held, again, same) = take(true);
    assert_eq!(waits(), before);
    assert_eq!((again, same), (wide, env));
    drop(held);
    assert!(comes_to(&root.join(".git/slots"), 8, 1));
    drop(open);
    assert!(comes_to(&root.join(".git/slots"), 8, 0));
    // a place's marks twice over, by the build that took it and the one it was kept for (a token just let go may read held a moment, so
    // which one a place is on is not said)
    let twice = |marks: &[String], slot: &str| {
        assert_eq!(marks[0], format!("Hold {slot}"));
        assert!(marks[1].starts_with("Token token-"), "{marks:?}");
        assert_eq!(marks[..2], marks[2..]);
    };
    twice(&marks(&root)[2..], "wide");
    // a short build's place serves the next short one, never a long one
    let _open = world.stay.open();
    let (held, lane, _) = take(true);
    drop(held);
    assert_eq!(take(true).1, lane);
    assert_ne!(take(false).1, lane);
    twice(&marks(&root)[6..10], "small");
    assert_eq!(marks(&root)[10], "Hold wide");
}

// Catches a run's row of builds kept ahead of a promotion's, which waits for a slot or a token.
// Asserts COMPILER_PLACES_SHARED.one_wait_a_run.
#[test]
fn a_kept_place_is_let_go_where_a_critical_build_waits() {
    let (root, _) = fixture();
    let [slots, small, _] = sets(&root);
    let world = world_with(&root, "exit 0").map(|w| World { slots, small, ..w });
    let take = |world: &World| {
        let mut env = BTreeMap::new();
        drop(around(world, &args(), &mut env).unwrap());
        fifo_of(&env)
    };
    let dir = root.join(".git/slots");
    let promotion = Pool {
        from: 0,
        express: 0,
        ..pool_at(&dir, 8, 2)
    };
    let open = world.stay.open();
    let mut kept = take(&world);
    assert_eq!(take(&world), kept);
    // its mark in the line for a slot, then in the line for a token
    let waits: [&dyn Fn() -> Vec<Held>; 2] = [
        &|| wait_mark(&world.slots, "a promotion").into_iter().collect(),
        &|| {
            promotion
                .want()
                .split_off(2)
                .into_iter()
                .map(Held)
                .collect()
        },
    ];
    for wait in waits {
        let mark = wait();
        assert_eq!(mark.len(), 1);
        let next = take(&world);
        assert_ne!(next, kept);
        drop(mark);
        kept = next;
    }
    drop(open);
    // a critical run keeps its own
    let world = world.map(|w| World {
        critical: quick(&dir, 1),
        ..w
    });
    let _open = world.stay.open();
    let kept = take(&world);
    let _mark = promotion.want().split_off(2);
    assert_eq!(take(&world), kept);
}

// Catches a place left held by a run that fails in the middle of its builds.
#[test]
fn a_run_that_panics_among_its_builds_lets_its_place_go() {
    let (root, _) = fixture();
    let [slots, small, _] = sets(&root);
    let world = world_with(&root, "exit 0").map(|w| World { slots, small, ..w });
    let died = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _open = world.stay.open();
        drop(around(&world, &args(), &mut BTreeMap::new()));
        assert!(comes_to(&root.join(".git/slots"), 8, 1), "none was kept");
        panic!("a build's half");
    }));
    let why = died.unwrap_err();
    assert_eq!(why.downcast_ref(), Some(&"a build's half"));
    assert!(comes_to(&root.join(".git/slots"), 8, 0));
}

// Catches two runs that each wait for the other's place: both hold a lane place and want the one wide slot, on a pool with no token but
// the two they hold.
// Asserts COMPILER_PLACES_SHARED.one_wait_a_run.
#[test]
fn two_runs_that_each_keep_a_lane_place_and_want_a_wide_one_both_get_it() {
    let (root, a) = fixture();
    let dir = root.join(".git/slots");
    let both = std::sync::Barrier::new(2);
    let run = || {
        let small = Slots {
            pool: Some(pool_at(&dir, 2, 0).lane()),
            ..lane(&dir, 2)
        };
        let slots = Slots {
            pool: Some(pool_at(&dir, 2, 0)),
            ..pooled(&dir, 1)
        };
        let world = world_with(&root, "exit 0").map(|w| World { slots, small, ..w });
        let _open = world.stay.open();
        drop(around_small(&world, &a, &args(), &mut BTreeMap::new()).unwrap());
        both.wait();
        around(&world, &args(), &mut BTreeMap::new()).is_some()
    };
    let got = std::thread::scope(|s| {
        let other = s.spawn(run);
        (run(), other.join().unwrap())
    });
    assert_eq!(got, (true, true));
    assert!(phases(&root)
        .iter()
        .all(|l| l["step"] != STEP || l["code"] == 0));
}

// The jobservers that the four passes of a lint over two crates were given, `critical` or not, the first crate's first one red where
// `red`; and the reply.
fn lint_joins(critical: bool, red: bool) -> (crate::Reply, Vec<String>) {
    let (root, _) = fixture();
    let world = fakes::world_of(&root, move |c| {
        if !c.opens("clippy ") {
            return fakes::passes(c);
        }
        fakes::noted(c.beside, "joins", c.var("CARGO_MAKEFLAGS"));
        let code = i32::from(red && c.is("", &["/rust/a/"]));
        fakes::errs(code, "")
    });
    let [slots, small, off] = sets(&root);
    let own = pooled(&root.join(".git/slots"), 1);
    let world = world.map(|w| World {
        slots,
        small,
        critical: if critical { own } else { off },
        ..w
    });
    let done = dispatch(&world, &["lint".to_owned()]);
    (done, joins(&world))
}

// Catches validation's lint standing in line again at each pass of each crate, a red crate's place let go before the next crate's,
// and an ordinary run's lint keeping one of the lane's two places from other trees' short builds.
// Asserts COMPILER_PLACES_SHARED.one_wait_a_run.
#[test]
fn a_critical_run_s_lints_keep_one_place_and_an_ordinary_run_s_take_one_a_pass() {
    let (done, joins) = lint_joins(true, false);
    assert_eq!((done.code, joins.len()), (0, 4), "{}", done.stderr);
    assert!(one_place(&joins), "{joins:?}");
    // the red crate runs no second pass, and is the one named
    let (done, joins) = lint_joins(true, true);
    assert_eq!((done.code, joins.len()), (1, 3), "{}", done.stderr);
    assert!(one_place(&joins), "{joins:?}");
    assert!(done.stderr.contains("lint FAILED on rust/a"));
    assert!(!done.stderr.contains("FAILED on rust/b"));
    let (done, joins) = lint_joins(false, false);
    assert_eq!((done.code, joins.len()), (0, 4), "{}", done.stderr);
    assert!(!one_place(&joins), "{joins:?}");
}
