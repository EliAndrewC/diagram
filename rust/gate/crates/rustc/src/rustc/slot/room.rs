// THE ROOM SLOTS (feature 472 T11, moved from 462 T625 and 461 T251; a TRIAL): a wide build slot past `L7R_BUILD_SLOTS`, taken
// while the counted ones are held - once only while the containers' shared memory cap had room for one more wide build. 461 T249 measured that CPU, not memory, binds the two
// wide slots (a warm wide build asks 7.3-7.4 cores mean, rustc 9.6 of 11.2 live cores, anon peak 7.11 of 10 GiB;
// `docs/records/measurements/2026-11-30/build-slots/results.md`), with 289.4 slot-wait and 284.4 compile minutes from 2026-11-30 04:43Z to
// 11:43Z. But the 10.0 GiB cap is shared by every Claude container - character-sheet held 8.3 GB at 2026-11-30 12:45Z - so a fixed
// third slot could put the machine past memguard's kill: no fixed count, a slot that opens with the room.
//
// TWO SINCE 489 T74, so four wide builds at once; a trial of its own, KEPT by 489 T81 (the audit's verdict).
// 489 T56's replay of 2026-12-17T21:00Z to 12-18T15:05Z: a fourth place that takes any build cuts the wait for a slot
// 69% (21,422 s to 6,662), where shortest first cuts 18 to 21%
// (`docs/records/measurements/2026-12-18/slot-queuing/results.md`). It charged nothing for memory or for builds slowed by sharing the
// cores and the pool's eight tokens, so the trial reads both, and the wait for a token beside the wait for a slot: before, anon
// peaked at 6.0 GiB and the two waits were 1,591 and 945 s an hour (`docs/records/measurements/2026-12-18/489-t74-fourth-place/`).
// ANY BUILD: the shell's tool builds take the room slots too since then (`build-slot.sh`); they waited for a counted one before.
//
// NO READING SINCE 477 T631: the slot opened only while the containers' shared slice, as the clone's memory sampler read it fresh,
// left a wide build's peak plus a margin (`max - used` at least 2.54 + 0.5 GiB). That instant reading was no bound on the next
// five minutes (a rise up to 6.02 GiB, `docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`), and since 477
// T628 every slot-taking cargo runs at its slot's fixed -j, this one's 1, so the slot is simply open - its memory
// bounded by its -j, not by a reading; since 477 T700 by the token pool's count, whatever the slots.
//
// WHAT TAKES IT: every take of a wide slot through `first_free` - a call's `around`, the small lane's overflow, the pre-warm's
// `free_now` and `spare`; never `take_every` (a workspace coverage build under `L7R_COVER_EVERY_SLOT=1` holds the counted slots,
// and the room slots stay further builds'); and since 489 T74 the shell's tool builds. A hold's start mark says `room`, or `room-2`
// past the first (`mark.rs`), so each trial counts its takes.
//
// THE FOURTH PLACE'S FALSIFIER is the audit's (`docs/process/audits/build-slot/part-4.md`): `L7R_BUILD_SLOTS_ROOM=1` ends it.
//
// THE TRIAL'S FALSIFIER (472 T11's task line): over one working window, `make task-time`'s waiting-on-a-build-slot plus compile minutes not
// lower than 2026-11-30's 289.4 + 284.4, an anon sample over 9 GiB, or a CPU pressure share median over 0.5 with three held - each
// sends it back to two: `L7R_BUILD_SLOTS_ROOM=0`. Its cargo joins the token pool as every slot's (477 T700, `pool.rs`).

// NO PLACES SINCE 494 T22 (`policy.rs`): fourteen room slots at the default policy, so sixteen wide places, past every first token the pool
// gives - no build waits for one, only for its token. At `places` the two above.

// How many room slots stand past the count; `0` is none.
pub(in crate::rustc) const EXTRA: &str = "L7R_BUILD_SLOTS_ROOM";
// PROCESS: GUESS
// THE ROOM'S WIDTH (a knob: `L7R_BUILD_SLOTS_ROOM`; `build-slot.sh` holds the same default): two, the trials' third and fourth wide
// places.
pub(in crate::rustc) const EXTRA_DEFAULT: usize = 2;
// PROCESS: GUESS
// The same where a build waits on tokens alone: past every waiter seen (six builders and the lane's two trees), so never waited for.
pub(in crate::rustc) const OPEN_DEFAULT: usize = 14;

// The start mark's name of room slot `i`, from 0: the first `room`, as before there was a second, any past it `room-2`.
pub(in crate::rustc) const fn place(i: usize) -> &'static str {
    if i == 0 {
        "room"
    } else {
        "room-2"
    }
}

use std::path::Path;

// The room slots of a wide set: how many.
pub(in crate::rustc) struct Room {
    pub(in crate::rustc) extra: usize,
}

impl Room {
    // The room as the run's environment has it: `L7R_BUILD_SLOTS_ROOM` slots (the policy's default under `dir` where unset or no
    // number); none at `0`.
    pub(in crate::rustc) fn of(env: &dyn Fn(&str) -> Option<String>, dir: &Path) -> Option<Self> {
        let extra = env(EXTRA)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or_else(|| {
                if super::policy::tokens(env, dir) {
                    OPEN_DEFAULT
                } else {
                    EXTRA_DEFAULT
                }
            });
        (extra > 0).then_some(Self { extra })
    }

    // The room slots open: all of them, no reading asked (477 T631).
    pub(in crate::rustc) const fn open(&self) -> usize {
        self.extra
    }
}
