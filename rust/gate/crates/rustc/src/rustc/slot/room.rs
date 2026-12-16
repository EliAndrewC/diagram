// THE ROOM SLOT (feature 472 T11, moved from 462 T625 and 461 T251; a TRIAL): a wide build slot past `L7R_BUILD_SLOTS`, taken only
// while the containers' shared memory cap has room for one more wide build. 461 T249 measured that CPU, not memory, binds the two
// wide slots (a warm wide build asks 7.3-7.4 cores mean, rustc 9.6 of 11.2 live cores, anon peak 7.11 of 10 GiB;
// `docs/records/measurements/2026-11-30/build-slots/results.md`), with 289.4 slot-wait and 284.4 compile minutes from 2026-11-30 04:43Z to
// 11:43Z. But the 10.0 GiB cap is shared by every Claude container - character-sheet held 8.3 GB at 2026-11-30 12:45Z - so a fixed
// third slot could put the machine past memguard's kill: no fixed count, a slot that opens with the room.
//
// THE READING: the containers' shared slice as the clone's memory sampler read it, the newest row of
// `<git common dir>/l7r-events/samples/mem-samples.jsonl` written within `l7r_shared::memuse::FRESH_S` (its `shared` `used` and
// `max`, anon + kernel, 461 T256's reading of every container). Room is `max - used`; the slot is open while it is at least
// [`NEED_GIB`], read afresh at each look a waiter makes once the counted slots are all held. A stale file, a row with no shared
// figure, no file - a clone where no sampler runs - is NO room: this container's own cgroup sees none of the others, the very
// reading the task line says to replace (`l7r_shared::memuse::own` is a floor of the shared use, never a ceiling of it).
//
// WHAT TAKES IT: every take of a wide slot through `first_free` - a call's `around`, the small lane's overflow, the pre-warm's
// `free_now` and `spare`; never `take_every` (a workspace coverage build under `L7R_COVER_EVERY_SLOT=1` holds the counted slots,
// and the room slot stays a further build's). Its hold's start mark says `room` (`mark.rs`), so the trial counts its takes.
//
// THE TRIAL'S FALSIFIER (the task line): over one working window, `make task-time`'s waiting-on-a-build-slot plus compile minutes not
// lower than 2026-11-30's 289.4 + 284.4, an anon sample over 9 GiB, or a CPU pressure share median over 0.5 with three held - each
// sends it back to two: `L7R_BUILD_SLOTS_ROOM=0`. Its cargo runs at a -j of its own, 1 (477 T628, `jobs.rs`).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

// The room slots past the count (GUESS, a knob: `L7R_BUILD_SLOTS_ROOM`): one, the trial's third; `0` is none.
pub(in crate::rustc) const EXTRA: &str = "L7R_BUILD_SLOTS_ROOM";
pub(in crate::rustc) const EXTRA_DEFAULT: usize = 1;
// The room, GiB, the shared cap must leave for the room slot to open: a wide build's peak, 2.54 GiB MEASURED (461 T249, the tool
// build, the widest), plus the margin 0.5 GiB, a GUESS - the sampler's own `COMPILE_PEAK_GIB + MEM_MARGIN_GIB` (461 T257,
// `measure/sampler/adjust.rs`), so the slot opens exactly where the sampler would not step the builder count down for memory.
pub(in crate::rustc) const NEED_GIB: f64 = 2.54 + 0.5;
const SAMPLES: &str = "l7r-events/samples/mem-samples.jsonl";

// The room slots of a wide set: how many, and the samples file whose shared reading opens them.
pub(in crate::rustc) struct Room {
    pub(in crate::rustc) extra: usize,
    pub(in crate::rustc) samples: PathBuf,
    // The -j of a cargo a room slot's take starts (477 T628, `jobs.rs`).
    pub(in crate::rustc) jobs: usize,
}

impl Room {
    // The room as the run's environment has it for the tree `tree`: `L7R_BUILD_SLOTS_ROOM` slots (the default where unset or no
    // number), read from the tree's git common directory's samples; none at `0`.
    pub(in crate::rustc) fn of(env: &dyn Fn(&str) -> Option<String>, tree: &Path) -> Option<Self> {
        let extra = env(EXTRA)
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(EXTRA_DEFAULT);
        let common = l7r_shared::checks::common_dir(tree);
        (extra > 0).then(|| Self {
            extra,
            samples: common.join(SAMPLES),
            jobs: super::jobs::of(env, super::jobs::ROOM, super::jobs::ROOM_DEFAULT),
        })
    }

    // The room slots open at this instant: all of them where the fresh shared reading leaves [`NEED_GIB`], else none.
    pub(in crate::rustc) fn open(&self) -> usize {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let roomy = l7r_shared::memuse::fresh_row(&self.samples, now)
            .as_ref()
            .and_then(l7r_shared::memuse::of_row)
            .is_some_and(|u| {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a memory cap is far under 2^52 bytes"
                )]
                let room = u.max.saturating_sub(u.used) as f64 / l7r_shared::memuse::GIB;
                room >= NEED_GIB
            });
        if roomy {
            self.extra
        } else {
            0
        }
    }
}
