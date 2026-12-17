// THE ROOM SLOT (feature 472 T11, moved from 462 T625 and 461 T251; a TRIAL): a wide build slot past `L7R_BUILD_SLOTS`, taken
// while the counted ones are held - once only while the containers' shared memory cap had room for one more wide build. 461 T249 measured that CPU, not memory, binds the two
// wide slots (a warm wide build asks 7.3-7.4 cores mean, rustc 9.6 of 11.2 live cores, anon peak 7.11 of 10 GiB;
// `docs/records/measurements/2026-11-30/build-slots/results.md`), with 289.4 slot-wait and 284.4 compile minutes from 2026-11-30 04:43Z to
// 11:43Z. But the 10.0 GiB cap is shared by every Claude container - character-sheet held 8.3 GB at 2026-11-30 12:45Z - so a fixed
// third slot could put the machine past memguard's kill: no fixed count, a slot that opens with the room.
//
// NO READING SINCE 477 T631: the slot opened only while the containers' shared slice, as the clone's memory sampler read it fresh,
// left a wide build's peak plus a margin (`max - used` at least 2.54 + 0.5 GiB). That instant reading was no bound on the next
// five minutes (a rise up to 6.02 GiB, `docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`), and since 477
// T628 every slot-taking cargo runs at its slot's fixed -j, this one's 1: two counted wide slots at 3, this one at 1 and the
// lane at 2 are the 9 rustc the samples bear, so the slot is simply open - a slot of the count's fixed pool, its memory
// bounded by its -j, not by a reading.
//
// WHAT TAKES IT: every take of a wide slot through `first_free` - a call's `around`, the small lane's overflow, the pre-warm's
// `free_now` and `spare`; never `take_every` (a workspace coverage build under `L7R_COVER_EVERY_SLOT=1` holds the counted slots,
// and the room slot stays a further build's). Its hold's start mark says `room` (`mark.rs`), so the trial counts its takes.
//
// THE TRIAL'S FALSIFIER (the task line): over one working window, `make task-time`'s waiting-on-a-build-slot plus compile minutes not
// lower than 2026-11-30's 289.4 + 284.4, an anon sample over 9 GiB, or a CPU pressure share median over 0.5 with three held - each
// sends it back to two: `L7R_BUILD_SLOTS_ROOM=0`. Its cargo runs at a -j of its own, 1 (477 T628, `jobs.rs`).

// The room slots past the count (GUESS, a knob: `L7R_BUILD_SLOTS_ROOM`): one, the trial's third; `0` is none.
pub(in crate::rustc) const EXTRA: &str = "L7R_BUILD_SLOTS_ROOM";
pub(in crate::rustc) const EXTRA_DEFAULT: usize = 1;

// The room slots of a wide set: how many, and their -j.
pub(in crate::rustc) struct Room {
    pub(in crate::rustc) extra: usize,
    // The -j of a cargo a room slot's take starts (477 T628, `jobs.rs`).
    pub(in crate::rustc) jobs: usize,
}

impl Room {
    // The room as the run's environment has it: `L7R_BUILD_SLOTS_ROOM` slots (the default where unset or no number); none at `0`.
    pub(in crate::rustc) fn of(env: &dyn Fn(&str) -> Option<String>) -> Option<Self> {
        let extra = env(EXTRA)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(EXTRA_DEFAULT);
        (extra > 0).then(|| Self {
            extra,
            jobs: super::jobs::of(env, super::jobs::ROOM, super::jobs::ROOM_DEFAULT),
        })
    }

    // The room slots open: all of them, no reading asked (477 T631).
    pub(in crate::rustc) const fn open(&self) -> usize {
        self.extra
    }
}
