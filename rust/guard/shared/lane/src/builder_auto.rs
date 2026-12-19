// THE BUILDER COUNT'S OWN STEP (feature 461 T231; the GM 2026-11-30: "do we have monitoring in place to be aware when other Claude
// Code sessions are busy on the box doing things which contend for resources"): the clone's sampler (the measure crate's
// `sampler/adjust.rs`) steps the count of builders at once down one while another container on the host is busy and back up one
// once none has been, and writes the stepped count here, `<git common dir>/l7r-builders-auto.json` (`{"count", "ceiling", "utc",
// "why", "figures"}`). Every reader of the count to keep filled (`l7r_queue::builder_queue::builders`: `make builder-next`, the
// pool-idle Stop guard, the handout's line) takes the recorded count (`make builders-set`) LOWERED to it - never raised past it,
// and the environment's `L7R_BUILDERS` still over both.
//
// WHAT IT DOES NOT LOWER: the pool's cap and the trees the cache sweep keeps warm (`l7r_base::builder_pool::cap`,
// `l7r_queue::builder_queue::recorded`). A step down is a builder fewer for a while, not a tree fewer: a tree's warm cache is 7 to 13 GB
// and its first cold checks 166 to 198 s (`docs/process/audits/builder-count.md`), which a ten-minute step would throw away.
//
// A COUNT IS READ ONLY WHILE ITS SAMPLER LIVES: the clone's pid file (`l7r-sampler.pid`, `<pid> <start time>`) names a living process
// with that start time. A sampler ends (its hours, a stop) by removing the file, and a sampler killed outright leaves it, so a count
// its writer no longer stands behind would otherwise hold the pool low for good.
// GUARD_EDIT_OK: feature 461 T231 - adding an operation, the stepped builder count the sampler writes and the queue's count reads

use std::path::{Path, PathBuf};

use serde_json::Value;

// The stepped count's file, in the git common directory.
pub const FILE: &str = "l7r-builders-auto.json";
// The sampler's pid file, in the git common directory: `<pid> <start time>` (the measure crate's `sampler::PID`).
pub const SAMPLER_PID: &str = "l7r-sampler.pid";
// The fewest builders a step leaves (the GM's task line, 461 T231: "never past the tiers' builders setting nor under two").
pub const FLOOR: usize = 2;

// The stepped count's path under `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// The start time of process `pid` under `proc` (the 22nd field of its `stat`, read after the command name's last `)`); none where it
// is gone or a zombie.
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

// The stepped count under `common` where its sampler lives under `proc` (the module's note).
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
#[must_use]
pub fn within(recorded: usize, stepped: Option<usize>) -> usize {
    stepped.map_or(recorded, |s| s.min(recorded))
}

// THE STALL SAID (470 T61): where the living sampler's stepped count under `common` holds the pool under `recorded` (`make
// builders-set`), one line naming both, the step's reading and its age at `now` (epoch seconds); none otherwise. WHY: on 2026-12-02
// a step to 2 held the pool there nine hours with the recorded count 4, and `make builder-next` said only "2 of 2 builders in
// flight" - the GM noticed it, not the session.
// GUARD_EDIT_OK: feature 470 T61 - the stepped count's hold said where make builder-next prints the count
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

#[cfg(test)]
mod tests {
    use super::{began, holding, read, read_in, record, sampler_alive, within, FILE, SAMPLER_PID};
    use l7r_base::tempdir::TempDir;
    use std::path::Path;

    fn me() -> String {
        let pid = std::process::id();
        format!("{pid} {}", began(Path::new("/proc"), pid).unwrap())
    }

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

    #[test]
    fn a_stepped_count_holding_the_pool_under_the_recorded_one_is_said_with_its_reading_and_age() {
        let t = TempDir::new("builder-auto-holding");
        let common = t.path();
        let proc = Path::new("/proc");
        assert_eq!(holding(common, proc, 4, 0), None);
        // the stuck record of 2026-12-02, nine hours on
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
}
