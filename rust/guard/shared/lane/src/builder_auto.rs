// The builder count as the sampler steps it, so that other work on the host does not wait for someone to lower the count by hand. The
// clone's sampler (`rust/gate/crates/measure_sampler/src/measure/sampler/adjust.rs`, which says when) steps the count of builders at once down
// by one and back up, and writes the stepped count to `<git common dir>/l7r-builders-auto.json` (`{"count", "ceiling", "utc", "why",
// "figures"}` among its fields). Every reader of the count to keep filled (`l7r_queue::builder_queue::builders`: `make builder-next`, the
// Stop guard for an idle pool, the handout's line) takes the recorded count (`make builders-set`) lowered to it, never raised past it,
// and no environment variable is over either.
//
// It does not lower the pool's cap or the trees the cache sweep keeps warm (`l7r_base::builder_pool::cap`,
// [`recorded`]). A step down is one builder fewer for a while, not one tree fewer: a tree's warm cache is about 10
// GB and its first cold checks take about three minutes (`docs/process/audits/builder-count.md`), and a step of ten minutes would throw
// both away.
//
// A count is read only while its sampler lives: the clone's pid file (`l7r-sampler.pid`, `<pid> <start time>`) names a living process with
// that start time. A sampler that ends removes the file, but one killed outright leaves it, and the count it left would otherwise hold the
// pool low for good.

use std::path::{Path, PathBuf};

use serde_json::Value;

// The settled count of builders at once, which the pool is kept at unless a recorded count says otherwise. A GUESS
// and a knob: four trees at once were seen to fit the machine's memory and CPU, and nothing yet says that they finish work faster
// than three or five.
// PROCESS: MEASURED_MAX_BUILDERS.count_recorded
pub const BUILDERS: usize = 4;

// The stepped count's file, in the git common directory.
pub const FILE: &str = "l7r-builders-auto.json";
// The sampler's pid file, in the git common directory: `<pid> <start time>` (the measure crate's `sampler::PID`).
pub const SAMPLER_PID: &str = "l7r-sampler.pid";
// The fewest builders a step leaves: a GUESS.
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
pub const FLOOR: usize = 2;

// The stepped count's path under `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// The start time of process `pid` under `proc`, the 22nd field of its `stat`. The fields are split after the last `)`, since the command
// name before it may hold spaces. None where the process is gone or a zombie.
#[must_use]
pub fn began(proc: &Path, pid: u32) -> Option<u64> {
    let text = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).unwrap_or_default();
    let mut fields = text.rsplit_once(')')?.1.split_whitespace();
    let state = fields.next()?;
    let start = fields.nth(18)?.parse().ok()?;
    (state != "Z").then_some(start)
}

// Whether the sampler the pid file under `common` names is alive under `proc`.
#[must_use]
pub fn sampler_alive(common: &Path, proc: &Path) -> bool {
    let text = std::fs::read_to_string(common.join(SAMPLER_PID)).unwrap_or_default();
    let named = text
        .trim()
        .split_once(' ')
        .and_then(|(p, s)| Some((p.parse::<u32>().ok()?, s.parse::<u64>().ok()?)));
    named.is_some_and(|(pid, start)| began(proc, pid) == Some(start))
}

// The record under `common`, whatever its sampler: none where there is none or it does not read.
#[must_use]
pub fn record(common: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path(common)).ok()?).ok()
}

// The stepped count under `common`, where the clone's sampler, as its pid file names it, lives under `proc`.
#[must_use]
pub fn read_in(common: &Path, proc: &Path) -> Option<usize> {
    let n = usize::try_from(record(common)?.get("count")?.as_u64()?).ok()?;
    sampler_alive(common, proc).then_some(n)
}

// [`read_in`] on this machine's `/proc`.
#[must_use]
pub fn read(common: &Path) -> Option<usize> {
    read_in(common, Path::new("/proc"))
}

// The count a reader keeps filled: `recorded` (`make builders-set`), lowered to `stepped` where there is one.
// PROCESS: MEASURED_MAX_BUILDERS.filled_to_count
#[must_use]
pub fn within(recorded: usize, stepped: Option<usize>) -> usize {
    stepped.map_or(recorded, |s| s.min(recorded))
}

// Where the living sampler's stepped count under `common` holds the pool under `recorded` (`make builders-set`), one line with both counts,
// the step's reading and its age at `now` (epoch seconds); none otherwise. Without it a pool held low for hours looks full: `make
// builder-next` would say only that every builder of the count is in flight.
#[must_use]
pub fn holding(common: &Path, proc: &Path, recorded: usize, now: u64) -> Option<String> {
    let rec = record(common)?;
    let count = read_in(common, proc).filter(|n| *n < recorded)?;
    let age = rec["at"].as_u64().map_or_else(
        || "of an unknown age".to_owned(),
        |at| {
            let m = now.saturating_sub(at) / 60;
            format!("{}h{:02}m ago", m / 60, m % 60)
        },
    );
    Some(format!(
        "the sampler's stepped count {count} holds the pool under the recorded {recorded} since {} ({age}): {} - it steps back up by itself as its readings allow (461 T231, 470 T61); `make sampler` shows it\n",
        rec["utc"].as_str().unwrap_or("?"),
        rec["why"].as_str().unwrap_or("?")
    ))
}

// The count recorded in the clone holding `at` (`make builders-set`, [`crate::tiers::builders_at`]), else `default`: a record, not
// an environment knob, because a running session cannot change its hooks' environment.
// PROCESS: MEASURED_MAX_BUILDERS.count_recorded
#[must_use]
pub fn recorded(at: Option<&Path>, default: usize) -> usize {
    at.and_then(crate::tiers::builders_at).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::{
        began, holding, read, read_in, record, recorded, sampler_alive, within, BUILDERS, FILE,
        SAMPLER_PID,
    };
    use l7r_base::tempdir::TempDir;
    use std::path::Path;

    fn me() -> String {
        let pid = std::process::id();
        format!("{pid} {}", began(Path::new("/proc"), pid).unwrap())
    }

    // Asserts MEASURED_MAX_BUILDERS.filled_to_count.
    #[test]
    fn a_stepped_count_is_read_only_while_its_sampler_lives_and_only_ever_lowers() {
        let t = TempDir::new("builder-auto");
        let common = t.path();
        let proc = Path::new("/proc");
        assert_eq!(read_in(common, proc), None);
        std::fs::write(common.join(FILE), r#"{"count": 2, "ceiling": 4}"#).unwrap();
        // no pid file: the count a dead sampler left is no count
        assert_eq!(read_in(common, proc), None);
        assert!(record(common).is_some());
        std::fs::write(common.join(SAMPLER_PID), me()).unwrap();
        assert!(sampler_alive(common, proc));
        assert_eq!(read_in(common, proc), Some(2));
        // a pid file naming this pid with another start time: a reused pid, no sampler
        let pid = std::process::id();
        std::fs::write(common.join(SAMPLER_PID), format!("{pid} 1")).unwrap();
        assert_eq!(read_in(common, proc), None);
        std::fs::write(common.join(SAMPLER_PID), "garbage").unwrap();
        assert!(!sampler_alive(common, proc));
        assert_eq!(
            (within(4, Some(2)), within(4, Some(6)), within(4, None)),
            (2, 4, 4)
        );
    }

    // Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
    #[test]
    fn a_stepped_count_holding_the_pool_under_the_recorded_one_is_said_with_its_reading_and_age() {
        let t = TempDir::new("builder-auto-holding");
        let common = t.path();
        let proc = Path::new("/proc");
        assert_eq!(holding(common, proc, 4, 0), None);
        // a step nine hours old
        std::fs::write(common.join(FILE), r#"{"count": 2, "ceiling": 4, "at": 1796183915, "utc": "2026-12-02T03:58:35Z", "why": "the containers' shared memory cap: 7.38 of 10.00 GiB in use"}"#).unwrap();
        // its sampler gone: no hold
        assert_eq!(holding(common, proc, 4, 1_796_183_915), None);
        std::fs::write(common.join(SAMPLER_PID), me()).unwrap();
        assert_eq!(
            holding(common, proc, 4, 1_796_183_915 + 9 * 3600 + 25 * 60).unwrap(),
            "the sampler's stepped count 2 holds the pool under the recorded 4 since 2026-12-02T03:58:35Z (9h25m ago): the containers' shared memory cap: 7.38 of 10.00 GiB in use - it steps back up by itself as its readings allow (461 T231, 470 T61); `make sampler` shows it\n"
        );
        // at or over the recorded count: nothing held
        assert_eq!(holding(common, proc, 2, 1_796_183_915), None);
        // a record with no time nor reading
        std::fs::write(common.join(FILE), r#"{"count": 2}"#).unwrap();
        assert!(holding(common, proc, 4, 0)
            .unwrap()
            .contains("since ? (of an unknown age): ?"));
    }

    #[test]
    fn the_machine_s_own_processes_answer_for_the_stepped_count() {
        let t = TempDir::new("builder-auto-read");
        assert_eq!(read(t.path()), None);
        std::fs::write(t.path().join(FILE), r#"{"count": 3}"#).unwrap();
        std::fs::write(t.path().join(SAMPLER_PID), me()).unwrap();
        assert_eq!(read(t.path()), Some(3));
    }

    // The settled count is the builder-count knob's default and the pool's cap; what the clone records is over it.
    // Asserts MEASURED_MAX_BUILDERS.count_recorded.
    // Asserts MEASURED_MAX_BUILDERS.cap_follows_count.
    #[test]
    fn the_settled_count_is_the_knob_s_default_and_the_pool_s_cap() {
        // a directory with no list of its own reads the built-in one
        let at = Path::new("/nowhere");
        let knob = l7r_lane_facts::knobs::knob(at, crate::tiers::BUILDER_COUNT).unwrap();
        assert_eq!(knob.default.parse::<usize>(), Ok(BUILDERS));
        assert_eq!(l7r_base::builder_pool::CAP, BUILDERS);
        assert_eq!(recorded(None, 9), 9);
        let t = TempDir::new("builder-auto-recorded");
        let file = t.path().join(l7r_lane_facts::switches::FILE);
        std::fs::create_dir_all(t.path().join(".git")).unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, r#"{"builders": {"state": "6"}}"#).unwrap();
        assert_eq!(recorded(Some(t.path()), 9), 6);
    }
}
