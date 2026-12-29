// The line for a first token (`slot/ticket.rs`): the longest waiter goes first, a call just come overtakes nobody, and neither a dead
// waiter, a stopped one nor one of another kind holds the line up.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use karo_base::poll::until;

use super::borrow::none;
use super::pool::pool_at;
use crate::checks::scratch;
use crate::rustc::slot::pool::{Pool, Wait};
use crate::rustc::slot::ticket::{Ticket, STALE};

fn wait(poll: u64) -> Wait<'static> {
    Wait {
        ceiling: Duration::from_secs(600),
        notice: Duration::from_secs(600),
        poll: Duration::from_millis(poll),
        say: &|_| {},
    }
}

// `wait` given up after a minute, so that a test that goes wrong ends.
fn brief(poll: u64) -> Wait<'static> {
    Wait {
        ceiling: Duration::from_secs(60),
        ..wait(poll)
    }
}

// The tickets that stand under `dir`.
fn standing(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("wait-")
        })
        .collect()
}

fn ticket(p: &Pool) -> Ticket {
    Ticket::new(&p.dir, &p.kind()).unwrap()
}

// `t` as its waiter leaves it when it is stopped: locked, and untouched for longer than a living waiter leaves one.
fn stop(t: &Ticket) {
    let long_ago = SystemTime::now() - STALE * 2;
    t.file.set_modified(long_ago).unwrap();
}

// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn the_longest_waiter_takes_the_next_token_however_seldom_it_looks() {
    let dir = scratch("ticket-order");
    let p = pool_at(&dir, 1, 0);
    let held = p.take_free().unwrap();
    let (tell, told) = mpsc::channel();
    std::thread::scope(|s| {
        // the later a waiter comes, the oftener it looks
        for (i, poll) in [80, 20, 1].into_iter().enumerate() {
            let (p, tell) = (&p, tell.clone());
            s.spawn(move || {
                let got: Option<File> = p.take_first(Some(&wait(poll))).0;
                // told while the token is held, so the order told is the order taken
                tell.send((i, got.is_some())).unwrap();
            });
            assert!(until(
                Duration::from_secs(60),
                Duration::from_millis(1),
                || standing(&dir).len() == i + 1
            ));
        }
        drop(held);
    });
    let order: Vec<_> = told.try_iter().collect();
    assert_eq!(order, [(0, true), (1, true), (2, true)]);
    assert!(standing(&dir).is_empty(), "a ticket outlived its wait");
}

// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_call_just_come_overtakes_no_waiter() {
    let dir = scratch("ticket-newcomer");
    let p = pool_at(&dir, 1, 0);
    let older = ticket(&p);
    assert!(p.take_first(None).0.is_none(), "it overtook the waiter");
    drop(older);
    assert!(p.take_first(None).0.is_some());
}

// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_dead_waiter_s_ticket_is_passed_and_removed() {
    let dir = scratch("ticket-dead");
    let p = pool_at(&dir, 1, 0);
    // a killed waiter leaves its file and no lock
    let dead = dir.join(format!("{}{:020}-1-0", p.kind(), 1));
    std::fs::write(&dead, "").unwrap();
    assert!(p.take_first(None).0.is_some());
    assert!(!dead.exists());
}

// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_stopped_waiter_is_passed_over_and_keeps_its_place() {
    let dir = scratch("ticket-stopped");
    let p = pool_at(&dir, 1, 0);
    let stopped = ticket(&p);
    stop(&stopped);
    let token = p.take_first(Some(&wait(1))).0;
    assert!(token.is_some());
    assert_eq!(standing(&dir), [stopped.path.clone()]);
    drop(token);
    // it runs on: its next look touches its ticket, and it is ahead again
    stopped.file.set_modified(SystemTime::now()).unwrap();
    assert!(p.take_first(None).0.is_none());
}

// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_waiter_holds_back_no_call_of_another_kind() {
    let dir = scratch("ticket-kinds");
    let long = Pool::of(&none, &dir, false).unwrap();
    let critical = Pool::of(&none, &dir, true).unwrap();
    let older = ticket(&long);
    assert!(critical.take_first(None).0.is_some());
    assert!(long.clone().lane().take_first(None).0.is_some());
    assert!(long.take_first(None).0.is_none());
    // nor one that may take a token this waiter may not
    let more = Pool {
        count: long.count + 1,
        ..long.clone()
    };
    assert!(more.take_first(None).0.is_some());
    drop(older);
    // and a critical or a short waiter's ticket lets no younger long build past an older long one
    let _others = [ticket(&critical), ticket(&long.clone().lane())];
    let older = ticket(&long);
    assert!(long.take_first(None).0.is_none());
    drop(older);
    assert!(long.take_first(None).0.is_some());
}

// The shell's builds stand in the same line, so they name a kind in the same words: `tests/hooks/test-karo-gate.18.sh` holds these four.
// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_kind_is_named_as_the_shell_names_it() {
    let dir = scratch("ticket-shell");
    let limited = |p: Pool| Pool {
        cgroup: Some(dir.to_path_buf()),
        ..p
    };
    let long = limited(Pool::of(&none, &dir, false).unwrap());
    assert_eq!(long.kind(), "wait-0-4-2-8-111-");
    assert_eq!(long.lane().kind(), "wait-1-4-2-8-111-");
    let critical = limited(Pool::of(&none, &dir, true).unwrap());
    assert_eq!(critical.kind(), "wait-2-0-0-8-111-");
    let by_hand = |k: &str| match k {
        "KARO_BUILD_TOKENS" => Some("4".to_owned()),
        "KARO_BUILD_TOKENS_RESERVED" => Some("9".to_owned()),
        "KARO_BUILD_POLICY" => Some("places".to_owned()),
        _ => None,
    };
    let set = Pool::of(&by_hand, &dir, false).unwrap();
    assert_eq!(set.kind(), "wait-0-3-0-4-000-");
}

// A waiter that kept the count it began with looked only at the old count's tokens and stood in that count's line, so a build that
// began at four places waited 2,170 s past 16 later ones while the count moved (S1276).
// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_waiter_reads_the_count_again_and_keeps_its_place_in_line() {
    let dir = scratch("ticket-count-moves");
    let lay = |n: &str| std::fs::write(dir.join("compiler-places"), n).unwrap();
    let long = || {
        Pool::of(&none, &dir, false)
            .unwrap()
            .following(&none, false)
    };
    let mut held: Vec<File> = (0..9)
        .map(|i| pool_at(&dir, i + 1, i).take_free().unwrap())
        .collect();
    let stands = |kind: &str, n: usize| {
        until(Duration::from_secs(60), Duration::from_millis(1), || {
            let all = standing(&dir);
            let of = |p: &&PathBuf| p.display().to_string().contains(kind);
            all.len() == n && all.iter().filter(of).count() == n
        })
    };
    let (tell, told) = mpsc::channel();
    lay("5");
    std::thread::scope(|s| {
        let start = |who: &'static str, poll: u64| {
            let (p, tell) = (long(), tell.clone());
            s.spawn(move || {
                let (got, line) = p.take_first(Some(&brief(poll)));
                let name = got.as_ref().and_then(crate::rustc::slot::mark::token_name);
                tell.send((who, name)).unwrap();
                line
            })
        };
        let older = start("older", 20);
        assert!(stands("wait-0-4-2-5-", 1));
        let began = standing(&dir)[0].display().to_string();
        // raised: the later build, which looks oftener, stands in one line with it, the ticket's start as it was
        lay("9");
        start("younger", 1);
        assert!(stands("wait-0-4-2-9-", 2));
        let moved = began.replace("wait-0-4-2-5-", "wait-0-4-2-9-");
        assert!(standing(&dir).contains(&PathBuf::from(moved)));
        // a token past the count it began with is free: the longest waiter's
        drop(held.pop());
        assert_eq!(told.recv().unwrap(), ("older", Some("token-8".to_owned())));
        // and its wait names both lines
        let line: BTreeMap<_, _> = older
            .join()
            .unwrap()
            .unwrap()
            .fields()
            .into_iter()
            .collect();
        assert_eq!(line["places"], 5);
        assert_eq!(line["ticket_end"], "0-4-2-9-011");
    });
    let second = told.recv().unwrap();
    assert_eq!(second, ("younger", Some("token-8".to_owned())));
}

// Asserts COMPILER_PLACES_SHARED.longest_waiter_first.
#[test]
fn a_waiter_starts_on_no_token_past_a_lowered_count_and_marks_its_wait_anew() {
    let dir = scratch("ticket-count-cut");
    let lay = |n: &str| std::fs::write(dir.join("compiler-places"), n).unwrap();
    let mut held: Vec<File> = (0..8)
        .map(|i| pool_at(&dir, i + 1, i).take_free().unwrap())
        .collect();
    let long = Pool::of(&none, &dir, false)
        .unwrap()
        .following(&none, false);
    let by_hand = |k: &str| (k == "KARO_BUILD_TOKENS").then(|| "8".to_owned());
    let set = Pool::of(&by_hand, &dir, false).unwrap();
    let set = set.following(&by_hand, false);
    let comes =
        |look: &dyn Fn() -> bool| until(Duration::from_secs(60), Duration::from_millis(1), look);
    std::thread::scope(|s| {
        let waiter = s.spawn(|| long.take_first(Some(&brief(1))).0);
        assert!(comes(&|| standing(&dir).len() == 1));
        assert!(!long.critical_wanted());
        // at one place every build may start on it, so its wait is marked on every one's
        lay("1");
        assert!(comes(&|| long.critical_wanted()));
        // two tokens past the count are free: it takes neither
        held.truncate(6);
        std::thread::sleep(Duration::from_millis(50));
        assert!(!waiter.is_finished(), "it started past the count");
        drop(held.remove(0));
        let got = waiter.join().unwrap().unwrap();
        let name = crate::rustc::slot::mark::token_name(&got);
        assert_eq!(name.as_deref(), Some("token-0"));
    });
    // a run's own count stands over the one laid; waited for, as another test's child may still hold a copy of the waiter's marks
    let own = set.take_first(Some(&brief(1))).0.unwrap();
    let name = crate::rustc::slot::mark::token_name(&own).unwrap();
    assert!(["token-6", "token-7"].contains(&name.as_str()), "{name}");
}
