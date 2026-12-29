// THE ROOM SLOTS: wide build slots past `KARO_BUILD_SLOTS`, taken while every counted one is held. No memory reading gates them,
// since a reading says nothing of the next five minutes of a compile: the token pool bounds the rustc at once, whatever the slots
// (`pool.rs`), and a room slot adds a cargo call.
//
// HOW MANY follows the policy (`policy.rs`). At its default there are fourteen, so sixteen wide places, past every first token the
// pool gives - no build waits for a place, only for its token. At `places` there are two, so four wide places: a replay showed that
// a fourth place that takes any build cuts the wait for a slot by two thirds, far more than taking the shortest build first would.
// `docs/process/audits/build-slot/part-4.md` has what would send it back; `KARO_BUILD_SLOTS_ROOM` sets the number, `0` none.
//
// WHAT TAKES THEM: every take of a wide slot through `first_free` - a call's `around`, the small lane's overflow, a critical
// build's wait - and the shell's tool builds (`build-slot.sh`);
// never `take_every` (a workspace coverage build under `KARO_COVER_EVERY_SLOT=1` holds the counted slots, and the room slots stay
// further builds'). A hold's start mark says `room`, or `room-2` past the first (`mark.rs`), so that the takes can be counted.

// How many room slots stand past the count; `0` is none.
pub(in crate::rustc) const EXTRA: &str = "KARO_BUILD_SLOTS_ROOM";
// PROCESS: COMPILER_PLACES_SHARED.slots_hold_nothing_back
// THE ROOM'S WIDTH at `places` (GUESS, a knob: `KARO_BUILD_SLOTS_ROOM`; `build-slot.sh` holds the same default): two, the third and fourth
// wide places.
pub(in crate::rustc) const EXTRA_DEFAULT: usize = 2;
// PROCESS: COMPILER_PLACES_SHARED.slots_hold_nothing_back
// The same where a build waits on tokens alone (GUESS): past every waiter seen (six builders and the lane's two trees), so never waited for.
pub(in crate::rustc) const OPEN_DEFAULT: usize = 14;

// The start mark's name of room slot `i`, from 0: the first `room`, any past it `room-2`.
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
    // The room as the run's environment has it: `KARO_BUILD_SLOTS_ROOM` slots (the policy's default under `dir` where unset or no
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

    // The room slots open: all of them, no memory reading asked.
    pub(in crate::rustc) const fn open(&self) -> usize {
        self.extra
    }
}
