// NO PLACES, AND IDLE TOKENS LENT (`slot/pool.rs`, `slot/policy.rs`): a long build grows by the tokens lent to it while nobody
// entitled to them waits, gives each back, and lets a short build's first token go before its own and a critical build's further
// ones before its further ones. No broker's thread runs: a test asks each look at the time it wants, and says what its cargo reads.

use std::fs::{File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::os::unix::io::AsRawFd as _;
use std::path::Path;
use std::time::Duration;

use super::pool::comes_to;
use super::slot::{quick, quiet};
use crate::checks::scratch;
use crate::rustc::slot::pool::{locked, Broker, Pool, Wait, LOCK_EX, LOCK_NB, LOCK_SH};
use crate::rustc::slot::ticket::Ticket;
use crate::rustc::slot::{take, Slots};

pub(super) fn none(_: &str) -> Option<String> {
    None
}

fn wide(dir: &Path) -> Pool {
    Pool::of(&none, dir, false).unwrap()
}

// A broker's quiet, and the time from one look to the next: a byte left unread never holds the next offer back.
const APART: Duration = Duration::from_secs(1);

// A build on a first token, its broker's looks asked by hand, over a pipe that stands for its fifo.
pub(super) struct Build {
    broker: Broker,
    end: File,
    now: Duration,
    _first: File,
}

impl Build {
    // One on a first token of `p`.
    pub(super) fn of(p: &Pool) -> Self {
        Self::on(p, p.take_free().unwrap())
    }

    pub(super) fn on(p: &Pool, first: File) -> Self {
        // one end that reads and writes and never waits, as `join` opens a fifo's
        let (pipe, _writer) = std::io::pipe().unwrap();
        let end = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(0o4000)
            .open(format!("/proc/self/fd/{}", pipe.as_raw_fd()))
            .unwrap();
        Self {
            broker: Broker::new(p.clone(), end.try_clone().unwrap(), APART).on(&first),
            end,
            now: Duration::ZERO,
            _first: first,
        }
    }

    // One look of its broker, whose offer its cargo leaves unread.
    fn offers(&mut self) {
        self.now += APART;
        self.broker.look(self.now);
    }

    // One look, its offer read by its cargo: how many tokens it grew by, one at the most.
    pub(super) fn look(&mut self) -> usize {
        self.offers();
        self.end.read(&mut [0u8; 1]).unwrap_or(0)
    }

    // Whether it comes to grow by `n`. Looked at again, since a child another test forks holds a copy of a lock until its exec.
    pub(super) fn grows(&mut self, n: usize) -> bool {
        let mut got = 0;
        soon(|| {
            got += self.look();
            got == n
        })
    }

    // Whether it grows no more.
    pub(super) fn stays(&mut self) -> bool {
        (0..3).all(|_| self.look() == 0)
    }

    // One of its rustcs ends, its token given back.
    fn returns(&mut self) {
        self.end.write_all(b"+").unwrap();
    }
}

// `f` true within 5 s.
fn soon(f: impl FnMut() -> bool) -> bool {
    karo_base::poll::until(Duration::from_secs(5), Duration::from_millis(2), f)
}

fn wait(poll: u64, say: &dyn Fn(&str)) -> Wait<'_> {
    Wait {
        ceiling: Duration::from_secs(10),
        notice: Duration::from_secs(60),
        poll: Duration::from_millis(poll),
        say,
    }
}

// Asserts COMPILER_PLACES_SHARED.idle_critical_place_lent and COMPILER_PLACES_SHARED.short_builds_apart.
#[test]
fn a_lone_long_build_grows_to_every_token_but_the_critical_paths() {
    let dir = scratch("borrow-lone");
    let mut build = Build::of(&wide(&dir));
    assert!(build.grows(5), "the common tokens and the lane's idle ones");
    assert!(build.stays(), "it borrowed one kept back");
    // catches a critical build left on one token, or a second one on none, until a borrower runs out of crates
    let critical = Pool::of(&none, &dir, true).unwrap();
    let both = [critical.take_first(None).0, critical.take_first(None).0];
    assert!(both.iter().all(Option::is_some));
    drop(both);
    drop(build);
    assert!(comes_to(&dir, 8, 0));
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_word_lends_one_of_the_critical_paths_tokens_or_both() {
    for (word, most) in [("one\n", 6), ("all\n", 7)] {
        let dir = scratch("borrow-word");
        std::fs::write(dir.join("policy"), word).unwrap();
        let mut build = Build::of(&wide(&dir));
        assert!(build.grows(most) && build.stays(), "{word}");
    }
}

// Catches a critical build that grows onto the place the next one starts on: develop's tool refresh held all eight, and the batch
// cut beside it waited 258 s (2026-12-25, check-4029).
// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_critical_build_leaves_the_next_one_a_place_to_start_on() {
    let dir = scratch("borrow-kept-critical");
    let critical = Pool::of(&none, &dir, true).unwrap();
    let mut refresh = Build::of(&critical);
    assert!(refresh.grows(6), "the common tokens and the lane's");
    assert!(refresh.stays(), "it grew by the last critical place");
    assert!(critical.take_first(None).0.is_some(), "the batch waits");
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_long_build_waiting_for_its_first_stops_no_growth_on_the_tokens_it_may_not_take() {
    let dir = scratch("borrow-wide-waits");
    let p = wide(&dir);
    let mut build = Build::of(&p);
    // every other token a long build may start on is a first one, held to its build's end
    let firsts: Vec<File> = std::iter::from_fn(|| p.take_free()).collect();
    std::thread::scope(|s| {
        let waiter = s.spawn(|| p.take_first(Some(&wait(1, &|_| {}))).0.is_some());
        assert!(soon(|| p.wanted()));
        // the lane's two
        let grew = build.grows(2);
        drop(firsts);
        assert!(waiter.join().unwrap());
        assert!(grew);
    });
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_critical_build_takes_the_first_token_a_borrower_gives_back() {
    let dir = scratch("borrow-critical");
    // every token lent, the two kept back too
    std::fs::write(dir.join("policy"), "all\n").unwrap();
    let mut build = Build::of(&wide(&dir));
    assert!(build.grows(7));
    let critical = Pool::of(&none, &dir, true).unwrap();
    std::thread::scope(|s| {
        let waiter = s.spawn(|| critical.take_first(Some(&wait(1, &|_| {}))).0);
        assert!(soon(|| critical.wanted()));
        // one rustc ends: its token is the waiter's, never the borrower's again while it waits
        build.returns();
        let mut again = 0;
        soon(|| {
            again += build.look();
            waiter.is_finished()
        });
        let got = waiter.join().unwrap();
        assert!(got.is_some() && again == 0);
        assert!(build.stays(), "all eight are held");
    });
}

// Asserts COMPILER_PLACES_SHARED.short_builds_apart.
#[test]
fn a_short_build_starts_before_a_long_one_that_waited_first() {
    let dir = scratch("borrow-short-first");
    let (long, short) = (wide(&dir), wide(&dir).lane());
    let mut common: Vec<File> = std::iter::from_fn(|| long.take_free()).collect();
    let own: Vec<File> = std::iter::from_fn(|| short.take_first(None).0).collect();
    let critical = Pool::of(&none, &dir, true).unwrap();
    let rest: Vec<File> = std::iter::from_fn(|| critical.take_free()).collect();
    // both wait, the long one first; each look is the test's own, since a waiter's on a busy host may stand between its ask and its take
    let waits = |p: &Pool| (p.want(), Ticket::new(&dir, &p.kind()).unwrap());
    let long_waits = waits(&long);
    let short_waits = waits(&short);
    common.pop();
    assert!(long.take_first(None).0.is_none());
    drop(short_waits);
    let mut first = None;
    assert!(soon(|| {
        first = short.take_first(None).0;
        first.is_some()
    }));
    drop((first, long_waits));
    assert!(soon(|| long.take_first(None).0.is_some()));
    drop((own, rest));
}

// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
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
    let mut build = Build::of(&wide(&dir));
    assert!(build.grows(3));
    assert!(build.stays(), "the lane's and the critical path's stand");
    drop(build);
    // a run's own word over it
    let own = |k: &str| (k == "KARO_BUILD_POLICY").then(|| "tokens".to_owned());
    assert_eq!(slots(&own).room.unwrap().extra, 14);
}

// Whether a critical build that is building asks for more at this instant: the mark its broker holds.
fn asks_more(dir: &Path) -> bool {
    let mark = OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.join("token-want-more"));
    // let go as the file closes
    mark.is_ok_and(|f| !locked(&f, LOCK_EX | LOCK_NB))
}

// Two long builds and a critical one in `dir`, every token held: the critical on its first alone, the first long grown by five.
fn crowd(dir: &Path) -> [Build; 3] {
    // the critical path's tokens lent too, so none is left for it
    std::fs::write(dir.join("policy"), "all\n").unwrap();
    let critical = Pool::of(&none, dir, true).unwrap();
    let first = critical.take_free().unwrap();
    let second = wide(dir).take_free().unwrap();
    let mut long = Build::of(&wide(dir));
    assert!(long.grows(5));
    let mut critical = Build::on(&critical, first);
    // it asks for a second before the other long build does
    assert!(critical.look() == 0 && asks_more(dir));
    [critical, long, Build::on(&wide(dir), second)]
}

// Catches a critical build left on its first token while the long builds beside it take each one freed.
// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_critical_build_that_is_building_takes_each_token_freed_before_a_long_one_grows() {
    let dir = scratch("borrow-critical-grows");
    let [mut critical, mut long, mut other] = crowd(&dir);
    // both read at once, as cargos with crates ready do; the first long one gives back a token a round
    let (mut ours, mut theirs) = (0, 0);
    for round in 1..=4 {
        long.returns();
        soon(|| {
            long.offers();
            theirs += other.look();
            ours += critical.look();
            ours + theirs == round
        });
    }
    assert_eq!((ours, theirs), (4, 0));
    drop((critical, long, other));
    assert!(comes_to(&dir, 8, 0));
}

// Catches a critical build with nothing more to compile keeping the others from growing.
// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_critical_build_that_leaves_its_offer_unread_lets_the_long_ones_grow() {
    let dir = scratch("borrow-critical-sated");
    let [mut critical, mut long, mut other] = crowd(&dir);
    long.returns();
    assert!(soon(|| {
        long.offers();
        // offered, then read back unread
        critical.offers();
        critical.offers();
        other.look() == 1
    }));
}

// A builder's gate build's mark `name` as `build-slot-pool.sh` holds it: a shared lock on the file beside the tokens, held while
// the file returned is.
fn gate_mark(dir: &Path, name: &str) -> File {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(name))
        .unwrap();
    assert!(locked(&file, LOCK_SH));
    file
}

// Catches a test or lint build growing by a token freed while a builder's `karo-gate` build, which its builder waits on,
// is short of one, and a critical build held back by it.
// Asserts COMPILER_PLACES_SHARED.gate_build_first.
#[test]
fn a_builder_gate_build_short_of_a_token_stops_every_growth_but_a_critical_ones() {
    let dir = scratch("borrow-gate-more");
    let mut long = Build::of(&wide(&dir));
    let mark = gate_mark(&dir, "token-want-gate-more");
    assert!(long.stays(), "the long build grew past the gate build");
    let mut critical = Build::of(&Pool::of(&none, &dir, true).unwrap());
    assert!(critical.grows(1));
    drop(mark);
    assert!(long.grows(1));
    drop((long, critical));
    assert!(comes_to(&dir, 8, 0));
}

// Catches a long build taking its first token while a builder's `karo-gate` build waits for its own, and a short build's held back
// by it.
// Asserts COMPILER_PLACES_SHARED.gate_build_first.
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
