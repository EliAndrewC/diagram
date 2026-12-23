// THE NINTH TOKEN (497 T96, `slot/pool.rs`): a short build's first token where every other it may start on is held, and no build's else -
// never lent, never grown by, left untaken near the memory line, and off by one word.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::Path;
use std::time::Duration;

use l7r_base::mem_limit::{write, FILE, USED};
use l7r_base::tempdir::TempDir;

use super::borrow::{joined, none, nothing};
use super::pool::{comes_to, fifo_of, one_byte, reader};
use super::slot::quick;
use crate::checks::scratch;
use crate::rustc::slot::orphan;
use crate::rustc::slot::pool::{self, Pool, QUICK, TOKENS};
use crate::rustc::slot::Slots;

const GIB: u64 = 1 << 30;

// A directory of tokens and a cgroup of 10 GiB, `used` GiB of it in use as the sampler says it.
fn machine(name: &str, used: u64) -> (TempDir, TempDir) {
    let (dir, cg) = (scratch(name), scratch(&format!("{name}-cgroup")));
    std::fs::write(cg.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
    write(&dir, USED, used * GIB);
    (dir, cg)
}

// The pool as a run in `env` reads it, its memory limit the cgroup's.
fn pool_in(env: &dyn Fn(&str) -> Option<String>, dir: &Path, cg: &Path, critical: bool) -> Pool {
    let slots = Slots {
        pool: Pool::of(env, dir, critical),
        ..quick(dir, 1)
    };
    slots.with_pool_limit(env, cg).pool.unwrap()
}

// Every token of the eight, held - each one still locked elsewhere is waited for, up to 5 s. A child another test thread forks keeps a
// copy of each descriptor open at its fork, so a lock this test let go (a look's, `comes_to`'s) stays held until that child's exec.
// WHY: check-3460's run of the crate under load took 6 of the 8 here (r677).
fn eight(dir: &Path) -> Vec<File> {
    let all = Pool::of(&none, dir, true).unwrap();
    let mut held = Vec::new();
    let every = until(|| {
        held.extend(std::iter::from_fn(|| all.take_free()));
        held.len() == 8
    });
    assert!(every, "{} of the 8 taken", held.len());
    held
}

// Polls `done` up to 5 s, a look each 5 ms.
fn until(done: impl FnMut() -> bool) -> bool {
    l7r_base::poll::until(Duration::from_secs(5), Duration::from_millis(5), done)
}

fn first(p: &Pool) -> Option<File> {
    p.take_first(None).0
}

// A first token, waited for up to 5 s for the same reason as `eight`'s.
fn first_in_time(p: &Pool) -> Option<File> {
    let mut got = None;
    until(|| {
        got = first(p);
        got.is_some()
    });
    got
}

// Catches: a long or critical build on the ninth, and the ninth taken while one of the eight stands free
#[test]
fn a_short_build_starts_on_the_ninth_with_all_eight_held_and_no_other_build_does() {
    let (dir, cg) = machine("ninth-first", 7);
    let short = pool_in(&none, &dir, &cg, false).lane();
    let one = first(&short);
    assert!(one.is_some() && !dir.join(QUICK).exists());
    drop(one);
    assert!(comes_to(&dir, 8, 0));
    let held = eight(&dir);
    assert!(first(&pool_in(&none, &dir, &cg, false)).is_none());
    let critical = pool_in(&none, &dir, &cg, true);
    assert!(first(&critical).is_none() && first(&critical.lane()).is_none());
    // the ninth, which `one` held: a forked child's copy of its descriptor may hold it for an instant
    let ninth = first_in_time(&short);
    assert!(ninth.is_some());
    // there is one: the next short build waits as before
    assert!(first(&short).is_none());
    drop((ninth, held));
}

// Catches: the ninth lent to a running build, which would hold it for minutes
#[test]
fn no_build_grows_by_the_ninth() {
    let (dir, cg) = machine("ninth-grow", 7);
    let (long, mut r) = joined(&pool_in(&none, &dir, &cg, false));
    assert_eq!((0..5).filter_map(|_| one_byte(&mut r)).count(), 5);
    assert!(nothing(&mut r), "all it may borrow held, the ninth free");
    let short = pool_in(&none, &dir, &cg, false).lane();
    let mut env = BTreeMap::new();
    let build = pool::join(&short, first(&short).unwrap(), &mut env).unwrap();
    assert!(nothing(&mut reader(&fifo_of(&env))));
    drop((build, long));
}

#[test]
fn the_ninth_is_left_near_the_memory_line_at_a_lowered_limit_by_hand_and_at_the_word_eight() {
    let (dir, cg) = machine("ninth-left", 7);
    let held = eight(&dir);
    let taken = |env: &dyn Fn(&str) -> Option<String>| {
        first(&pool_in(env, &dir, &cg, false).lane()).is_some()
    };
    assert!(taken(&none));
    write(&dir, USED, 8 * GIB);
    assert!(!taken(&none), "8 GiB in use of 10");
    // little in use, but the count lowered with the limit
    write(&dir, USED, GIB);
    write(&dir, FILE, 8 * GIB);
    assert!(!taken(&none), "the limit lowered to 8 GiB");
    std::fs::remove_file(dir.join(FILE)).unwrap();
    assert!(taken(&none));
    let by_hand = |k: &str| (k == TOKENS).then(|| "8".to_owned());
    assert!(!taken(&by_hand));
    for word in ["places", "eight"] {
        std::fs::write(dir.join("policy"), format!("{word}\n")).unwrap();
        assert!(!taken(&none), "{word}");
    }
    // `eight` takes the ninth alone: idle tokens are lent still
    assert_eq!(Pool::of(&none, &dir, false).unwrap().lent, Some((2, 4)));
    drop(held);
}

// Catches: a token with no number passed over by the waiters' sweep (497 T12)
#[test]
fn a_ninth_token_nobody_builds_on_is_found() {
    let (dir, gone) = (scratch("ninth-orphan"), scratch("ninth-gone"));
    let token = dir.join(QUICK);
    let script = format!("exec 9> {}; flock 9; exec sleep 60", token.display());
    let mut holder = std::process::Command::new("bash")
        .args(["-c", &script])
        .current_dir(&gone)
        .spawn()
        .unwrap();
    std::fs::remove_dir_all(&gone).unwrap();
    let wanted = [holder.id()];
    let look = || orphan::idle(Path::new("/proc"), &dir) == wanted;
    let found = l7r_base::poll::until(Duration::from_secs(5), Duration::from_millis(5), look);
    holder.kill().unwrap();
    holder.wait().unwrap();
    assert!(found);
}

// A CRITICAL BUILD'S FIRST BEFORE A SHORT ONE'S (501 T37). Catches: a short build's first taken from the tokens a critical build
// waiting for its own could start on - on the old rule the short build here took the one common token freed and the critical build
// found none - and the ninth, which no critical build takes, kept from the short build meanwhile.
#[test]
fn a_critical_build_waiting_for_its_first_is_handed_the_next_token_freed_before_a_short_build() {
    let (dir, cg) = machine("ninth-critical", 7);
    let mut held = eight(&dir);
    let critical = pool_in(&none, &dir, &cg, true);
    let short = pool_in(&none, &dir, &cg, false).lane();
    let want = critical.want();
    drop(held.remove(5));
    let ninth = first_in_time(&short);
    assert!(ninth.is_some());
    assert!(first(&short).is_none());
    let next = first_in_time(&critical);
    assert!(next.is_some());
    drop((want, next));
    // nobody critical waits: the short build starts on the token freed again
    assert!(first_in_time(&short).is_some());
    drop((ninth, held));
}
