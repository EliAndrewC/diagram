// THE CONTAINER'S MEMORY LIMIT, LOWERED WHILE WORK RUNS (489 T76; the GM 2026-12-18: "that same thing might happen if your maximum RAM
// is lowered from 10 gigs to 8 gigs, because I'm doing something on the host machine ... I want your work to continue, but then have
// it not interfere with what I am doing on the host"). Every figure the build slots, the token pool and the builder count were set
// from was measured under 10 GiB; this module says what each becomes under less.
//
// WHICH LIMIT: the lower of two. This container's own `memory.max`, and the containers' shared slice's, which the host's meeting mode
// lowers (`/host-scripts/launch-container.sh`, "host-priority") and which no file in here shows: the sampler reads it through
// `host-diag` (the measure_time crate's `sampler/others.rs`) and writes the lower of the two to [`FILE`] beside the build slots
// each sample. A reader takes the lower of its own `memory.max` and that file, the file only while written within [`FRESH_S`], so a
// sampler that stopped leaves no lowered limit behind.
//
// WHAT FOLLOWS FROM IT, in whole MiB so `scripts/hooks/lib/build-slot.sh` reckons the same: process memory is to stay under the
// limit less [`HEADROOM_MIB`]. Two wide builds fit while that is at least [`TWO_WIDE_MIB`]; the compiler tokens are those whose fit
// ([`BASE_MIB`] and [`RUSTC_MIB`] each) stays under it. At 10 GiB both are the defaults; at 8 GiB one wide slot and 4 tokens.
// GUARD_EDIT_OK: feature 489 T76 - adding an operation, the live memory limit the sampler writes and the build slots read

use std::path::Path;
use std::time::SystemTime;

use serde_json::{Map, Value};

// PROCESS: GUESS
// The limit the counts were measured under, bytes: under it the limit is LOWERED.
pub const FULL: u64 = 10 << 30;
// PROCESS: GUESS
// The wide build slots at the full limit: the rustc crate's `slot.rs` takes its default from here and says why two; `build-slot.sh`
// holds the same.
pub const WIDE: usize = 2;
// PROCESS: GUESS
// The compiler tokens at the full limit, the default of `slot/pool.rs`, which says why eight; `build-slot.sh` holds the same.
pub const TOKENS: usize = 8;
// PROCESS: GUESS
// The room kept under the limit, MiB. GUESS: 3 GiB, the margin the builder runs of 2026-11-26 were read against at 10 GiB.
pub const HEADROOM_MIB: u64 = 3 * 1024;
// PROCESS: GUESS
// The container's peak with two lane builds at once, MiB: 5.91 GiB, MEASURED (489 T56, T57;
// `docs/records/measurements/2026-12-18/489-t57-lane-width/results.md`).
pub const TWO_WIDE_MIB: u64 = 6052;
// PROCESS: GUESS - memory with no rustc, MiB: 3.83 GiB, MEASURED (477 T621's fit;
// `docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`).
pub const BASE_MIB: u64 = 3922;
// PROCESS: GUESS
// What each rustc adds, MiB: 0.235 GiB, MEASURED by the same fit.
pub const RUSTC_MIB: u64 = 241;
// The file beside the build slots holding the limit the sampler read, bytes.
pub const FILE: &str = "mem-limit";
// PROCESS: GUESS
// The seconds since [`FILE`] was written within which it is read. GUESS: six samples, as `memuse::FRESH_S`.
pub const FRESH_S: u64 = 60;

// The memory a sample is counted over at `limit`, bytes: the limit less the headroom.
#[must_use]
pub const fn margin(limit: u64) -> u64 {
    limit.saturating_sub(HEADROOM_MIB << 20)
}

// The wide build slots at `limit`, `count` at the full one: one where the limit has no room for two.
#[must_use]
pub fn wide(limit: Option<u64>, count: usize) -> usize {
    match limit {
        Some(l) if margin(l) >> 20 < TWO_WIDE_MIB => count.min(1),
        _ => count,
    }
}

// The compiler tokens at `limit`, `count` at the full one: never under one.
#[must_use]
pub fn tokens(limit: Option<u64>, count: usize) -> usize {
    limit.map_or(count, |l| {
        let fit = (margin(l) >> 20).saturating_sub(BASE_MIB) / RUSTC_MIB;
        usize::try_from(fit).unwrap_or(count).max(1).min(count)
    })
}

// The `memory.max` under `cgroup`, bytes; none where unread or `max`.
#[must_use]
pub fn own(cgroup: &Path) -> Option<u64> {
    std::fs::read_to_string(cgroup.join("memory.max"))
        .ok()?
        .trim()
        .parse()
        .ok()
}

// A sample's limit: its `limit`, as the sampler put it there (a slice it could not read keeps its last), else the lower of its `max`
// and its `shared` slice's; none where it has none of them.
#[must_use]
pub fn of_row(row: &Map<String, Value>) -> Option<u64> {
    let own = row.get("max").and_then(Value::as_u64);
    let shared = row.get("shared").and_then(|s| s["max"].as_u64());
    let kept = row.get("limit").and_then(Value::as_u64);
    kept.or_else(|| own.into_iter().chain(shared).min())
}

// The limit as a reader takes it at `now`: the lower of `cgroup`'s own and a fresh [`FILE`] under `slots`.
#[must_use]
pub fn live(cgroup: &Path, slots: &Path, now: SystemTime) -> Option<u64> {
    let file = slots.join(FILE);
    let fresh = file
        .metadata()
        .and_then(|m| m.modified())
        .is_ok_and(|t| now.duration_since(t).map_or(0, |d| d.as_secs()) <= FRESH_S);
    let sampled = fresh
        .then(|| std::fs::read_to_string(&file).ok()?.trim().parse().ok())
        .flatten();
    own(cgroup).into_iter().chain(sampled).min()
}

// `limit` written to [`FILE`] under `slots`, whole by a rename; nothing where the directory is not there.
pub fn write(slots: &Path, limit: u64) {
    let tmp = slots.join(format!("{FILE}.{}", std::process::id()));
    let _ = std::fs::write(&tmp, format!("{limit}\n"))
        .and_then(|()| std::fs::rename(&tmp, slots.join(FILE)));
}

#[cfg(test)]
mod tests {
    use super::{live, margin, of_row, tokens, wide, write, FILE, FRESH_S, FULL};
    use crate::tempdir::TempDir;
    use std::time::{Duration, SystemTime};

    const GIB: u64 = 1 << 30;

    #[test]
    fn a_lowered_limit_takes_the_slots_and_tokens_down_and_the_full_one_leaves_them() {
        let at = |g: u64| (wide(Some(g * GIB), 2), tokens(Some(g * GIB), 8));
        assert_eq!(at(12), (2, 8));
        assert_eq!(at(10), (2, 8));
        assert_eq!(at(9), (2, 8));
        assert_eq!(at(8), (1, 4));
        // far too low: one of each still, so work goes on
        assert_eq!(at(2), (1, 1));
        assert_eq!((wide(None, 2), tokens(None, 8)), (2, 8));
        // a count of none stays none
        assert_eq!((wide(Some(GIB), 0), tokens(Some(GIB), 0)), (0, 0));
        assert_eq!(
            (margin(FULL), margin(8 * GIB), margin(GIB)),
            (7 * GIB, 5 * GIB, 0)
        );
    }

    #[test]
    fn the_limit_is_the_lower_of_the_container_s_own_and_the_sampler_s_fresh_one() {
        let t = TempDir::new("mem-limit");
        let (cg, slots) = (t.join("cg"), t.join("slots"));
        std::fs::create_dir_all(&cg).unwrap();
        let now = SystemTime::now();
        assert_eq!(live(&cg, &slots, now), None);
        // no slot directory: nothing written, nothing made
        write(&slots, GIB);
        assert!(!slots.exists());
        std::fs::create_dir_all(&slots).unwrap();
        std::fs::write(cg.join("memory.max"), "max\n").unwrap();
        assert_eq!(live(&cg, &slots, now), None);
        std::fs::write(cg.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
        assert_eq!(live(&cg, &slots, now), Some(10 * GIB));
        // the shared slice lowered, which only the sampler sees
        write(&slots, 8 * GIB);
        assert_eq!(live(&cg, &slots, now), Some(8 * GIB));
        // the sampler stopped: its limit is not held to
        let late = SystemTime::now() + Duration::from_secs(FRESH_S + 5);
        assert_eq!(live(&cg, &slots, late), Some(10 * GIB));
        std::fs::write(slots.join(FILE), "junk").unwrap();
        assert_eq!(live(&cg, &slots, now), Some(10 * GIB));
        // and a sample's the same way
        let row = serde_json::json!({"max": 10, "shared": {"max": 8}});
        assert_eq!(of_row(row.as_object().unwrap()), Some(8));
        assert_eq!(of_row(&serde_json::Map::new()), None);
        // the slice unread this sample: the limit the sampler kept
        let kept = serde_json::json!({"max": 10, "limit": 8});
        assert_eq!(of_row(kept.as_object().unwrap()), Some(8));
    }
}
