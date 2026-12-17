// THE SLOT'S -j (477 T628, lever 1 of 477 T621): the slots bounded the number of compiling cargo CALLS, never the number of rustc.
// Each call ran at cargo's own -j (22 cores) but the workspace coverage build's -j 10, so on 2026-12-16T14:22:52Z two wide slots,
// the room slot, the small lane and an overflow ran 19 rustc at once and the containers' shared slice reached 9.05 GiB at 14:23:27Z,
// memguard killing a rustc and the lane's runner (`docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`). Over
// 37.8 h of samples (2026-12-15..16) under 10 rustc at once held the slice at p99 7.94 / max 9.00 GiB, 10-14 at p99 9.09, and the
// fit was 0.235 GiB a rustc on a 3.83 GiB base.
//
// So every cargo call that takes a slot runs at that slot's FIXED -j: `CARGO_BUILD_JOBS` put in the environment of the cargo it
// starts (`slot.rs`'s `around`, `around_as`, `around_every`, `around_small`; the pre-warm's build, `prewarm.rs`; the wide lint's
// passes, `lint/wide.rs`, its slot's -j shared out among them; the shell's tool builds, `build-slot.sh`, the same knobs), a slot's
// -j a share of one machine-wide pool. A call past the ceiling, which runs without a slot, still runs at its set's -j, so no path
// starts a cargo at -j 22; with no slots at all (`L7R_BUILD_SLOTS=0`, a run under a holder) nothing is set and the holder's -j,
// already in the environment, is inherited. A -j on the command line still wins (`L7R_COVER_JOBS` asked, a hand run).
//
// THE POOL (GUESS, a knob each - `L7R_BUILD_JOBS` a counted wide slot's, `L7R_BUILD_JOBS_ROOM` the room slot's, `L7R_BUILD_JOBS_SMALL`
// a lane place's): the two counted wide slots - and so a lane's overflow into one, the pre-warm's, a tool build's - at 3, the room
// slot (`room.rs`, open only while the shared cap has a wide build's room) at 1, the lane (a build or lint pass of one crate alone,
// `lint-fix` among them) at 2: 2 x 3 + 1 x 1 + 1 x 2 = 9 rustc with the room slot open, 8 without - the 9 the samples bear (10-14
// reached p99 9.09 GiB, the kill about 9.3). WHAT A -j COSTS, measured first (`docs/records/measurements/2026-12-16/477-t628-jobs/`,
// a cold test build of this crate, its 50-odd units, under a wide slot at load 15-29 on 22 cores): -j 22 90.2 and 89.9 s, -j 3 194.2
// and 211.3 s, -j 2 282.5 s - so the counted slots, which carry the cold builds, take 3 and the room slot, an extra, the 1 left,
// never 2 x 3 + 3 = 11 nor every wide slot at 2 (a cold build 1.4 times as long again as at 3). A warm build of a crate or two runs
// few rustc and loses less. Its test, `the_default_pool_stays_under_the_samples_rustc` (`tests/jobs.rs`), refuses a default past
// [`POOL`].

use std::collections::BTreeMap;

use super::{Hold, Slots};

// The variable cargo reads its -j from: a `-j` on the command line wins over it, and it reaches every cargo the call starts.
pub(in crate::rustc) const CARGO: &str = "CARGO_BUILD_JOBS";
// A counted wide slot's -j.
pub(in crate::rustc) const WIDE: &str = "L7R_BUILD_JOBS";
// PROCESS: GUESS
pub(in crate::rustc) const WIDE_DEFAULT: usize = 3;
// The room slot's -j (`room.rs`).
pub(in crate::rustc) const ROOM: &str = "L7R_BUILD_JOBS_ROOM";
// PROCESS: GUESS
pub(in crate::rustc) const ROOM_DEFAULT: usize = 1;
// The small lane's -j.
pub(in crate::rustc) const SMALL: &str = "L7R_BUILD_JOBS_SMALL";
// PROCESS: GUESS
pub(in crate::rustc) const SMALL_DEFAULT: usize = 2;
// The rustc at once the defaults are held under (MEASURED, 477 T621: under 10 at once, p99 7.94 / max 9.00 GiB of the shared slice);
// its test's alone.
// PROCESS: NONE
#[cfg(test)]
pub(in crate::rustc) const POOL: usize = 9;

// A -j from the run's environment: `knob`'s number, else `default`; `0` is cargo's own.
pub(in crate::rustc) fn of(
    env: &dyn Fn(&str) -> Option<String>,
    knob: &str,
    default: usize,
) -> usize {
    env(knob)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

// The -j of a cargo started under `slots` and `hold`: the room slot's where the hold is a room slot's, else the set's; `0` (cargo's
// own, nothing set) where the set has no slots, the holder's -j inherited.
pub(in crate::rustc) fn of_hold(slots: &Slots, hold: Option<&Hold>) -> usize {
    if slots.count == 0 {
        return 0;
    }
    match (hold, &slots.room) {
        (Some(h), Some(room)) if h.room => room.jobs,
        _ => slots.jobs,
    }
}

// The cargo about to start bounded at -j `jobs`: nothing at `0`.
pub(in crate::rustc) fn set(env: &mut BTreeMap<String, String>, jobs: usize) {
    if jobs > 0 {
        env.insert(CARGO.to_owned(), jobs.to_string());
    }
}

// The cargo about to start under `slots` and `hold` bounded at their -j (`of_hold`).
pub(in crate::rustc) fn bound(
    env: &mut BTreeMap<String, String>,
    slots: &Slots,
    hold: Option<&Hold>,
) {
    set(env, of_hold(slots, hold));
}

// The -j a take bound the cargo about to start at (`bound`): `0`, cargo's own, where it set none.
pub(in crate::rustc) fn bound_at(env: &BTreeMap<String, String>) -> usize {
    env.get(CARGO).and_then(|v| v.parse().ok()).unwrap_or(0)
}

// One of `width` passes run side by side under one slot of -j `jobs` (`lint/wide.rs`): its share, one at the least; `0` stays `0`.
pub(in crate::rustc) fn share(jobs: usize, width: usize) -> usize {
    if jobs == 0 {
        return 0;
    }
    (jobs / width.max(1)).max(1)
}
