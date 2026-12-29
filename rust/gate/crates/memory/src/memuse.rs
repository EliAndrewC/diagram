// The memory the containers have in use, and the line it must be under before the correctness tier's runner is started again
// (`lane_runner/src/runner/check/revive.rs`, in the gate's crates). Near the cap memguard, the laptop's own watcher, kills a
// process of the containers, and it may be that runner, without which nothing is promoted to `develop`. The sampler records both
// figures with each sample, as `mem_use`. Neither holds back a builder's tree: a builder held adds about 0.10 GiB, and the
// compiles, which fill the cap, are bounded by the build slots.
//
// What is counted is process memory, the `anon` and `kernel` of `memory.stat`, as the laptop's watchers count it. `memory.current`
// would not do: it holds the page cache too, which the kernel gives back on demand, so it can stand near the cap where little is in
// use.
//
// Whose memory: the containers' shared slice's, where the clone's sampler has written its file within [`FRESH_S`] (the `shared` of
// its newest sample). Else this container's own cgroup's, which leaves the other containers out and so is a floor of the shared
// figure.
//
// The line keeps room for the clone's two runners, the lane's, whose gate runs in its session, and the correctness tier's. A
// reading made while they are idle says nothing of what they will take once they work, so the line is lowered by [`RESERVE_BYTES`]
// for each, less the anon memory that its session already holds, which the reading counts. For a runner that is not running the
// whole is kept, since the next hand-in starts it.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

// GUESS: the share of the cap where the line stands before the runners' reserve is taken off. At a cap of 10 GiB that is 7.0 GiB,
// and 5.19 GiB with both runners idle. In the samples it was set from, the peak of the 15 minutes after any reading up to 7.0 GiB,
// with one more tree's 0.30 GiB, stayed at or under 8.61 GiB, and memguard kills a process at 9.3 GiB. Too few samples reached
// above 7.0 GiB to judge a higher share, and 0.6 refused work at 4.76 GiB in use.
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted
pub const REFUSE_FRAC: f64 = 0.7;
// How old the samples file may be, in seconds, for its newest row to be the reading. GUESS: six of the sampler's ten-second
// samples, so that one slow `host-diag` call does not drop the shared figure, while a stopped sampler's last reading is not taken
// for long.
pub const FRESH_S: u64 = 60;
// The bytes read back from the samples file's end for its newest row. GUESS: a row is about 2.5 KB with three other containers
// running, so 64 KiB holds the last whole row many times over.
// PROCESS: GUESS
const TAIL: u64 = 64 << 10;
pub const GIB: f64 = 1_073_741_824.0;
// The bytes reserved for each of the lane's gate and the correctness tier's runner. It is less than their whole compile peaks (4.28
// and 3.29 GiB over the idle floor) on purpose: they compile in the same build slots as the builders, so to reserve those peaks
// whole on top of the builders' would count them twice. The value is measured, with the line at 0.6 of the cap: the sampler's
// readings stood past it on about 1 to 2% of the samples at 2 or 3 trees held, against 26 to 31% with 1.6e9 reserved
// (`docs/process/process-decisions.md`, "The memory line reserves less than the runners' whole peaks; the count is not the peak's
// lever").
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted
pub const RESERVE_BYTES: u64 = 970_000_000;
// The clone's samples file, under the git common directory.
pub const SAMPLES: &str = "karo-events/samples/mem-samples.jsonl";
// Memory in use against a cap, in bytes, and whose it is: `shared` (the containers' slice, sampled) or `own` (this container).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Use {
    pub used: u64,
    pub max: u64,
    pub from: &'static str,
}

impl Use {
    // The line at `frac` of the cap, bytes.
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

    // Whether the use is past `frac` of the cap.
    #[must_use]
    pub fn over(&self, frac: f64) -> bool {
        self.used > self.line(frac)
    }

    // The line that the tier's revive waits under, in bytes: [`REFUSE_FRAC`] of the cap less `reserve` ([`reserve`]'s).
    #[must_use]
    pub fn handout_line(&self, reserve: u64) -> u64 {
        self.line(REFUSE_FRAC).saturating_sub(reserve)
    }

    // The reading as a sample's `mem_use` field, its `line` being [`Use::handout_line`]'s under `reserve`.
    #[must_use]
    pub fn json(&self, reserve: u64) -> Value {
        serde_json::json!({"used": self.used, "max": self.max, "from": self.from, "line": self.handout_line(reserve), "reserve": reserve})
    }
}

// The session id of process `pid` under `proc` (`stat`'s sixth field, past the command's closing parenthesis).
fn session(proc: &Path, pid: &str) -> Option<String> {
    let stat = std::fs::read_to_string(proc.join(pid).join("stat")).ok()?;
    stat.rsplit_once(')')?
        .1
        .split_whitespace()
        .nth(3)
        .map(str::to_owned)
}

// Process `pid`'s anon memory under `proc`, bytes (`status`'s `RssAnon`, kB); none where unread.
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

// Which of the clone's runners process `pid` under `proc` is, where its clone is `common`: `tier` for the correctness tier's
// (`... lane --work --tier check <common>`), `lane` for the lane's (`... lane --work <common>`).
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

// What the line is lowered by, in bytes: for each of the two runners of the clone `common`, [`RESERVE_BYTES`] less the anon memory
// that the processes of its session hold under `proc`. Each runner leads a session of its own. One that is not found counts whole.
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

// Bytes as GiB, two places.
#[must_use]
pub fn gib(bytes: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "bytes as GiB")]
    let g = bytes as f64 / GIB;
    format!("{g:.2}")
}

// This container's own use, read from the cgroup directory `cgroup`: `memory.stat`'s `anon` + `kernel` against `memory.max`;
// none where either is unread or the cap is `max` (no limit).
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

// The shared slice's use as a sample row gives it (`shared`'s `used` and `max`); none where the row has none.
#[must_use]
pub fn of_row(row: &Value) -> Option<Use> {
    Some(Use {
        used: row["shared"]["used"].as_u64()?,
        max: row["shared"]["max"].as_u64()?,
        from: "shared",
    })
}

// The newest row of the samples file `samples`, where the file was written within [`FRESH_S`] of `now` (epoch seconds) and that
// row reads as JSON; none otherwise.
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

// The reading: the shared slice's, from the samples file `samples` where it is fresh at `now` and holds one, else this container's
// own under `cgroup`; none where neither can be read.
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
    use karo_os::tempdir::TempDir;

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

    // Asserts DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted.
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

    // Asserts DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted.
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

    // A fixture process `pid` under `proc`: its argv, its session and its anon kB.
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

    // Asserts DEAD_RUNNER_RESTARTS_ITSELF.unsupervised_promotion_restarted.
    #[test]
    fn each_runner_s_peak_is_reserved_less_what_its_session_holds() {
        // would catch: a line that leaves no room for what an idle runner will take once it works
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
        process(&proc, 10, &["/x/karo-gate", "lane", "--work", &c], 10, 1000);
        process(&proc, 11, &["make", "land"], 10, 500_000);
        process(
            &proc,
            20,
            &["/x/karo-gate", "lane", "--work", "--tier", "check", &o],
            20,
            9,
        );
        put(&proc.join("30/cmdline"), "cargo\0");
        assert_eq!(reserve(&proc, &common), 2 * RESERVE_BYTES - 501_000 * 1024);
        // the tier's runner past its peak: nothing reserved for it
        process(
            &proc,
            21,
            &["/x/karo-gate", "lane", "--work", "--tier", "check", &c],
            21,
            2_000_000,
        );
        assert_eq!(reserve(&proc, &common), RESERVE_BYTES - 501_000 * 1024);
    }
}
