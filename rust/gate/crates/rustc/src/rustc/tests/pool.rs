// The token pool (`slot/pool.rs`): a cargo call joins the machine's one pool of compiler tokens through a jobserver fifo of its own,
// never a fixed -j, so that a lone build can grow to every token its run may take while the compilers running at once on the whole
// machine stay bounded by the pool's tokens.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use karo_base::poll::until;

use super::alone::{fixture, since};
use super::phases::phases;
use super::slot::{quick, quiet};
use super::{world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::jobs::{self, CARGO as JOBS};
use crate::rustc::slot::mark;
use crate::rustc::slot::policy::LEND_DEFAULT;
use crate::rustc::slot::pool::{self, Broker, Pool, Wait, EXPRESS, FLAGS, RESERVED, TOKENS};
use crate::rustc::slot::{around, take, with_pool, Slots};

// The longest a test's wait runs (`poll::until`).
const FIVE_S: Duration = Duration::from_secs(5);

fn args() -> Vec<String> {
    ["test", "--no-run"].map(str::to_owned).to_vec()
}

// A pool of `count` tokens under `dir`, a run taking from token `from`.
pub(super) fn pool_at(dir: &Path, count: usize, from: usize) -> Pool {
    Pool {
        dir: dir.to_path_buf(),
        count,
        from,
        express: 0,
        lane: false,
        cgroup: None,
        lent: None,
        kept: 0,
        ninth: false,
        first: false,
        lend: None,
        follows: None,
    }
}

// `count` quick wide slots under `dir` with a pool of eight tokens beside them.
pub(super) fn pooled(dir: &Path, count: usize) -> Slots {
    Slots {
        pool: Some(pool_at(dir, 8, 2)),
        ..quick(dir, count)
    }
}

// How many of `count` tokens under `dir` some holder holds: each looked at by a lock taken and let go at once.
fn held(dir: &Path, count: usize) -> usize {
    (0..count)
        .filter(|&i| pool_at(dir, i + 1, i).take_free().is_none())
        .count()
}

// Waits up to 5 s (a look each 5 ms) for `held(dir, count)` to be `want`. It uses `poll::until` so that every line is covered whatever
// the timing.
pub(super) fn comes_to(dir: &Path, count: usize, want: usize) -> bool {
    until(FIVE_S, Duration::from_millis(5), || {
        held(dir, count) == want
    })
}

// Whether a call comes to wait for its first token of `p`, its mark standing.
fn waits(p: &Pool) -> bool {
    until(FIVE_S, Duration::from_millis(1), || p.wanted())
}

// A fifo end as `join` makes it, its own broker stopped and any byte that broker offered read out.
fn fifo_end(p: &Pool) -> File {
    let mut env = BTreeMap::new();
    let joined = pool::join(p, p.take_free().unwrap(), &mut env).unwrap();
    let mut end = reader(&fifo_of(&env));
    drop(joined);
    let mut left = [0u8; 8];
    while end.read(&mut left).is_ok_and(|n| n > 0) {}
    end
}

// The fifo a joined `env` names.
pub(super) fn fifo_of(env: &BTreeMap<String, String>) -> PathBuf {
    let flags = env.get(FLAGS[0]).cloned().unwrap_or_default();
    PathBuf::from(
        flags
            .rsplit_once("fifo:")
            .map(|(_, p)| p)
            .unwrap_or_default(),
    )
}

// A reader of the fifo at `path`, as cargo opens it - but never blocking, so a test that goes wrong ends.
pub(super) fn reader(path: &Path) -> File {
    OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(0o4000)
        .open(path)
        .unwrap()
}

// One byte read from `r`, waited for 5 s at the most.
pub(super) fn one_byte(r: &mut File) -> Option<u8> {
    let mut byte = [0u8; 1];
    let read = until(FIVE_S, Duration::from_millis(2), || {
        r.read(&mut byte).is_ok_and(|n| n == 1)
    });
    read.then_some(byte[0])
}

// Asserts COMPILER_PLACES_SHARED.one_pool.
#[test]
fn a_lone_build_joins_the_machines_token_pool_not_a_fixed_jobs() {
    let (root, _) = fixture();
    let home = scratch("pool-lone");
    let dir = home.join(".cache/karo-build-slots");
    // a scratch slot directory holds the slot alone: the token is the machine's, or a second pool would run beside it
    let away = home.join("away");
    let at = away.display().to_string();
    let env_of = |k: &str| (k == "KARO_BUILD_SLOT_DIR").then(|| at.clone());
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: Slots::of(&env_of, &home),
        ..w
    });
    let mut env = BTreeMap::new();
    let hold = around(&world, &args(), &mut env);
    assert!(hold.is_some());
    assert!(away.join("slot-0").exists() && !away.join("token-4").exists());
    assert!(!env.contains_key("CARGO_BUILD_JOBS"), "{env:?}");
    let flags = env.get("CARGO_MAKEFLAGS").cloned().unwrap_or_default();
    assert!(flags.contains("--jobserver-auth=fifo:"), "{env:?}");
    // the same flags for a make between; the call holds one token, its fifo stands until the hold goes
    assert_eq!(env.get("MAKEFLAGS"), Some(&flags));
    // its first, and at most the one byte its broker offers
    assert!((1..=2).contains(&held(&dir, 8)));
    let fifo = fifo_of(&env);
    assert!(fifo.exists());
    drop(hold);
    // (a lock let go can read held a moment more: a child another test starts holds a copy until its exec)
    assert!(comes_to(&dir, 8, 0));
    assert!(!fifo.exists());
}

// Asserts COMPILER_PLACES_SHARED.one_pool.
#[test]
fn the_broker_feeds_a_reader_token_by_token_and_frees_each_it_returns() {
    let dir = scratch("pool-broker");
    let p = pool_at(&dir, 4, 0);
    // joined: any fixed -j taken out, and the broker's thread offers a reader a byte
    let mut env = BTreeMap::from([(JOBS.to_owned(), "3".to_owned())]);
    let joined = pool::join(&p, p.take_free().unwrap(), &mut env).unwrap();
    assert!(!env.contains_key(JOBS), "{env:?}");
    assert_eq!(one_byte(&mut reader(&fifo_of(&env))), Some(b'+'));
    drop(joined);
    assert!(comes_to(&dir, 4, 0));
    // look by look: a reader blocked on the fifo gets a byte at a time, each a token, to every one of the pool
    let end = fifo_end(&p);
    let mut r = end.try_clone().unwrap();
    let mut broker = Broker::new(p.clone(), end, Duration::ZERO);
    // (looked again where a child another test starts holds a copy of a token's file until its exec; an offer unread is made anew. That
    // copy reads as held too, so an offer is known by its byte, never by a count of the held)
    let mut byte = [0u8; 1];
    for n in 1..=4 {
        assert!(until(FIVE_S, Duration::from_millis(1), || {
            broker.look(Duration::ZERO);
            r.read(&mut byte).is_ok_and(|n| n == 1)
        }));
        assert_eq!(byte, [b'+']);
        assert!(comes_to(&dir, 4, n));
    }
    broker.look(Duration::ZERO);
    assert!(r.read(&mut byte).is_err(), "no fifth");
    // the bytes it returns come back to the pool, and one token is offered again
    r.write_all(b"++").unwrap();
    assert!(until(FIVE_S, Duration::from_millis(1), || {
        broker.look(Duration::ZERO);
        held(&dir, 4) == 3
    }));
    drop(broker);
    assert!(comes_to(&dir, 4, 0));
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn an_offer_no_reader_takes_is_taken_back_and_no_offer_is_made_while_a_call_waits_for_its_first() {
    let dir = scratch("pool-unread");
    let p = pool_at(&dir, 3, 0);
    let quiet = Duration::from_secs(30);
    let mut broker = Broker::new(p.clone(), fifo_end(&p), quiet);
    // a fifo no one reads: the offer stands one look and is taken back, and the next is the quiet away
    broker.look(Duration::ZERO);
    assert!(comes_to(&dir, 3, 1), "offered");
    broker.look(Duration::ZERO);
    assert!(comes_to(&dir, 3, 0), "taken back");
    let almost = quiet.saturating_sub(Duration::from_millis(1));
    broker.look(almost);
    assert!(comes_to(&dir, 3, 0), "quiet");
    // a waiter's mark stands: no broker offers, the quiet over or not
    let want = p.want();
    assert_eq!(want.len(), 3, "a critical run's, on every kind");
    assert!(p.wanted());
    broker.look(quiet);
    assert!(comes_to(&dir, 3, 0), "a call waits");
    drop(want);
    assert!(until(FIVE_S, Duration::from_millis(1), || !p.wanted()));
    broker.look(quiet);
    assert!(comes_to(&dir, 3, 1), "none waits: offered again");
}

// Asserts COMPILER_PLACES_SHARED.further_wait_logged.
#[test]
fn a_started_build_s_time_with_no_further_token_is_counted_until_one_is_offered_and_logged_from_a_second_up(
) {
    let dir = scratch("pool-lacks");
    let p = pool_at(&dir, 1, 0);
    let mut broker = Broker::new(p.clone(), fifo_end(&p), Duration::from_secs(30));
    let at = Duration::from_secs;
    // free: an offer is made, nothing is lacked. A program another test starts holds a copy of the token for a moment, so a look may miss it;
    // the copy reads as held too, so an offer is known by the broker's own count. Here one look misses it every time
    let mut copy = p.take_free();
    assert!(until(FIVE_S, Duration::from_millis(1), || {
        broker.look(at(1));
        copy.take().is_none() && broker.lacked(at(5)) == Duration::ZERO
    }));
    assert_eq!(held(&dir, 1), 1);
    // the offer comes back unread, and another call holds the token when the next is due
    broker.look(at(5));
    let mut other = None;
    assert!(until(FIVE_S, Duration::from_millis(1), || {
        other = p.take_free();
        other.is_some()
    }));
    broker.look(at(35));
    assert_eq!(broker.lacked(at(40)), at(5));
    broker.look(at(45));
    assert_eq!(broker.lacked(at(47)), at(12));
    // it comes free: the count stands where it was
    drop(other);
    assert!(until(FIVE_S, Duration::from_millis(1), || {
        broker.look(at(50));
        broker.lacked(at(90)) == at(15)
    }));
    assert_eq!(held(&dir, 1), 1);
    // the line a call writes at its end
    let log = || std::fs::read_to_string(dir.join(mark::FILE)).unwrap_or_default();
    mark::lacked(&dir.join("jobserver-1-0"), Duration::from_millis(999));
    assert_eq!(log(), "");
    mark::lacked(&dir.join("jobserver-1-0"), Duration::from_millis(15_400));
    assert!(
        log().contains("\"ev\":\"Lack\"") && log().contains("\"s\":15"),
        "{}",
        log()
    );
}

// Asserts COMPILER_PLACES_SHARED.critical_first.
#[test]
fn a_run_not_marked_critical_never_takes_a_reserved_token() {
    let dir = scratch("pool-reserved");
    let any = pool_at(&dir, 3, 2);
    let mine = any.take_free();
    assert!(mine.is_some());
    // tokens 0 and 1 stand free, kept back
    assert!(any.take_free().is_none());
    let critical = pool_at(&dir, 3, 0);
    let (a, b) = (critical.take_free(), critical.take_free());
    assert!(a.is_some() && b.is_some());
    assert!(critical.take_free().is_none());
}

// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
#[test]
fn the_first_token_is_waited_for_said_each_notice_and_given_up_past_the_ceiling() {
    let dir = scratch("pool-wait");
    let p = pool_at(&dir, 1, 0);
    let other = p.take_free().unwrap();
    // no wait asked: none, no wait
    assert!(matches!(p.take_first(None), (None, None)));
    let said = Mutex::new(Vec::new());
    let say = |l: &str| said.lock().unwrap().push(l.to_owned());
    let w = Wait {
        // long past one look on a loaded machine: a first look slower than the ceiling gives up with nothing said
        ceiling: Duration::from_millis(200),
        notice: Duration::ZERO,
        poll: Duration::from_millis(1),
        say: &say,
    };
    let (none, waited) = p.take_first(Some(&w));
    assert!(none.is_none() && waited.is_some());
    let lines = said.lock().unwrap().clone();
    assert!(
        lines[0].contains("waiting on a compiler token"),
        "{lines:?}"
    );
    // a token freed while it waits is taken - the wait before has let go its mark, which `waits` would read as this one's
    assert!(until(FIVE_S, Duration::from_millis(1), || !p.wanted()));
    let w = Wait {
        ceiling: Duration::from_secs(10),
        ..w
    };
    std::thread::scope(|s| {
        s.spawn(|| {
            assert!(waits(&p));
            drop(other);
        });
        let (got, waited) = p.take_first(Some(&w));
        assert!(got.is_some() && waited.is_some());
    });
}

// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
#[test]
fn a_call_with_every_token_held_waits_past_the_slots_ceiling_and_its_wait_is_a_slot_wait() {
    let (root, _) = fixture();
    let dir = scratch("pool-none");
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: Slots {
            ceiling: Duration::ZERO,
            // a scratch slot directory, whose tokens are the machine's all the same
            scratch: true,
            pool: Some(pool_at(&dir, 1, 0)),
            ..quick(&dir, 1)
        },
        ..w
    });
    let other = pool_at(&dir, 1, 0).take_free();
    assert!(other.is_some());
    // never a compile outside the count: the call waits on, past the slots' ceiling of none, for the token let go
    std::thread::scope(|s| {
        s.spawn(|| {
            assert!(waits(&pool_at(&dir, 1, 0)));
            drop(other);
        });
        let mut env = BTreeMap::new();
        let hold = around(&world, &args(), &mut env);
        assert!(hold.is_some());
        assert!(
            env.contains_key(FLAGS[0]) && !env.contains_key(JOBS),
            "{env:?}"
        );
    });
    assert_eq!(since(&root, 0), ["slot-wait 0".to_owned()]);
    // its line says the line it stood in, and beside it what every wait's says
    let row = &phases(&root)[0];
    let ticket = pool_at(&dir, 1, 0).kind();
    assert_eq!(
        row["ticket"],
        ticket.trim_start_matches("wait-").trim_end_matches('-')
    );
    assert_eq!(
        (&row["line"], &row["places"]),
        (&"critical".into(), &1.into())
    );
    assert!(row["line_since"].as_f64().is_some());
    assert_eq!(row["crates"], serde_json::json!([]));
    assert!(row.get("left_line").is_none() && row.get("ticket_end").is_none());
    // a token is waited for on the machine, so its wait is no measurement's own hold: unmarked, the readers book it as waiting
    assert!(row.get("scratch").is_none(), "{row}");
}

// Asserts COMPILER_PLACES_SHARED.one_pool.
#[test]
fn a_call_past_the_slots_ceiling_still_joins_the_pool() {
    let (root, _) = fixture();
    let dir = scratch("pool-no-slot");
    let slot = take(&quick(&dir, 1), "one\n", &mut quiet).hold;
    assert!(slot.is_some());
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: Slots {
            ceiling: Duration::ZERO,
            ..pooled(&dir, 1)
        },
        ..w
    });
    let mut env = BTreeMap::new();
    let hold = around(&world, &args(), &mut env);
    assert!(hold.is_some(), "a hold of the join alone");
    assert!(env.contains_key(FLAGS[0]), "{env:?}");
    assert!(!env.contains_key(JOBS));
    // no slot and no join is no hold; no slots at all (a run under a holder) nothing set
    assert!(with_pool(None, None).is_none());
    let mut env = BTreeMap::new();
    assert!(matches!(
        jobs::bound(&mut env, &Slots::off(), &dir.join(".cargo-lock")),
        (None, None)
    ));
    assert!(env.is_empty());
}

// Asserts COMPILER_PLACES_SHARED.one_pool.
#[test]
fn the_pool_comes_from_its_knobs() {
    let dir = scratch("pool-knobs");
    let none = |_: &str| None;
    let plain = Pool {
        express: 2,
        lent: Some((2, 4)),
        kept: 2,
        ninth: true,
        first: false,
        lend: Some(LEND_DEFAULT),
        ..pool_at(&dir, 8, 4)
    };
    assert_eq!(Pool::of(&none, &dir, false), Some(plain));
    let critical = Pool {
        lent: Some((2, 4)),
        kept: 2,
        ninth: true,
        first: false,
        lend: Some(LEND_DEFAULT),
        ..pool_at(&dir, 8, 0)
    };
    assert_eq!(Pool::of(&none, &dir, true), Some(critical));
    let set = |k: &str| match k {
        TOKENS => Some(" 3 ".to_owned()),
        RESERVED => Some("5".to_owned()),
        _ => None,
    };
    // a reserve past the count leaves the run one token
    let last = Pool {
        lent: Some((2, 2)),
        kept: 2,
        ninth: true,
        first: false,
        lend: Some(LEND_DEFAULT),
        ..pool_at(&dir, 3, 2)
    };
    assert_eq!(Pool::of(&set, &dir, false), Some(last));
    // the lane's own tokens lie between the reserve and the common ones: none at 0, and never the reserve's nor the last
    let shares = |n: &'static str, critical: bool| {
        let env = move |k: &str| (k == EXPRESS).then(|| n.to_owned());
        let pool = Pool::of(&env, &dir, critical).unwrap();
        (pool.from, pool.express)
    };
    let given = ["", "0", "99"].map(|n| shares(n, false));
    assert_eq!(given, [(4, 2), (2, 0), (7, 5)]);
    assert_eq!(shares("99", true), (0, 0));
    let off = |k: &str| (k == TOKENS).then(|| "0".to_owned());
    assert_eq!(Pool::of(&off, &dir, false), None);
    // the machine's setting is the count, every place it adds a common one, and the memory limit's scaling stands over it; the
    // run's own variable stands over the setting, and a word that is no count is none
    let laid = |text: &str| std::fs::write(dir.join("compiler-places"), text).unwrap();
    for n in [9, 10, 12] {
        laid(&format!("{n}\n"));
        let ordinary = Pool::of(&none, &dir, false).unwrap();
        assert_eq!((ordinary.range(), ordinary.lent), (4..n, Some((2, 4))));
        assert_eq!(Pool::of(&none, &dir, true).unwrap().range(), 0..n);
        assert_eq!(Pool::of(&set, &dir, false).unwrap().count, 3);
    }
    std::fs::write(dir.join("memory.max"), format!("{}\n", 8u64 << 30)).unwrap();
    let limited = Pool {
        cgroup: Some(dir.to_path_buf()),
        ..Pool::of(&none, &dir, false).unwrap()
    };
    assert_eq!((limited.count, limited.range()), (12, 3..4));
    laid("many");
    assert_eq!(Pool::of(&none, &dir, false).unwrap().count, 8);
    // the critical path's share and the short builds' are settings laid beside the count, the run's own variables over them
    for (name, n) in [("critical-places", "1"), ("short-places", "3")] {
        std::fs::write(dir.join(name), n).unwrap();
    }
    let ordinary = Pool::of(&none, &dir, false).unwrap();
    assert_eq!((ordinary.from, ordinary.express), (4, 3));
    let given = ["", "0", "99"].map(|n| shares(n, false));
    assert_eq!(given, [(4, 3), (1, 0), (7, 6)]);
    // the flags a hold joined carry to a further cargo under it; none where none were set
    let env = BTreeMap::from([
        (FLAGS[0].to_owned(), "f".to_owned()),
        ("OTHER".to_owned(), "x".to_owned()),
    ]);
    assert_eq!(jobs::carried(&env), [(FLAGS[0].to_owned(), "f".to_owned())]);
    assert!(jobs::carried(&BTreeMap::new()).is_empty());
}

#[test]
fn a_pool_whose_directory_cannot_be_made_gives_no_token_and_no_join() {
    let dir = scratch("pool-broken");
    let file = dir.join("a-file");
    std::fs::write(&file, "").unwrap();
    let broken = pool_at(&file.join("under"), 2, 0);
    assert!(broken.take_free().is_none());
    assert!(!broken.wanted());
    assert!(broken.want().is_empty());
    let token = pool_at(&dir, 1, 0).take_free().unwrap();
    // a copy of its descriptor, held as a child that another test's thread forks holds it until its exec, and let go 50 ms on: the token
    // given back is free only then
    let copy = token.try_clone().unwrap();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        drop(copy);
    });
    let mut env = BTreeMap::new();
    assert!(pool::join(&broken, token, &mut env).is_err());
    assert!(env.is_empty());
    // a call holding its token keeps it, at -j 1: one rustc a token still
    let slots = Slots {
        pool: Some(broken),
        ..quick(&dir, 1)
    };
    let mut token = None;
    assert!(until(FIVE_S, Duration::from_millis(5), || {
        token = pool_at(&dir, 1, 0).take_free();
        token.is_some()
    }));
    let kept = jobs::joined_on(&mut env, &slots, token);
    assert!(kept.is_some());
    assert_eq!(env.get(JOBS).map(String::as_str), Some("1"));
    assert_eq!(held(&dir, 1), 1);
    drop(kept);
    assert!(comes_to(&dir, 1, 0));
    // no token, nothing
    assert!(jobs::joined_on(&mut env, &slots, None).is_none());
}

#[test]
fn a_fifo_path_holding_a_nul_gives_its_token_back() {
    let dir = scratch("pool-nul");
    let token = pool_at(&dir, 1, 0).take_free().unwrap();
    let mut env = BTreeMap::new();
    assert!(pool::join(&pool_at(&dir.join("a\0b"), 1, 0), token, &mut env).is_err());
    assert!(env.is_empty());
}

// Asserts COMPILER_PLACES_SHARED.slots_hold_nothing_back.
#[test]
fn a_call_whose_every_token_is_held_waits_says_so_and_joins_on_the_one_freed() {
    let dir = scratch("pool-bound-wait");
    let slots = Slots {
        pool: Some(pool_at(&dir, 1, 0)),
        notice: Duration::ZERO,
        ..quick(&dir, 1)
    };
    let other = pool_at(&dir, 1, 0).take_free().unwrap();
    let mut env = BTreeMap::new();
    let (joined, waited) = std::thread::scope(|s| {
        s.spawn(|| {
            assert!(waits(&pool_at(&dir, 1, 0)));
            drop(other);
        });
        jobs::bound(&mut env, &slots, &dir.join(".cargo-lock"))
    });
    assert!(waited.is_some());
    assert!(joined.is_some());
    assert!(env.contains_key(FLAGS[0]), "{env:?}");
}
