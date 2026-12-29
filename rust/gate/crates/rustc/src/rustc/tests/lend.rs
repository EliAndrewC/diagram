// ONE IDLE PLACE IS LENT AS A FIRST (`slot/pool.rs`' `borrowed`): a long build that waits starts on the critical path's last token once
// it has stood idle for a knob's seconds, one build at a time and never under strain; a critical build that comes meanwhile finds the
// other at once, and the lent one comes back once the borrower has a common one to stand on.

use std::fs::File;
use std::path::Path;
use std::time::Duration;

use karo_gate_memory::mem_limit::{write, FILE, USED};

use super::borrow::{none, Build};
use super::ninth::{machine, pool_in};
use super::pool::fifo_of;
use crate::checks::scratch;
use crate::rustc::slot::mark::token_name;
use crate::rustc::slot::policy::{lend, LEND, LEND_DEFAULT, LEND_FILE};
use crate::rustc::slot::pool::{join, locked, Pool, Wait, LOCK_EX, LOCK_NB, LOCK_SH, TOKENS};
use crate::rustc::slot::ticket::Ticket;

// A long build's pool that lends a token idle for `ms`.
fn long(dir: &Path, cg: &Path, ms: u64) -> Pool {
    Pool {
        lend: Some(Duration::from_millis(ms)),
        ..pool_in(&none, dir, cg, false)
    }
}

// The first token `p` waits for, up to `ms`, by its file's name.
fn waited(p: &Pool, ms: u64) -> (Option<File>, String) {
    let wait = Wait {
        ceiling: Duration::from_millis(ms),
        notice: Duration::from_secs(60),
        poll: Duration::from_millis(2),
        say: &|_| {},
    };
    let got = p.take_first(Some(&wait)).0;
    let name = got.as_ref().and_then(token_name).unwrap_or_default();
    (got, name)
}

// Whether `p` starts on the lent token within 5 s, let go at once.
fn starts(p: &Pool) -> bool {
    waited(p, 5000).1 == "token-1"
}

// Whether `p` is kept waiting for a moment, many looks long.
fn waits_on(p: &Pool) -> bool {
    waited(p, 100).0.is_none()
}

// The tokens a long build may start on and the lane's two, `2` to `7`, held.
fn others(dir: &Path) -> Vec<File> {
    let held: Vec<File> = (2..8).map(|i| lock(dir, &format!("token-{i}"))).collect();
    assert_eq!(held.len(), 6);
    held
}

// `name` under `dir` locked, waited for: a child another test forks holds a copy of a lock let go until its exec.
fn lock(dir: &Path, name: &str) -> File {
    held_as(dir, name, LOCK_EX | LOCK_NB)
}

fn held_as(dir: &Path, name: &str, mode: i32) -> File {
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(name))
        .unwrap();
    assert!(soon(|| locked(&file, mode)), "{name}");
    file
}

fn soon(f: impl FnMut() -> bool) -> bool {
    karo_base::poll::until(Duration::from_secs(5), Duration::from_millis(2), f)
}

// Catches a long build waiting for minutes with a place idle, one lent as soon as it is seen free, and one lent to a build that has
// not waited.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn a_long_build_that_waits_starts_on_an_idle_critical_place_after_the_knobs_time() {
    let (dir, cg) = machine("lend-idle", 7);
    let _held = others(&dir);
    assert!(long(&dir, &cg, 0).take_first(None).0.is_none());
    assert!(waits_on(&long(&dir, &cg, 60_000)));
    assert!(starts(&long(&dir, &cg, 20)));
    // a short build has places of its own, and `off` lends none
    let short = Pool {
        ninth: false,
        ..long(&dir, &cg, 0)
    };
    assert!(waits_on(&short.lane()));
    let off = Pool {
        lend: None,
        ..long(&dir, &cg, 0)
    };
    assert!(waits_on(&off));
}

// Catches a second place lent, which would leave promotion none, and a promotion made to wait for the lent one with another free.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn one_is_lent_at_a_time_and_a_critical_build_finds_the_other_at_once() {
    let (dir, cg) = machine("lend-one", 7);
    let _held = others(&dir);
    let p = long(&dir, &cg, 0);
    let (lent, name) = waited(&p, 5000);
    assert_eq!(name, "token-1");
    assert!(waits_on(&p), "a second one was lent");
    let critical = pool_in(&none, &dir, &cg, true);
    // no wait: looked at again only for a fork's copy of a lock
    let mut first = None;
    assert!(soon(|| {
        first = critical.take_first(None).0;
        first.is_some()
    }));
    assert_eq!(first.as_ref().and_then(token_name).unwrap(), "token-0");
    drop(lent);
    assert!(waits_on(&p), "lent beside a critical build, none left");
    drop(first);
    assert!(starts(&p));
}

// Catches a place lent past a critical build that wants it, past a builder's gate build that goes first, or past a longer waiter.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn none_is_lent_past_a_build_that_goes_before() {
    let (dir, cg) = machine("lend-before", 7);
    let _held = others(&dir);
    let p = long(&dir, &cg, 0);
    for mark in ["token-want-critical", "token-want-more", "token-want-gate"] {
        let stands = held_as(&dir, mark, LOCK_SH);
        assert!(waits_on(&p), "{mark}");
        drop(stands);
        assert!(starts(&p), "{mark}");
    }
    let older = Ticket::new(&dir, &p.kind()).unwrap();
    assert!(waits_on(&p));
    drop(older);
    // the prioritized build itself takes it, its own mark standing
    let first = Pool { first: true, ..p };
    assert!(starts(&first));
}

// Catches a place lent with memory near memguard's line, under a lowered limit, or under a count set by hand.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn none_is_lent_under_strain() {
    let (dir, cg) = machine("lend-strain", 8);
    let _held = others(&dir);
    let p = long(&dir, &cg, 0);
    assert!(waits_on(&p), "8 GiB in use of 10");
    write(&dir, USED, 7 << 30);
    assert!(starts(&p));
    // little in use, but the count lowered with the limit
    write(&dir, USED, 1 << 30);
    write(&dir, FILE, 9 << 30);
    assert!(starts(&p), "9 GiB takes no place away");
    write(&dir, FILE, 8 << 30);
    assert!(waits_on(&p));
    std::fs::remove_file(dir.join(FILE)).unwrap();
    let by_hand = |k: &str| (k == TOKENS).then(|| "8".to_owned());
    let set = Pool {
        lend: Some(Duration::ZERO),
        ..pool_in(&by_hand, &dir, &cg, false)
    };
    assert!(waits_on(&set));
}

// Whether token `i` is free, by a lock taken and let go.
fn free(dir: &Path, i: usize) -> bool {
    let file = File::open(dir.join(format!("token-{i}"))).unwrap();
    locked(&file, LOCK_EX | LOCK_NB)
}

// Catches a lent place held to the end of a build that has a common one to stand on.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn a_lent_place_comes_back_once_a_common_one_is_free() {
    let (dir, cg) = machine("lend-back", 7);
    let mut held = others(&dir);
    let p = long(&dir, &cg, 0);
    let mut build = Build::on(&p, waited(&p, 5000).0.unwrap());
    // the lane's idle token is one it may grow by, never one to stay on
    drop(held.remove(0));
    assert!(build.grows(1) && build.stays());
    assert!(!free(&dir, 1));
    // a common one free, nobody waiting: kept in the lent one's stead, not offered
    drop(held.pop());
    assert!(soon(|| {
        build.look();
        free(&dir, 1)
    }));
    assert!(!free(&dir, 7));
    drop(build);
    assert!(soon(|| free(&dir, 7)));
}

// Catches a lent place kept to its borrower's end while a critical build stands on the other one, short of more, and an ordinary build
// waits: the next critical build then has no place to start on. And a common place taken so with the other critical place free, or
// from a critical build that waits for its first.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn a_lent_place_comes_back_past_every_other_build_once_a_critical_one_holds_the_other() {
    let (dir, cg) = machine("lend-regained", 7);
    let mut held = others(&dir);
    let p = long(&dir, &cg, 0);
    let mut build = Build::on(&p, waited(&p, 5000).0.unwrap());
    let _marks = ["token-want", "token-want-more"].map(|m| held_as(&dir, m, LOCK_SH));
    drop(held.pop());
    assert!(build.stays() && !free(&dir, 1), "place 0 is free");
    let critical = lock(&dir, "token-0");
    let wanted = held_as(&dir, "token-want-critical", LOCK_SH);
    assert!(build.stays() && !free(&dir, 1), "a critical one waits");
    drop(wanted);
    assert!(soon(|| {
        build.look();
        free(&dir, 1)
    }));
    assert!(!free(&dir, 7));
    drop((build, critical));
}

// Catches a joined build whose broker does not know its first token for a lent one.
// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn a_joined_build_gives_its_lent_place_back() {
    let (dir, cg) = machine("lend-joined", 7);
    let mut held = others(&dir);
    let p = long(&dir, &cg, 0);
    let mut env = std::collections::BTreeMap::new();
    let joined = join(&p, waited(&p, 5000).0.unwrap(), &mut env).unwrap();
    assert!(fifo_of(&env).exists() && !free(&dir, 1));
    drop(held.pop());
    assert!(soon(|| free(&dir, 1)));
    drop(joined);
}

// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent.
#[test]
fn the_knob_is_seconds_or_off_a_runs_own_over_the_machines() {
    let dir = scratch("lend-knob");
    assert_eq!(lend(&none, &dir), Some(LEND_DEFAULT));
    let read = |word: &str| {
        std::fs::write(dir.join(LEND_FILE), format!("{word}\n")).unwrap();
        lend(&none, &dir)
    };
    assert_eq!(read("many"), Some(LEND_DEFAULT));
    assert_eq!(read("3"), Some(Duration::from_secs(3)));
    assert_eq!(read("off"), None);
    let own = |k: &str| (k == LEND).then(|| "4".to_owned());
    assert_eq!(lend(&own, &dir), Some(Duration::from_secs(4)));
}
