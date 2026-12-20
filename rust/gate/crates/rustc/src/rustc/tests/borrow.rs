// NO PLACES, AND IDLE TOKENS LENT (494 T22, `slot/pool.rs`, `slot/policy.rs`): a long build grows by the critical path's and the lane's
// tokens while nobody entitled to them waits, gives each back as its rustc ends, and lets a short build's first token go before its own.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::time::Duration;

use super::pool::{comes_to, fifo_of, one_byte, reader};
use super::slot::{quick, quiet};
use crate::checks::scratch;
use crate::rustc::slot::pool::{self, Joined, Pool, Wait};
use crate::rustc::slot::{take, Slots};

fn none(_: &str) -> Option<String> {
    None
}

fn wide(dir: &Path) -> Pool {
    Pool::of(&none, dir, false).unwrap()
}

// A build joined to `p` on a first token of it, and cargo's end of its fifo.
fn joined(p: &Pool) -> (Joined, File) {
    let mut env = BTreeMap::new();
    let build = pool::join(p, p.take_free().unwrap(), &mut env).unwrap();
    let end = reader(&fifo_of(&env));
    (build, end)
}

// No byte comes to `r` in half a second, twenty of a broker's looks.
fn nothing(r: &mut File) -> bool {
    std::thread::sleep(Duration::from_millis(500));
    let mut b = [0u8; 1];
    !r.read(&mut b).is_ok_and(|n| n == 1)
}

// `f` true within 5 s.
fn soon(f: impl Fn() -> bool) -> bool {
    l7r_base::poll::until(Duration::from_secs(5), Duration::from_millis(2), f)
}

fn wait(poll: u64, say: &dyn Fn(&str)) -> Wait<'_> {
    Wait {
        ceiling: Duration::from_secs(10),
        notice: Duration::from_secs(60),
        poll: Duration::from_millis(poll),
        say,
    }
}

#[test]
fn a_lone_long_build_grows_to_every_token() {
    let dir = scratch("borrow-lone");
    let (build, mut r) = joined(&wide(&dir));
    let got = (0..7).filter_map(|_| one_byte(&mut r)).count();
    assert_eq!(got, 7, "the idle tokens of the lane and the critical path");
    drop(build);
    assert!(comes_to(&dir, 8, 0));
}

#[test]
fn a_long_build_waiting_for_its_first_stops_no_growth_on_the_tokens_it_may_not_take() {
    let dir = scratch("borrow-wide-waits");
    let p = wide(&dir);
    let (build, mut r) = joined(&p);
    // every other token a long build may start on is a first one, held to its build's end
    let firsts: Vec<File> = std::iter::from_fn(|| p.take_free()).collect();
    std::thread::scope(|s| {
        let waiter = s.spawn(|| p.take_first(Some(&wait(5, &|_| {}))).0.is_some());
        let got = (0..4).filter_map(|_| one_byte(&mut r)).count();
        drop(firsts);
        assert!(waiter.join().unwrap());
        assert_eq!(got, 4);
    });
    drop(build);
}

#[test]
fn a_critical_build_takes_the_first_token_a_borrower_gives_back() {
    let dir = scratch("borrow-critical");
    let (build, mut r) = joined(&wide(&dir));
    assert_eq!((0..7).filter_map(|_| one_byte(&mut r)).count(), 7);
    let critical = Pool::of(&none, &dir, true).unwrap();
    std::thread::scope(|s| {
        let waiter = s.spawn(|| critical.take_first(Some(&wait(5, &|_| {}))).0);
        assert!(soon(|| critical.wanted()));
        // one rustc ends: its token is the waiter's, never the borrower's again while it waits
        r.write_all(b"+").unwrap();
        let got = waiter.join().unwrap();
        assert!(got.is_some());
        assert!(nothing(&mut r), "all eight are held");
    });
    drop(build);
}

#[test]
fn a_short_build_starts_before_a_long_one_that_waited_first() {
    let dir = scratch("borrow-short-first");
    let (long, short) = (wide(&dir), wide(&dir).lane());
    let mut common: Vec<File> = std::iter::from_fn(|| long.take_free()).collect();
    let own: Vec<File> = std::iter::from_fn(|| short.take_first(None).0).collect();
    let critical = Pool::of(&none, &dir, true).unwrap();
    let rest: Vec<File> = std::iter::from_fn(|| critical.take_free()).collect();
    std::thread::scope(|s| {
        // the long one looks twenty times as often as the short one
        let l = s.spawn(|| long.take_first(Some(&wait(5, &|_| {}))).0);
        assert!(soon(|| long.wanted()));
        let h = s.spawn(|| short.take_first(Some(&wait(100, &|_| {}))).0);
        std::thread::sleep(Duration::from_millis(50));
        common.pop();
        let first = h.join().unwrap();
        assert!(first.is_some() && !l.is_finished());
        drop(first);
        assert!(l.join().unwrap().is_some());
    });
    drop((own, rest));
}

#[test]
fn a_build_waits_for_no_place_and_one_word_brings_the_places_back() {
    let dir = scratch("borrow-places");
    let slots = |env: &dyn Fn(&str) -> Option<String>| Slots {
        ceiling: Duration::ZERO,
        ..quick(&dir, 2).with_room(env)
    };
    let taken = |slots: &Slots| {
        let holds: Vec<_> = (0..12)
            .filter_map(|i| take(slots, &format!("build {i}\n"), &mut quiet).hold)
            .collect();
        holds.len()
    };
    assert_eq!(taken(&slots(&none)), 12);
    // the machine's word, read by every run at its start: four places, the lane's two tokens its own, nothing lent
    std::fs::write(dir.join("policy"), "places\n").unwrap();
    assert!(comes_to(&dir, 8, 0));
    assert_eq!(slots(&none).room.unwrap().extra, 2);
    let (build, mut r) = joined(&wide(&dir));
    assert_eq!((0..3).filter_map(|_| one_byte(&mut r)).count(), 3);
    assert!(nothing(&mut r), "the lane's and the critical path's stand");
    drop(build);
    // a run's own word over it
    let own = |k: &str| (k == "L7R_BUILD_POLICY").then(|| "tokens".to_owned());
    assert_eq!(slots(&own).room.unwrap().extra, 14);
}
