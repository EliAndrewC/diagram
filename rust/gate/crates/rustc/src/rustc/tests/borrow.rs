// NO PLACES, AND IDLE TOKENS LENT (494 T22, `slot/pool.rs`, `slot/policy.rs`): a long build grows by the critical path's and the lane's
// tokens while nobody entitled to them waits, gives each back, and lets a short build's first token go before its own and a critical build's further ones before its further ones.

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

pub(super) fn none(_: &str) -> Option<String> {
    None
}

fn wide(dir: &Path) -> Pool {
    Pool::of(&none, dir, false).unwrap()
}

// A build joined to `p` on a first token of it, and cargo's end of its fifo.
pub(super) fn joined(p: &Pool) -> (Joined, File) {
    let mut env = BTreeMap::new();
    let build = pool::join(p, p.take_free().unwrap(), &mut env).unwrap();
    let end = reader(&fifo_of(&env));
    (build, end)
}

// No byte comes to `r` in half a second, twenty of a broker's looks.
pub(super) fn nothing(r: &mut File) -> bool {
    std::thread::sleep(Duration::from_millis(500));
    let mut b = [0u8; 1];
    !r.read(&mut b).is_ok_and(|n| n == 1)
}

// How many bytes stand in `r` at this instant, one at the most, read.
fn taken(r: &mut File) -> usize {
    r.read(&mut [0u8; 1]).unwrap_or(0)
}

// `f` true within 5 s.
fn soon(f: impl FnMut() -> bool) -> bool {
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
fn a_lone_long_build_grows_to_every_token_but_the_critical_paths() {
    let dir = scratch("borrow-lone");
    let (build, mut r) = joined(&wide(&dir));
    let got = (0..5).filter_map(|_| one_byte(&mut r)).count();
    assert_eq!(got, 5, "the common tokens and the lane's idle ones");
    assert!(nothing(&mut r), "it borrowed one kept back");
    // catches a critical build left on one token, or a second one on none, until a borrower runs out of crates (promotion's
    // check-3636, 2026-12-23, 20 minutes)
    let critical = Pool::of(&none, &dir, true).unwrap();
    let (first, mut c) = joined(&critical);
    assert_eq!(one_byte(&mut c), Some(b'+'));
    drop(first);
    assert!(comes_to(&dir, 8, 6));
    let both = [critical.take_first(None).0, critical.take_first(None).0];
    assert!(both.iter().all(Option::is_some));
    drop(both);
    drop(build);
    assert!(comes_to(&dir, 8, 0));
}

#[test]
fn a_word_lends_one_of_the_critical_paths_tokens_or_both() {
    for (word, most) in [("one\n", 6), ("all\n", 7)] {
        let dir = scratch("borrow-word");
        std::fs::write(dir.join("policy"), word).unwrap();
        let (build, mut r) = joined(&wide(&dir));
        assert_eq!((0..most).filter_map(|_| one_byte(&mut r)).count(), most);
        assert!(nothing(&mut r));
        drop(build);
    }
}

// Catches a critical build's own growth stopped short of the token kept for the critical path.
#[test]
fn a_critical_build_grows_by_a_token_kept_back() {
    let dir = scratch("borrow-kept-critical");
    let critical = Pool::of(&none, &dir, true).unwrap();
    let first = critical.take_free().unwrap();
    let second = critical.take_free().unwrap();
    let mut env = BTreeMap::new();
    let build = pool::join(&critical, second, &mut env).unwrap();
    let mut r = reader(&fifo_of(&env));
    // `token-0` freed
    drop(first);
    assert_eq!((0..7).filter_map(|_| one_byte(&mut r)).count(), 7);
    drop(build);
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
        // the lane's two
        let got = (0..2).filter_map(|_| one_byte(&mut r)).count();
        drop(firsts);
        assert!(waiter.join().unwrap());
        assert_eq!(got, 2);
    });
    drop(build);
}

#[test]
fn a_critical_build_takes_the_first_token_a_borrower_gives_back() {
    let dir = scratch("borrow-critical");
    // every token lent, the two kept back too
    std::fs::write(dir.join("policy"), "all\n").unwrap();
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

// Whether a critical build that is building asks for more at this instant: the mark its broker holds.
fn asks_more(dir: &Path) -> bool {
    Pool::of(&none, dir, true).unwrap().asked() && !wide(dir).wanted()
}

// Two long builds and a critical one in `dir`, every token held: the critical on its first alone, the first long grown by five.
fn crowd(dir: &Path) -> [(Joined, File); 3] {
    // the critical path's tokens lent too, so none is left for it
    std::fs::write(dir.join("policy"), "all\n").unwrap();
    let critical = Pool::of(&none, dir, true).unwrap();
    let first = critical.take_free().unwrap();
    let second = wide(dir).take_free().unwrap();
    let mut long = joined(&wide(dir));
    assert_eq!((0..5).filter_map(|_| one_byte(&mut long.1)).count(), 5);
    let on = |p: &Pool, t: File| {
        let mut env = BTreeMap::new();
        let build = pool::join(p, t, &mut env).unwrap();
        (build, reader(&fifo_of(&env)))
    };
    let critical = on(&critical, first);
    // it asks for a second before the other long build does
    soon(|| asks_more(dir));
    [critical, long, on(&wide(dir), second)]
}

// Catches a critical build left on its first token while the long builds beside it take each one freed (develop's refresh of
// cfbf9df60f, 13.2 min on 2026-12-20).
#[test]
fn a_critical_build_that_is_building_takes_each_token_freed_before_a_long_one_grows() {
    let dir = scratch("borrow-critical-grows");
    let [(critical, mut c), (long, mut l), (other, mut o)] = crowd(&dir);
    // both read at once, as cargos with crates ready do; l gives back a token a round
    let (mut ours, mut theirs) = (0, 0);
    for round in 1..=4 {
        l.write_all(b"+").unwrap();
        soon(|| {
            ours += taken(&mut c);
            theirs += taken(&mut o);
            ours + theirs == round
        });
    }
    assert_eq!((ours, theirs), (4, 0));
    drop((critical, long, other));
    assert!(comes_to(&dir, 8, 0));
}

// Catches a critical build with nothing more to compile keeping the others from growing.
#[test]
fn a_critical_build_that_leaves_its_offer_unread_lets_the_long_ones_grow() {
    let dir = scratch("borrow-critical-sated");
    let [(critical, _c), (long, mut l), (other, mut o)] = crowd(&dir);
    l.write_all(b"+").unwrap();
    assert_eq!(one_byte(&mut o), Some(b'+'));
    drop((critical, long, other));
}

// Catches a pre-warm, which nobody waits on, taking a token a critical build asks for.
#[test]
fn a_critical_build_asking_for_more_is_asked_for_until_it_ends() {
    let dir = scratch("borrow-critical-asked");
    let [(critical, _c), _long, _other] = crowd(&dir);
    assert!(wide(&dir).asked());
    drop(critical);
    assert!(soon(|| !wide(&dir).asked()));
}

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}

// A builder's gate build's mark `name` (499 T57) as `build-slot.sh` holds it: a shared lock on the file beside the tokens, held while
// the file returned is.
fn gate_mark(dir: &Path, name: &str) -> File {
    use std::os::unix::io::AsRawFd as _;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(name))
        .unwrap();
    // SAFETY: flock(2) on a descriptor this process holds open touches no memory; 1 is LOCK_SH
    assert_eq!(unsafe { flock(file.as_raw_fd(), 1) }, 0);
    file
}

// Catches a test, lint or pre-warm build growing by a token freed while a builder's `l7r-gate` build is short of one (499 T57: 200 of
// 2026-12-20's 208 ran beside other compiles at 3.5 to 4.8 times the rate of the 8 alone), and a critical build held back by it.
#[test]
fn a_builder_gate_build_short_of_a_token_stops_every_growth_but_a_critical_ones() {
    let dir = scratch("borrow-gate-more");
    let (long, mut l) = joined(&wide(&dir));
    let mark = gate_mark(&dir, "token-want-gate-more");
    assert!(nothing(&mut l), "the long build grew past the gate build");
    assert!(
        wide(&dir).asked(),
        "a pre-warm reads the gate build as asked"
    );
    let (critical, mut c) = joined(&Pool::of(&none, &dir, true).unwrap());
    assert_eq!(one_byte(&mut c), Some(b'+'));
    drop(mark);
    assert_eq!(one_byte(&mut l), Some(b'+'));
    drop((long, critical));
    assert!(comes_to(&dir, 8, 0));
}

// Catches a long build taking its first token while a builder's `l7r-gate` build waits for its own (499 T57), and a short build's held
// back by it.
#[test]
fn a_builder_gate_build_waiting_for_its_first_holds_back_a_long_builds_first_alone() {
    let dir = scratch("borrow-gate-first");
    let mark = gate_mark(&dir, "token-want-gate");
    assert!(wide(&dir).take_first(None).0.is_none());
    assert!(wide(&dir).lane().take_first(None).0.is_some());
    drop(mark);
    // soon: a child another test forks holds a copy of the mark until its exec (`ahead.rs`' `look`)
    assert!(soon(|| wide(&dir).take_first(None).0.is_some()));
}
