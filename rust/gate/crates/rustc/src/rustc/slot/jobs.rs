// THE CARGO'S -j (477 T628, retired by 477 T700): T628 put each slot's cargo at a fixed -j (a counted wide slot 3, the room slot 1,
// the lane 2, the critical slot 8 by 477 T689) so the slots bounded the rustc at once machine-wide, not only the cargo calls (on
// 2026-12-16T14:22:52Z two wide slots, the room slot, the lane and an overflow ran 19 rustc at once and the shared slice reached
// 9.05 GiB, `docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`). But the rustc at once were then slots x jobs:
// a lone build took 3 while 19 cores idled, and raising a -j raised the worst case. Since 477 T700 a slot's cargo joins the
// machine's token pool instead (`pool.rs`): `L7R_BUILD_JOBS`, `L7R_BUILD_JOBS_ROOM`, `L7R_BUILD_JOBS_SMALL` and
// `L7R_BUILD_JOBS_CRITICAL` are read no more. What is left here is the joining and the one fixed -j that stands: 1, a call holding its
// token whose fifo could not be made - still one rustc a token, so no path compiles past the pool's count. A call waits for its
// first token past the slots' ceiling, said each minute (its plan review: never a compile outside the count).
// With no slots at all (`L7R_BUILD_SLOTS=0`, a run under a holder) nothing is set and the holder's jobserver, already in the
// environment, is inherited. A -j on the command line is ignored by a cargo with a jobserver (cargo says so).

use std::collections::BTreeMap;
use std::fs::File;
use std::time::Duration;

use super::pool::{self, Joined, Wait};
use super::Slots;

// The variable cargo reads its -j from: a `-j` on the command line wins over it, and it reaches every cargo the call starts.
pub(in crate::rustc) const CARGO: &str = "CARGO_BUILD_JOBS";
// The -j of a call whose token's fifo could not be made.
// PROCESS: NONE
pub(in crate::rustc) const ALONE: usize = 1;

// The cargo about to start bounded at -j `jobs`: nothing at `0`.
pub(in crate::rustc) fn set(env: &mut BTreeMap<String, String>, jobs: usize) {
    if jobs > 0 {
        env.insert(CARGO.to_owned(), jobs.to_string());
    }
}

// The cargo about to start under `slots` joined to their token pool on its first token, free at once or waited for with no
// ceiling; nothing where the set has no slots or no pool. The wait's length, where it waited.
pub(in crate::rustc) fn bound(
    env: &mut BTreeMap<String, String>,
    slots: &Slots,
) -> (Option<Joined>, Option<Duration>) {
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
    let (first, waited) = p.take_first(Some(&w));
    (joined_on(env, slots, first), waited)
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
