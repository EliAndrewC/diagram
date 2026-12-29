// The tree's target lock before the slot: a compiling cargo call whose build directory another cargo of the same tree holds
// waits for it holding no slot, then takes one. Past the slot's ceiling it goes on and takes its slot; a
// lock nobody holds, or one of another profile's directory, is no wait.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::pool::pool_at;
use super::runlock::Stepped;
use super::slot::{quick, spare, telling};
use super::{calls, two_crates, world_with, World};
use karo_base::poll::until;

use crate::checks::scratch;
use crate::rustc::cargo_in;
use crate::rustc::slot::pool::{locked, LOCK_UN};
use crate::rustc::slot::{around, around_small, jobs, try_lock, Slots};
use crate::rustc::target_lock::{lock_of, turn, wait_free};

// What `wait_free` says waiting on `lock`: a notice at each of `notices` seconds, then the ceiling's line at `ceiling` seconds.
fn waited(lock: &Path, notices: &[u64], ceiling: u64) -> Vec<String> {
    let lock = lock.display();
    let mut said: Vec<String> = notices
        .iter()
        .map(|s| {
            format!(
                "rust-checks: waiting on this tree's target lock {lock}, {s} s so far - another build of this tree \
                 holds it; no compiler token is held meanwhile (519 T13)\n"
            )
        })
        .collect();
    said.push(format!(
        "rust-checks: waited {ceiling} s on this tree's target lock {lock} - taking a build slot anyway (feature 461 T253)\n"
    ));
    said
}

// The ceiling 60 s and a notice each 20 s, polled every 10 s, on a clock moved only by the wait's own polls: the notices fall at 20 and
// 40 s and the ceiling at 60 s whatever the host's load, so the lines and their seconds are exact.
fn stepped(dir: &Path) -> Slots {
    Slots {
        ceiling: Duration::from_secs(60),
        notice: Duration::from_secs(20),
        poll: Duration::from_secs(10),
        clock: Box::new(Stepped::default()),
        ..quick(dir, 1)
    }
}

// Cargo's lock of `target`'s `dir` build directory, held as cargo holds it (`flock` on the open file) until the file is dropped.
fn held_lock(target: &Path, dir: &str) -> File {
    let at = target.join(dir);
    std::fs::create_dir_all(&at).unwrap();
    let file = File::create(at.join(".cargo-lock")).unwrap();
    assert_eq!(try_lock(&file), Ok(true));
    file
}

// Let `lock` go as a test means it: unlocked, then the file closed. Closing alone is not enough: a child that another test
// of this binary forks holds a copy of every descriptor open at its fork until its exec (`drain.rs` parks one there a whole second), and
// the lock lives while any copy does, so a closed file can read as still held. The unlock is of the open file itself, whatever copies of
// it live.
fn let_go(lock: File) {
    assert!(locked(&lock, LOCK_UN));
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// A build that took its slot first would hold it with no thread running, its cargo blocked on the tree's own target lock behind
// another cargo. The fake cargo waits on that lock as cargo does; while it is held the one slot stays free and cargo is not yet started, and
// once it is let go the call takes the slot and runs.
// Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
#[test]
fn a_call_waits_for_its_tree_s_target_lock_holding_no_slot() {
    let dir = scratch("target-lock-slots");
    let (root, a, _) = two_crates();
    let (slots, waiting) = telling(&dir, 1);
    let world = world_with(&root, "flock \"$CARGO_TARGET_DIR/debug/.cargo-lock\" true")
        .map(|w| World { slots, ..w });
    let lock = held_lock(&world.target, "debug");
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let _ = tell.send(cargo_in(&world, &["test", "--no-run"], &a, &[], None).code);
        });
        // the call is in its wait (the clock told), or it took its slot first and its cargo has already started, which the assertion
        // below refuses
        let mut looked = 0;
        while waiting.try_recv().is_err() && calls(&world).is_empty() {
            looked += 1;
            assert!(looked < 3000, "neither waited nor started");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            spare(&quick(&dir, 1)),
            "the slot is free while the target lock is held"
        );
        assert!(
            calls(&world).is_empty(),
            "cargo starts only once the lock is free"
        );
        let_go(lock);
        assert_eq!(told.recv_timeout(Duration::from_secs(30)).unwrap(), 0);
    });
    assert_eq!(calls(&world).len(), 1, "{:?}", calls(&world));
}

// The small lane's call waits the same way, before its lane wait begins.
// Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
#[test]
fn a_small_lane_call_waits_for_the_target_lock_first() {
    let dir = scratch("target-lock-small");
    let (root, a, _) = two_crates();
    let (slots, waiting) = telling(&dir, 1);
    let world = world_with(&root, "exit 0").map(|w| World {
        slots,
        small: Slots {
            stem: "small",
            ..quick(&dir, 1)
        },
        ..w
    });
    let lock = held_lock(&world.target, "debug");
    let mut env = BTreeMap::from([(
        "CARGO_TARGET_DIR".to_owned(),
        world.target.display().to_string(),
    )]);
    let args = words(&["test", "--no-run"]);
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        s.spawn(|| {
            let _ = tell.send(around_small(&world, &a, &args, &mut env).is_some());
        });
        waiting.recv_timeout(Duration::from_secs(30)).unwrap();
        assert!(told.try_recv().is_err(), "it waits while the lock is held");
        let_go(lock);
        assert!(told.recv_timeout(Duration::from_secs(30)).unwrap());
    });
}

// Past the slot's ceiling the call stops waiting, says so, and takes its slot, because the slot is for throughput and never a refusal; a
// lock let go, or one of another build directory, is no wait at all.
// Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
#[test]
fn a_held_lock_past_the_ceiling_is_said_and_another_directory_s_is_no_wait() {
    let target = scratch("target-lock-ceiling");
    let lock = held_lock(&target, "debug");
    let debug = target.join("debug/.cargo-lock");
    let mut said = Vec::new();
    let none = Slots {
        ceiling: Duration::ZERO,
        ..quick(&target, 1)
    };
    wait_free(&none, &debug, &mut |l: &str| said.push(l.to_owned()));
    assert_eq!(said, waited(&debug, &[], 0));
    // a notice each 20 s while it waits, then the ceiling at 60 s, on the stepped clock, so that a slow look under load cannot
    // carry the first look past the ceiling
    let mut said = Vec::new();
    wait_free(&stepped(&target), &debug, &mut |l: &str| {
        said.push(l.to_owned());
    });
    assert_eq!(said, waited(&debug, &[20, 40], 60));
    // no slots, no wait: nothing is held to free
    let mut said = Vec::new();
    wait_free(&Slots::off(), &debug, &mut |l: &str| {
        said.push(l.to_owned());
    });
    // a tool build's directory is not the held one: no lock file there, no wait
    wait_free(&none, &target.join("tool/.cargo-lock"), &mut |l: &str| {
        said.push(l.to_owned());
    });
    let_go(lock);
    wait_free(&none, &debug, &mut |l: &str| said.push(l.to_owned()));
    assert!(said.is_empty(), "{said:?}");
    // and a wide call over a lock no one holds takes its slot at once
    let (root, _, _) = two_crates();
    let free = scratch("target-lock-free");
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: quick(&free, 1),
        ..w
    });
    assert!(around(&world, &words(&["build"]), &mut BTreeMap::new()).is_some());
}

// A wide call whose tree's target lock is held past the ceiling says so on stderr and still takes its slot. `around` writes the lines
// with `eprint!`, which a test cannot read back, so they are read where `around` gets them: `wait_free` over the lock the call's cargo
// takes (`lock_of`), with the call's own slots and the lock held, says the two notices and the ceiling's line at their seconds. Then
// `around` itself, on those slots, waits the same to the ceiling and takes the slot.
// Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
#[test]
fn a_wide_call_past_the_ceiling_says_so_and_takes_its_slot() {
    let (root, _, _) = two_crates();
    let dir = scratch("target-lock-wide-ceiling");
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: stepped(&dir),
        ..w
    });
    let lock = held_lock(&world.target, "debug");
    let args = words(&["build"]);
    let mut env = BTreeMap::new();
    let taken = lock_of(&args, &env, &world.target);
    assert_eq!(taken, world.target.join("debug/.cargo-lock"));
    let mut said = Vec::new();
    wait_free(&world.slots, &taken, &mut |l: &str| said.push(l.to_owned()));
    assert_eq!(said, waited(&taken, &[20, 40], 60));
    assert!(around(&world, &args, &mut env).is_some());
    let_go(lock);
}

// The lock a call's cargo takes: its build directory's under the call's `CARGO_TARGET_DIR` (else the tree's), by its profile.
#[test]
fn the_lock_is_the_profile_s_build_directory_s() {
    let tree = PathBuf::from("/t");
    let env = BTreeMap::from([("CARGO_TARGET_DIR".to_owned(), "/x".to_owned())]);
    let of = |w: &[&str], env: &BTreeMap<String, String>| lock_of(&words(w), env, &tree);
    let none = BTreeMap::new();
    assert_eq!(
        of(&["test", "--no-run"], &none),
        PathBuf::from("/t/debug/.cargo-lock")
    );
    assert_eq!(of(&["clippy"], &env), PathBuf::from("/x/debug/.cargo-lock"));
    assert_eq!(
        of(&["build", "--profile", "tool"], &none),
        PathBuf::from("/t/tool/.cargo-lock")
    );
    assert_eq!(
        of(&["build", "--profile=test"], &none),
        PathBuf::from("/t/debug/.cargo-lock")
    );
    assert_eq!(
        of(&["build", "--profile", "bench"], &none),
        PathBuf::from("/t/release/.cargo-lock")
    );
    assert_eq!(
        of(&["run", "--release"], &none),
        PathBuf::from("/t/release/.cargo-lock")
    );
    // a word after `--` is the test binary's, never cargo's
    assert_eq!(
        of(&["test", "--", "--release"], &none),
        PathBuf::from("/t/debug/.cargo-lock")
    );
    // an empty `CARGO_TARGET_DIR` is the tree's
    let empty = BTreeMap::from([("CARGO_TARGET_DIR".to_owned(), String::new())]);
    assert_eq!(
        of(&["build"], &empty),
        PathBuf::from("/t/debug/.cargo-lock")
    );
}

// A call in line for a token waited out its build directory before it joined the line; by the time a token is freed, another build of
// the tree may hold the directory, by cargo's lock or by the turn of a call whose cargo has not locked yet. It gives the token back, so
// that another tree's build may start on it, stands in no line meanwhile, and joins once the directory is free, holding its turn.
// Asserts COMPILER_PLACES_SHARED.no_place_held_idle.
#[test]
fn a_call_given_a_token_while_its_target_is_held_gives_it_back_and_waits() {
    // (looked at until so: a child another test forks may hold a copy of a lock just let go, as `let_go` says)
    let soon =
        |so: &mut dyn FnMut() -> bool| until(Duration::from_secs(5), Duration::from_millis(1), so);
    for by_turn in [false, true] {
        let dir = scratch(&format!("target-lock-token-{by_turn}"));
        let target = scratch(&format!("target-lock-token-target-{by_turn}"));
        let lock = target.join("debug/.cargo-lock");
        let pool = pool_at(&dir, 1, 0);
        let (slots, waiting) = telling(&dir, 1);
        let slots = Slots {
            pool: Some(pool.clone()),
            ..slots
        };
        let busy = pool.take_free().unwrap();
        let mut env = BTreeMap::new();
        let (joined, waited) = std::thread::scope(|s| {
            let call = s.spawn(|| jobs::bound(&mut env, &slots, &lock));
            assert!(soon(&mut || pool.wanted()));
            let own = by_turn.then(|| turn(&lock).unwrap());
            let cargo = (!by_turn).then(|| held_lock(&target, "debug"));
            let_go(busy);
            // it is in the directory's wait, the token given back and its place in line with it
            waiting.recv_timeout(Duration::from_secs(30)).unwrap();
            let mut other = None;
            assert!(soon(&mut || {
                other = pool.take_first(None).0;
                other.is_some()
            }));
            assert!(soon(&mut || !pool.wanted()));
            drop((other, own));
            cargo.map_or((), let_go);
            call.join().unwrap()
        });
        assert!(joined.is_some());
        let line = waited.unwrap().fields();
        assert!(line.contains(&("left_line".to_owned(), true.into())));
        assert!(line.iter().any(|(k, _)| k == "ticket"), "{line:?}");
        assert!(turn(&lock).is_none(), "its turn is held while it compiles");
        drop(joined);
        assert!(soon(&mut || turn(&lock).is_some()));
    }
}

// A turn that cannot be asked for holds nobody up.
#[test]
fn a_turn_whose_file_cannot_be_made_is_taken_with_none() {
    let target = scratch("target-lock-no-turn");
    std::fs::create_dir_all(target.join("debug/.karo-turn")).unwrap();
    let lock = target.join("debug/.cargo-lock");
    let first = turn(&lock);
    assert!(first.is_some() && turn(&lock).is_some());
}
