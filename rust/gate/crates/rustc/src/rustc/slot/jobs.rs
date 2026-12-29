// THE CARGO'S -j. A slot's cargo has no -j of its own: a fixed one makes the rustc at once slots x jobs, so a lone build leaves
// most cores idle and a higher -j raises the worst case for memory. It joins the machine's token pool instead (`pool.rs`). What is
// here is the joining and the one fixed -j there is, 1, for two calls: one holding its token whose fifo could not be made, still
// one rustc a token; and one told it has nothing to compile (`run.rs`'s `cargo_current`), which takes no token, so that a wrong
// telling starts one rustc past the pool's count and no more. A call waits for its first token past the slots' ceiling, said each
// minute, so that it never compiles outside that count.
//
// With no slots at all (`KARO_BUILD_SLOTS=0`, a run under a holder) nothing is set and the holder's jobserver, already in the
// environment, is inherited. A -j on the command line is ignored by a cargo with a jobserver (cargo says so).

use std::collections::BTreeMap;
use std::fs::File;
use std::path::Path;
use std::time::Duration;

use karo_gate_rustc_base::line::Line;

use super::pool::{self, locked, Joined, Wait, LOCK_UN};
use super::Slots;
use crate::rustc::target_lock;

// The variable cargo reads its -j from: a `-j` on the command line wins over it, and it reaches every cargo the call starts.
pub(in crate::rustc) const CARGO: &str = "CARGO_BUILD_JOBS";
// The -j of a call whose token's fifo could not be made, and of one told it has nothing to compile.
// PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins
pub(in crate::rustc) const ALONE: usize = 1;

// The cargo about to start bounded at -j `jobs`: nothing at `0`.
pub(in crate::rustc) fn set(env: &mut BTreeMap<String, String>, jobs: usize) {
    if jobs > 0 {
        env.insert(CARGO.to_owned(), jobs.to_string());
    }
}

// The cargo about to start under `slots` joined to their token pool on its first token, free at once or waited for with no
// ceiling; nothing where the set has no slots or no pool. Where it waited, the line it stood in. The token is kept only with the turn of
// the build directory of `lock`, cargo's own there: where another build holds that directory it is given back, the directory waited
// for and a token asked for again (`target_lock.rs`).
pub(in crate::rustc) fn bound(
    env: &mut BTreeMap<String, String>,
    slots: &Slots,
    lock: &Path,
) -> (Option<Joined>, Option<Line>) {
    let Some(p) = slots.pool.as_ref().filter(|_| slots.count > 0) else {
        return (None, None);
    };
    let say = |line: &str| eprint!("{line}");
    let w = Wait {
        ceiling: Duration::MAX,
        notice: slots.notice,
        poll: slots.poll,
        say: &say,
    };
    let mut stood: Option<Line> = None;
    loop {
        let (first, waited) = p.take_first(Some(&w));
        stood = match (stood, waited) {
            (Some(before), Some(now)) => Some(before.and(now)),
            (before, now) => before.or(now),
        };
        if let Some(turn) = target_lock::turn(lock) {
            let joined = joined_on(env, slots, first).map(|j| j.in_turn(turn));
            return (joined, stood);
        }
        // unlocked, and not only closed: a child forked meanwhile may hold a copy of the open file
        for token in first {
            locked(&token, LOCK_UN);
        }
        stood = Some(stood.unwrap_or_default().left());
        target_lock::wait_within(slots, Duration::MAX, lock, &mut |line| say(line));
    }
}

// The cargo about to start under `slots` joined to their pool on `first`, a token it holds: where its fifo cannot be made, the
// token kept and the cargo at -j [`ALONE`]. Nothing where there is no token, no slots or no pool.
pub(in crate::rustc) fn joined_on(
    env: &mut BTreeMap<String, String>,
    slots: &Slots,
    first: Option<File>,
) -> Option<Joined> {
    let p = slots.pool.as_ref().filter(|_| slots.count > 0)?;
    Some(pool::join(p, first?, env).unwrap_or_else(|token| {
        set(env, ALONE);
        Joined::alone(token)
    }))
}

// The flags of the jobserver a call joined (`pool::FLAGS`), from its `env`, to put on a further cargo run under the same hold
// (`lint/wide.rs`'s passes).
pub(in crate::rustc) fn carried(env: &BTreeMap<String, String>) -> Vec<(String, String)> {
    pool::FLAGS
        .iter()
        .chain(&[CARGO])
        .filter_map(|k| env.get(*k).map(|v| ((*k).to_owned(), v.clone())))
        .collect()
}
