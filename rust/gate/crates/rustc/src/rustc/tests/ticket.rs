// The line for a first token (`slot/ticket.rs`): the longest waiter goes first, a call just come overtakes nobody, and neither a dead
// waiter, a stopped one nor one of another kind holds the line up.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use l7r_base::poll::until;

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

// The shell's builds stand in the same line, so they name a kind in the same words: `tests/hooks/test-l7r-gate.18.sh` holds these four.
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
        "L7R_BUILD_TOKENS" => Some("4".to_owned()),
        "L7R_BUILD_TOKENS_RESERVED" => Some("9".to_owned()),
        "L7R_BUILD_POLICY" => Some("places".to_owned()),
        _ => None,
    };
    let set = Pool::of(&by_hand, &dir, false).unwrap();
    assert_eq!(set.kind(), "wait-0-3-0-4-000-");
}
