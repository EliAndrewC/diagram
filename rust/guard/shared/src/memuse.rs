//! THE CONTAINERS' MEMORY IN USE (feature 470 T25): what a new pool tree's handout reads before it hands one out. At 2026-12-02
//! about 01:40Z, six builders and the correctness tier's runner (1.6 GB) took the containers to 9.3 GB in use against their 10 GB
//! cap and the laptop's memguard killed the tier runner, halting promotion; the session set the builders to three by hand. The
//! handout had read the process slots (`pids.rs`, 463 T108) and nothing of memory.
//!
//! WHAT IS COUNTED: process memory, `anon` + `kernel` of `memory.stat`, as memwatch and memguard count it ("not counting caches"),
//! never `memory.current`, which counts the page cache the kernel gives back on demand (the same night the session read 10 GB of
//! mostly cache as pressure; 2026-12-02 04:49Z this container: `memory.current` 9.68 GB, anon 2.50, kernel 0.77).
//!
//! WHOSE: the containers' shared slice where the clone's sampler read it fresh - the newest sample's `shared` (its `used`, the
//! slice's anon + kernel, and `max`; the measure crate's `sampler/others.rs`, 461 T256), the file written within [`FRESH_S`] -
//! else this container's own cgroup, a floor of the shared figure (the other containers left out). The sampler records the
//! reading it would give each sample as `mem_use` (`used`, `max`, `from`, `line`), so a refusal's figure can be read back.
//!
//! The sampler's softer line - the builder count stepped down once the shared cap leaves less room than a compile's peak plus a
//! margin (`sampler/adjust.rs`, 461 T257) - comes first in effect only where the sampler runs; this is the floor under it.
//!
//! THE TIER'S AND THE LANE GATE'S PEAK RESERVED (470 T38): at 2026-12-02 about 09:43 laptop time memguard killed the correctness
//! tier's runner again (`l7r-gate lane --tier check`, 1.6 GB, at 9.0 GB in use) with five builders, the lane's gate and the tier
//! running, though the line held: it is read at a handout, and the trees handed out while the tier and the gate sat idle grew into
//! the room those two then took. So the line is lowered by [`RESERVE_BYTES`] for each of the clone's two runners - the lane's,
//! whose gate runs in its session, and the correctness tier's (`l7r-gate lane --work [--tier check] <common>`, each a session of
//! its own through `setsid`) - less the anon memory its session already holds, which the reading counts ([`reserve`]); a runner
//! not running is reserved whole, as the next hand-in starts it. The builders' share is so the same whether the two sit idle or
//! run at their peak.
// GUARD_EDIT_OK: feature 470 T25 - adding an operation, the memory reading the sampler records and the handout reads
// GUARD_EDIT_OK: feature 470 T38 - adding an operation, the tier's and the lane gate's peak reserved under the line

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

/// The share of the cap past which a new tree is not handed out. GUESS, recalibrated on samples (470 T69): 0.7 - at the 10 GiB
/// cap 7.0 GiB less [`reserve`]'s, 5.19 GiB with both runners idle. On the 3,544 samples after 470 T48 held the workspace coverage
/// build to the wide slots (2026-12-02 10:45-21:14Z; `docs/records/measurements/2026-12-02/470-t69-refuse-frac/`), no reading passed 7.82 GiB
/// at any count of trees held (1 to 6), and from every reading band up to 7.0 GiB the next 15 minutes' peak plus one more tree's
/// 0.30 GiB stayed at or under 8.61, under memguard's 9.3; at 0.75 the line would reach bands of 7 samples or fewer. Was 0.6
/// (470 T25, set on samples that held T48's bursts), which refused a third builder at 4.76 GiB.
pub const REFUSE_FRAC: f64 = 0.7;
/// The seconds since the samples file was written within which its newest row is the reading. GUESS (470 T25): six of the
/// sampler's ten-second samples, so one slow `host-diag` call does not drop the shared figure, while a stopped sampler's last
/// reading is not taken for long.
pub const FRESH_S: u64 = 60;
/// The bytes read back from the samples file's end for its newest row. GUESS: a row was about 2.5 KB on 2026-12-02 (three other
/// containers), so 64 KiB holds the last whole row many times over.
const TAIL: u64 = 64 << 10;
/// Bytes in a GiB.
pub const GIB: f64 = 1_073_741_824.0;
/// The peak, bytes, reserved for each of the lane's gate and the correctness tier's runner. MEASURED (470 T40, set by 470 T41;
/// `docs/records/measurements/2026-12-02/470-t40-mem-peaks/results.md`, `docs/process/process-decisions.md` "The memory line reserves less than
/// the runners' whole peaks; the count is not the peak's lever"): 0.97e9 (0.90 GiB) each put the line at 4.19 GiB with both
/// runners idle at 470 T41's 0.6 (5.19 at 470 T69's 0.7), where the sampler's trailing 180 s read past it on 0.9% / 2.1% of 2026-12-01..02's samples at 2 / 3 trees held -
/// against 25.6% / 30.6% at 470 T38's 1.6e9 (line 3.02), which stepped the count toward 1. The runners' compile peaks share the
/// builders' build slots, so reserving their whole peaks (the tier's 3.29, the gate's 4.28 GiB over the idle floor) on top of the
/// builders' counted them twice.
pub const RESERVE_BYTES: u64 = 970_000_000;
// GUARD_EDIT_OK: feature 470 T140 - the samples file and a measurement's share, moved here so the pool-idle Stop reads the line as the handout does
/// The clone's sampler's file under its git common directory, whose newest row is the reading where fresh.
pub const SAMPLES: &str = "l7r-events/samples/mem-samples.jsonl";
/// The share past the line a measurement's warm handout takes (470 T47), GiB. GUESS: a measurement session's own shell, its scripts
/// and the gate binary reading logs, well under one; at a 10 GiB cap with nothing reserved, line and share are 7.00 GiB, 1.38 under
/// memguard's 9.0 GB kill. A knob, never a target. Read by `make builder-tree` and the pool-idle Stop (470 T140).
pub const MEASURE_SHARE_GIB: f64 = 1.0;

/// Memory in use against a cap, in bytes, and whose it is: `shared` (the containers' slice, sampled) or `own` (this container).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Use {
    pub used: u64,
    pub max: u64,
    pub from: &'static str,
}

impl Use {
    /// The line at `frac` of the cap, bytes.
    #[must_use]
    pub fn line(&self, frac: f64) -> u64 {
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a memory cap is far under 2^52 bytes and the share positive"
        )]
        let line = (self.max as f64 * frac) as u64;
        line
    }

    /// Whether the use is past `frac` of the cap.
    #[must_use]
    pub fn over(&self, frac: f64) -> bool {
        self.used > self.line(frac)
    }

    /// THE HANDOUT'S LINE (470 T38): [`REFUSE_FRAC`] of the cap less `reserve` ([`reserve`]'s), bytes.
    #[must_use]
    pub fn handout_line(&self, reserve: u64) -> u64 {
        self.line(REFUSE_FRAC).saturating_sub(reserve)
    }

    /// The reading as a sample's `mem_use` field: its `line` the handout's under `reserve`, the `reserve` beside it.
    #[must_use]
    pub fn json(&self, reserve: u64) -> Value {
        serde_json::json!({"used": self.used, "max": self.max, "from": self.from, "line": self.handout_line(reserve), "reserve": reserve})
    }
}

/// The session id of process `pid` under `proc` (`stat`'s sixth field, past the command's closing parenthesis).
fn session(proc: &Path, pid: &str) -> Option<String> {
    let stat = std::fs::read_to_string(proc.join(pid).join("stat")).ok()?;
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(3)
        .map(str::to_owned)
}

/// Process `pid`'s anon memory under `proc`, bytes (`status`'s `RssAnon`, kB); none where unread.
fn anon(proc: &Path, pid: &str) -> Option<u64> {
    let status = std::fs::read_to_string(proc.join(pid).join("status")).ok()?;
    status.lines().find_map(|l| {
        l.strip_prefix("RssAnon:")?
            .trim()
            .strip_suffix("kB")?
            .trim()
            .parse::<u64>()
            .ok()
            .map(|kb| kb * 1024)
    })
}

/// Which of the clone's runners process `pid` under `proc` is, where its clone is `common`: `tier` for the correctness tier's
/// (`... lane --work --tier check <common>`), `lane` for the lane's (`... lane --work <common>`).
fn runner_of(proc: &Path, pid: &str, common: &Path) -> Option<&'static str> {
    let line = std::fs::read(proc.join(pid).join("cmdline")).ok()?;
    let line = String::from_utf8_lossy(&line);
    let argv: Vec<&str> = line.split('\0').filter(|w| !w.is_empty()).collect();
    let same = |c: &str| {
        let c = Path::new(c);
        c == common
            || c.canonicalize()
                .ok()
                .zip(common.canonicalize().ok())
                .is_some_and(|(a, b)| a == b)
    };
    match argv.as_slice() {
        [_, "lane", "--work", "--tier", "check", c] if same(c) => Some("tier"),
        [_, "lane", "--work", c] if same(c) => Some("lane"),
        _ => None,
    }
}

/// THE RESERVE (the module's note): for each of the clone of `common`'s two runners, [`RESERVE_BYTES`] less the anon memory its
/// session holds under `proc` (a runner not found: the whole of it), summed, bytes.
#[must_use]
pub fn reserve(proc: &Path, common: &Path) -> u64 {
    let pids: Vec<String> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        .collect();
    let runners: Vec<(&str, &String)> = pids
        .iter()
        .filter_map(|p| runner_of(proc, p, common).map(|r| (r, p)))
        .collect();
    ["lane", "tier"]
        .iter()
        .map(|kind| {
            let held: u64 = runners
                .iter()
                .find(|(r, _)| r == kind)
                .map_or(0, |(_, leader)| {
                    pids.iter()
                        .filter(|p| session(proc, p).as_deref() == Some(leader.as_str()))
                        .filter_map(|p| anon(proc, p))
                        .sum()
                });
            RESERVE_BYTES.saturating_sub(held)
        })
        .sum()
}

/// Bytes as GiB, two places.
#[must_use]
pub fn gib(bytes: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "bytes as GiB")]
    let g = bytes as f64 / GIB;
    format!("{g:.2}")
}

/// This container's own use, read from the cgroup directory `cgroup`: `memory.stat`'s `anon` + `kernel` against `memory.max`;
/// none where either is unread or the cap is `max` (no limit).
#[must_use]
pub fn own(cgroup: &Path) -> Option<Use> {
    let stat = std::fs::read_to_string(cgroup.join("memory.stat")).ok()?;
    let keyed = |key: &str| {
        stat.lines().find_map(|l| {
            l.strip_prefix(key)?
                .strip_prefix(' ')?
                .trim()
                .parse::<u64>()
                .ok()
        })
    };
    let max = std::fs::read_to_string(cgroup.join("memory.max"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some(Use {
        used: keyed("anon")? + keyed("kernel")?,
        max,
        from: "own",
    })
}

/// The shared slice's use as a sample row gives it (`shared`'s `used` and `max`); none where the row has none.
#[must_use]
pub fn of_row(row: &Value) -> Option<Use> {
    Some(Use {
        used: row["shared"]["used"].as_u64()?,
        max: row["shared"]["max"].as_u64()?,
        from: "shared",
    })
}

/// The newest row of the samples file `samples`, where the file was written within [`FRESH_S`] of `now` (epoch seconds) and that
/// row reads as JSON; none otherwise.
#[must_use]
pub fn fresh_row(samples: &Path, now: u64) -> Option<Value> {
    let meta = std::fs::metadata(samples).ok()?;
    let written = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    if now.saturating_sub(written) > FRESH_S {
        return None;
    }
    let mut file = std::fs::File::open(samples).ok()?;
    file.seek(SeekFrom::Start(meta.len().saturating_sub(TAIL)))
        .ok()?;
    let mut tail = String::new();
    file.read_to_string(&mut tail).ok()?;
    serde_json::from_str(tail.lines().rev().find(|l| !l.trim().is_empty())?).ok()
}

/// THE READING (the module's note): the shared slice's, from the samples file `samples` where it is fresh at `now` and holds one,
/// else this container's own under `cgroup`; none where neither reads.
#[must_use]
pub fn reading(samples: &Path, cgroup: &Path, now: u64) -> Option<Use> {
    fresh_row(samples, now)
        .as_ref()
        .and_then(of_row)
        .or_else(|| own(cgroup))
}

#[cfg(test)]
mod tests {
    use super::{fresh_row, gib, of_row, own, reading, reserve, Use, RESERVE_BYTES};
    use crate::tempdir::TempDir;

    fn put(path: &std::path::Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    #[test]
    fn own_use_is_anon_and_kernel_against_a_numbered_cap_and_its_lines_are_read() {
        let t = TempDir::new("memuse-own");
        let cg = t.path();
        assert_eq!(own(cg), None);
        put(
            &cg.join("memory.stat"),
            "anon 6000\nfile 90000\nkernel_stack 7\nkernel 1000\n",
        );
        put(&cg.join("memory.max"), "max\n");
        assert_eq!(own(cg), None);
        put(&cg.join("memory.max"), "10000\n");
        let u = own(cg).unwrap();
        assert_eq!(
            u,
            Use {
                used: 7000,
                max: 10000,
                from: "own"
            }
        );
        assert_eq!(
            (u.line(0.6), u.over(0.6), u.over(0.75)),
            (6000, true, false)
        );
        assert_eq!(
            (u.json(0)["line"].clone(), u.json(500)["line"].clone()),
            (7000.into(), 6500.into())
        );
        assert_eq!(
            (
                u.handout_line(500),
                u.handout_line(9000),
                u.json(500)["reserve"].clone()
            ),
            (6500, 0, 500.into())
        );
        assert_eq!(gib(3 << 29), "1.50");
    }

    #[test]
    fn a_fresh_samples_row_gives_the_shared_use_and_a_stale_or_unread_one_the_own() {
        let t = TempDir::new("memuse-row");
        let cg = t.path().join("cgroup");
        let samples = t.path().join("mem-samples.jsonl");
        put(&cg.join("memory.stat"), "anon 100\nkernel 20\n");
        put(&cg.join("memory.max"), "1000\n");
        assert_eq!(reading(&samples, &cg, now()).unwrap().from, "own");
        put(
            &samples,
            "{\"shared\":{\"used\":1,\"max\":2}}\n{\"shared\":{\"used\":800,\"max\":1000}}\n\n",
        );
        let got = reading(&samples, &cg, now()).unwrap();
        assert_eq!((got.used, got.max, got.from), (800, 1000, "shared"));
        // written over a minute before now: stale, the own figure
        assert_eq!(reading(&samples, &cg, now() + 120).unwrap().from, "own");
        // a row with no shared reading
        put(&samples, "{\"anon\":5}\n");
        assert!(fresh_row(&samples, now()).is_some());
        assert_eq!(of_row(&fresh_row(&samples, now()).unwrap()), None);
        assert_eq!(reading(&samples, &cg, now()).unwrap().from, "own");
        put(&samples, "not json\n");
        assert_eq!(fresh_row(&samples, now()), None);
    }

    /// A fixture process `pid` under `proc`: its argv, its session and its anon kB.
    pub(crate) fn process(proc: &std::path::Path, pid: u32, argv: &[&str], sid: u32, anon_kb: u64) {
        let dir = proc.join(pid.to_string());
        put(&dir.join("cmdline"), &format!("{}\0", argv.join("\0")));
        put(
            &dir.join("stat"),
            &format!("{pid} (x y) S 1 {sid} {sid} 0 -1\n"),
        );
        put(
            &dir.join("status"),
            &format!("Name:\tx\nRssAnon:\t  {anon_kb} kB\n"),
        );
    }

    #[test]
    fn each_runner_s_peak_is_reserved_less_what_its_session_holds() {
        // RED FIRST (470 T38): the line read only the reading, so the room the idle tier and gate would take was handed out
        let t = TempDir::new("memuse-reserve");
        let proc = t.path().join("proc");
        let common = t.path().join("clone/.git");
        std::fs::create_dir_all(&common).unwrap();
        let c = common.to_string_lossy().into_owned();
        // another clone that exists, so the canonical paths are compared and differ
        let other = t.path().join("other/.git");
        std::fs::create_dir_all(&other).unwrap();
        let o = other.to_string_lossy().into_owned();
        // no runner: both reserved whole
        std::fs::create_dir_all(&proc).unwrap();
        assert_eq!(reserve(&proc, &common), 2 * RESERVE_BYTES);
        // the lane's runner, its session holding a gate's 500,000 kB beside its own 1,000 kB; another clone's tier runner and a
        // stray process with no stat are not this clone's
        process(&proc, 10, &["/x/l7r-gate", "lane", "--work", &c], 10, 1000);
        process(&proc, 11, &["make", "land"], 10, 500_000);
        process(
            &proc,
            20,
            &["/x/l7r-gate", "lane", "--work", "--tier", "check", &o],
            20,
            9,
        );
        put(&proc.join("30/cmdline"), "cargo\0");
        assert_eq!(reserve(&proc, &common), 2 * RESERVE_BYTES - 501_000 * 1024);
        // the tier's runner past its peak: nothing reserved for it
        process(
            &proc,
            21,
            &["/x/l7r-gate", "lane", "--work", "--tier", "check", &c],
            21,
            2_000_000,
        );
        assert_eq!(reserve(&proc, &common), RESERVE_BYTES - 501_000 * 1024);
    }
}
