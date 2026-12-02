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
// GUARD_EDIT_OK: feature 470 T25 - adding an operation, the memory reading the sampler records and the handout reads

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

/// The share of the cap past which a new tree is not handed out. GUESS (470 T25): at the 10 GiB cap, 6.0 GiB - a wide compile's
/// measured peak (2.54 GiB, 461 T249) and half a GiB of margin still land under the 9.3 GB at which memguard killed the tier
/// runner (2026-12-02 about 01:40Z). This container's anon read 2 to 4 GB while the gate was quiet and peaked at 6.95 GB with four
/// to five builders compiling, so a handout waits out a compile peak and goes ahead between them.
pub const REFUSE_FRAC: f64 = 0.6;
/// The seconds since the samples file was written within which its newest row is the reading. GUESS (470 T25): six of the
/// sampler's ten-second samples, so one slow `host-diag` call does not drop the shared figure, while a stopped sampler's last
/// reading is not taken for long.
pub const FRESH_S: u64 = 60;
/// The bytes read back from the samples file's end for its newest row. GUESS: a row was about 2.5 KB on 2026-12-02 (three other
/// containers), so 64 KiB holds the last whole row many times over.
const TAIL: u64 = 64 << 10;
/// Bytes in a GiB.
pub const GIB: f64 = 1_073_741_824.0;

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

    /// The reading as a sample's `mem_use` field.
    #[must_use]
    pub fn json(&self) -> Value {
        serde_json::json!({"used": self.used, "max": self.max, "from": self.from, "line": self.line(REFUSE_FRAC)})
    }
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
    use super::{fresh_row, gib, of_row, own, reading, Use};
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
        assert_eq!(u.json()["line"], 6000);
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
}
