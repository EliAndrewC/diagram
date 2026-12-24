// The container's memory limit, which the host may lower while work runs, and what the build slots and the compiler tokens become
// under less; the sampler steps the builder count from the same margin
// (`rust/gate/crates/measure_sampler/src/measure/sampler/adjust.rs`). The counts were all measured under [`FULL`]; under a lower
// limit the work goes on with fewer compilers, so that it leaves the host its memory and is not killed.
//
// Two limits hold, and the lower one counts: this container's own `memory.max`, and that of the slice the containers share, which
// the host lowers and which no file in here shows. The sampler reads the shared one through `host-diag`
// (`rust/gate/crates/measure_sampler/src/measure/sampler/others.rs`) and writes the lower of the two to [`FILE`] beside the build
// slots at each sample. A reader takes the lower of its own `memory.max` and that file, and the file only while it was written
// within [`FRESH_S`], so that a sampler that stopped leaves no lowered limit behind.
//
// The counts follow from the limit in whole MiB, so that `scripts/hooks/lib/build-slot.sh` can reckon the same in shell. Process
// memory is to stay under the limit less [`HEADROOM_MIB`]. Two wide builds are allowed while that margin is at least
// [`TWO_WIDE_MIB`]; the compiler tokens are as many as fit in it, [`BASE_MIB`] taken once and [`RUSTC_MIB`] for each token. At 10
// GiB both are the defaults; at 8 GiB they are one wide slot and 4 tokens.
//
// The sampler writes the shared slice's memory in use to [`USED`] the same way. It is read for the ninth compiler token alone
// (`rust/gate/crates/rustc/src/rustc/slot/pool.rs`), which is left untaken near the line where memguard kills ([`quick`]). With
// no fresh figure there is no room: that token is an extra, and a sampler that stopped must not leave it open.
//
// The lane's runner asks this container alone for room before it starts a builder ([`start_room`]), and reads its figures itself,
// since a sampler that stopped must not hold every start up.

use std::path::Path;
use std::time::SystemTime;

use serde_json::{Map, Value};

// PROCESS: GUESS
// The limit the counts were measured under, bytes; any limit below it is a lowered one.
pub const FULL: u64 = 10 << 30;
// PROCESS: GUESS
// The wide build slots at the full limit: the rustc crate's `slot.rs` takes its default from here and says why two; `build-slot.sh`
// holds the same.
pub const WIDE: usize = 2;
// PROCESS: GUESS
// The compiler tokens at the full limit, the default of `slot/pool.rs`, which says why eight; `build-slot.sh` holds the same.
pub const TOKENS: usize = 8;
// PROCESS: GUESS
// The room kept under the limit, MiB. A GUESS: the builders' runs were judged against this margin at 10 GiB.
pub const HEADROOM_MIB: u64 = 3 * 1024;
// PROCESS: GUESS
// The margin that two wide builds need, MiB: the container's peak, measured at 5.91 GiB, with both wide slots held and two or
// more builds of one crate running beside them.
pub const TWO_WIDE_MIB: u64 = 6052;
// PROCESS: GUESS - memory with no rustc running, MiB: 3.83 GiB, from a line fitted to measured builds.
pub const BASE_MIB: u64 = 3922;
// PROCESS: GUESS
// What each rustc adds, MiB: 0.235 GiB, from the same line.
pub const RUSTC_MIB: u64 = 241;
// The file beside the build slots holding the limit the sampler read, bytes.
pub const FILE: &str = "mem-limit";
// The file beside it holding the shared slice's memory in use as the sampler read it, bytes.
pub const USED: &str = "mem-used";
// PROCESS: GUESS
// The room the ninth token asks under the limit, MiB: about 0.70 GiB, the distance under the limit at which memguard kills, and
// the 1.42 GiB that a build of one crate alone, the kind the token is for, was measured to take at the most. At 10 GiB the token
// is left untaken past 7.88 GiB in use.
pub const QUICK_ROOM_MIB: u64 = 2171;
// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the room a builder's start needs
// PROCESS: GUESS
// The room a builder's start asks under the container's own limit, MiB. A start was seen to grow by up to 0.9 GiB, and past 7.25
// GiB of 10 in use the disk stood stalled a fifth of the time, the programs' own code being read back in. The default of
// the setting `start-room-mib` (`l7r_lane::tiers`).
pub const START_ROOM_MIB: u64 = 2560;
// PROCESS: GUESS
// The share of the last minute, in percent, for which every task of the container stood waiting on memory, past which no builder
// is started. At 26% with 8.5 GB in use the machine did almost no work. The default of the setting `start-stall-pct`.
pub const START_STALL_PCT: u32 = 10;
// PROCESS: GUESS
// The seconds since [`FILE`] or [`USED`] was written within which it is read. A GUESS: six samples, as `memuse::FRESH_S`.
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

// The figure the sampler wrote to `name` under `slots`; none where it is unread or older than [`FRESH_S`] at `now`.
fn sampled(slots: &Path, name: &str, now: SystemTime) -> Option<u64> {
    let file = slots.join(name);
    let fresh = file
        .metadata()
        .and_then(|m| m.modified())
        .is_ok_and(|t| now.duration_since(t).map_or(0, |d| d.as_secs()) <= FRESH_S);
    fresh
        .then(|| std::fs::read_to_string(&file).ok()?.trim().parse().ok())
        .flatten()
}

// The limit as a reader takes it at `now`: the lower of `cgroup`'s own and a fresh [`FILE`] under `slots`.
#[must_use]
pub fn live(cgroup: &Path, slots: &Path, now: SystemTime) -> Option<u64> {
    own(cgroup)
        .into_iter()
        .chain(sampled(slots, FILE, now))
        .min()
}

// Whether the memory in use at `now` leaves room for the ninth token: a fresh [`USED`] under `slots` at least [`QUICK_ROOM_MIB`]
// under the live limit; false where either is not known.
#[must_use]
pub fn quick(cgroup: &Path, slots: &Path, now: SystemTime) -> bool {
    live(cgroup, slots, now)
        .zip(sampled(slots, USED, now))
        .is_some_and(|(limit, used)| (used >> 20) + QUICK_ROOM_MIB <= limit >> 20)
}

// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the room a builder's start needs
// Whether the container of `cgroup` has room for one more builder: its `memory.pressure` at most `stall_pct` percent, and the memory
// its processes and the kernel hold, less what the kernel's slab gives back, at least `room_mib` MiB under its own limit. The
// file cache is no part of that figure, since it is dropped where it is needed. What cannot be read refuses nothing.
#[must_use]
pub fn start_room(cgroup: &Path, (room_mib, stall_pct): (u64, u32)) -> bool {
    let read = |name: &str| std::fs::read_to_string(cgroup.join(name)).unwrap_or_default();
    let pressure = read("memory.pressure");
    let full = pressure.lines().find(|l| l.starts_with("full "));
    let stalled = full
        .and_then(|l| l.split(' ').find_map(|w| w.strip_prefix("avg60=")))
        .and_then(|n| n.parse::<f64>().ok());
    if stalled.is_some_and(|pct| pct > f64::from(stall_pct)) {
        return false;
    }
    let stat = read("memory.stat");
    let held = |key: &str| {
        let line = |l: &str| l.strip_prefix(key)?.strip_prefix(' ')?.parse::<u64>().ok();
        stat.lines().find_map(line)
    };
    let used = ["anon", "shmem", "kernel"].into_iter().filter_map(held);
    let used = used
        .sum::<u64>()
        .saturating_sub(held("slab_reclaimable").unwrap_or(0));
    own(cgroup).is_none_or(|limit| room_mib.saturating_mul(1 << 20).saturating_add(used) <= limit)
}

// `bytes` written to `name` ([`FILE`] or [`USED`]) under `slots`, whole by a rename; nothing where the directory is not there.
pub fn write(slots: &Path, name: &str, bytes: u64) {
    let tmp = slots.join(format!("{name}.{}", std::process::id()));
    let _ = std::fs::write(&tmp, format!("{bytes}\n"))
        .and_then(|()| std::fs::rename(&tmp, slots.join(name)));
}

#[cfg(test)]
mod tests {
    use super::{
        live, margin, of_row, quick, start_room, tokens, wide, write, FILE, FRESH_S, FULL,
        START_ROOM_MIB, START_STALL_PCT, USED,
    };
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
        write(&slots, FILE, GIB);
        assert!(!slots.exists());
        std::fs::create_dir_all(&slots).unwrap();
        std::fs::write(cg.join("memory.max"), "max\n").unwrap();
        assert_eq!(live(&cg, &slots, now), None);
        std::fs::write(cg.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
        assert_eq!(live(&cg, &slots, now), Some(10 * GIB));
        // the shared slice lowered, which only the sampler sees
        write(&slots, FILE, 8 * GIB);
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

    // Catches the ninth token given out near the kill line, or on a figure that nobody writes any more.
    #[test]
    fn the_ninth_token_has_room_only_under_its_line_and_on_a_fresh_reading() {
        let t = TempDir::new("mem-quick");
        let (cg, slots) = (t.join("cg"), t.join("slots"));
        std::fs::create_dir_all(&cg).unwrap();
        std::fs::create_dir_all(&slots).unwrap();
        let now = SystemTime::now();
        let used = |mib: u64| {
            write(&slots, USED, mib << 20);
            quick(&cg, &slots, now)
        };
        assert!(!used(100), "no limit known");
        std::fs::write(cg.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
        assert_eq!([7455, 8069, 8070].map(used), [true, true, false]);
        // the limit lowered to 8 GiB takes the line down with it
        write(&slots, FILE, 8 * GIB);
        assert_eq!([6021, 6022].map(used), [true, false]);
        std::fs::remove_file(slots.join(FILE)).unwrap();
        assert!(used(100));
        let late = SystemTime::now() + Duration::from_secs(FRESH_S + 5);
        assert!(!quick(&cg, &slots, late), "the sampler stopped");
        std::fs::remove_file(slots.join(USED)).unwrap();
        assert!(!quick(&cg, &slots, now), "never written");
    }

    // The settings' defaults.
    const SET: (u64, u32) = (START_ROOM_MIB, START_STALL_PCT);

    // Catches a builder started into a container short of memory, or none started where its figures cannot be read.
    #[test]
    fn a_builder_s_start_has_room_only_under_the_limit_s_margin_and_while_memory_is_not_stalled() {
        let t = TempDir::new("mem-start");
        let cg = t.join("cg");
        std::fs::create_dir_all(&cg).unwrap();
        assert!(start_room(&cg, SET), "nothing read refuses nothing");
        std::fs::write(cg.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
        assert!(start_room(&cg, SET), "no use read");
        // anon, shmem and the kernel's, less what its slab gives back; the file cache and a longer name are no part of it
        let used = |mib: u64| {
            let stat = format!(
                "anon {}\nfile {}\nkernel {}\nshmem {}\nanon_thp {}\nslab_reclaimable {}\n",
                (mib - 200) << 20,
                9 * GIB,
                200 << 20,
                100 << 20,
                9 * GIB,
                100 << 20,
            );
            std::fs::write(cg.join("memory.stat"), stat).unwrap();
            start_room(&cg, SET)
        };
        assert_eq!([7680, 7681].map(used), [true, false]);
        let full = |pct: &str| {
            let some = "some avg10=90.00 avg60=90.00 avg300=90.00 total=1";
            let text = format!("{some}\nfull avg10=99.00 avg60={pct} avg300=0.00 total=1\n");
            std::fs::write(cg.join("memory.pressure"), text).unwrap();
            used(1000)
        };
        assert_eq!(["10.00", "10.01", "x"].map(full), [true, false, true]);
        // each figure is the one given: 1,000 MiB in use, 4% stalled
        full("4.00");
        let given = [(9240, 4), (9241, 4), (9240, 3), (u64::MAX, 100)];
        let let_in = given.map(|set| start_room(&cg, set));
        assert_eq!(let_in, [true, false, false, false]);
        // no limit of its own: only a stall refuses
        std::fs::write(cg.join("memory.max"), "max\n").unwrap();
        assert!(used(9000));
    }
}
