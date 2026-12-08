//! THE WORKSPACE COVERAGE BUILDS OF A WINDOW, WITH ITS PEAK MEMORY AND ITS KILLS (470 T73, promoting 470 T51's
//! `docs/records/measurements/2026-12-02/470-t51-cover-jobs/cover_builds.py`): `make cover-builds [SINCE=] [UNTIL=]`.
//!
//! WHY: 470 T48's owed step-up of the builders from 4 to 5 waits on 10 workspace coverage builds under T48, and on 2026-12-02 two
//! read-only agents counted the same window from the lane's event log and got 6 and 0. One command counts it, so the step is
//! decided from one counted answer.
//!
//! - A WORKSPACE BUILD is T51's definition: an event log `Phase` line with step `cover-build`, 10 or more crates and 20 or more
//!   compiled; a line repeated across the logs (`<git common dir>/l7r-events/*.jsonl`) is counted once by (t0, clone, crates). It is
//!   in the window when its `t0` is. Its wall time is `t1 - t0` (the build slot is taken before `t0`, so a slot wait is not in it).
//! - PEAK MEMORY is the samples' `shared.used` (the shared slice's anon plus kernel: memguard's and the handout line's reading,
//!   470 T40) from every `mem-samples*.jsonl` under the events directory's `samples/`: the window's highest and each build's
//!   highest within its own span (`-` where no sample fell in it). A sample with no `shared` reading is no memory sample.
//! - OOM KILLS are the rises of the samples' `oom_kill` counter (the cgroup's own, since it began) between one sample in the window
//!   and the next; a fall is the cgroup made again and counts none.
//! - MEMGUARD KILLS are memwatch's notices (`~/.claude/memwatch/events/<n>.txt`) that say `memguard killed`, each at its file's
//!   modification time (the notice's own clock is the laptop's local time, no zone); `<n>.mine.txt` is the killed session's copy of
//!   the same kill and is not counted again.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::record::args::{parse, Spec};
use l7r_shared::checks::arbiter::epoch_iso;
use serde_json::Value;

use super::{median, reply};
use crate::Reply;

/// The window's start when no `--since` is given: 470 T48's commit (fcd20f60b9) reached the lane's tree at this time by its
/// reflog (470 T51's results), so the default window holds every build the owed step-up counts and none before T48's -j 10.
const T48_AT: &str = "2026-12-02T11:00:52Z";
/// T51's definition of a workspace build: at least this many crates...
const MIN_CRATES: usize = 10;
/// ...and at least this many compiled.
const MIN_COMPILED: u64 = 20;

const GIB: f64 = 1_073_741_824.0;

const USAGE: &str = "usage: l7r-gate measure cover-builds --events <l7r-events dir> [--memwatch <dir>] [--since ISO] [--until ISO]\n";

/// Where the report reads: the event logs (their `samples/` beneath) and memwatch's directory.
pub struct Dirs {
    pub events: PathBuf,
    pub memwatch: PathBuf,
}

/// One workspace build: its `t0` as written, its start and end in epoch seconds, and its tree's last path component.
struct Build {
    t0: String,
    start: f64,
    end: f64,
    tree: String,
}

/// The `*.jsonl` files directly in `dir` whose name passes `keep`, sorted by name.
fn files(dir: &Path, keep: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                Path::new(n)
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("jsonl"))
                    && keep(n)
            })
        })
        .collect();
    out.sort();
    out
}

/// The window's workspace builds, oldest first.
fn builds(events: &Path, window: (f64, f64)) -> Vec<Build> {
    let (mut out, mut seen) = (Vec::new(), HashSet::new());
    for path in files(events, |_| true) {
        // a log that cannot be read holds no build
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for line in text.lines().filter(|l| l.contains("\"cover-build\"")) {
            let Ok(e) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if e["ev"] != "Phase" || e["step"] != "cover-build" {
                continue;
            }
            let (t0, t1) = (
                e["t0"].as_str().unwrap_or_default(),
                e["t1"].as_str().unwrap_or_default(),
            );
            let clone = e["clone"].as_str().unwrap_or_default();
            let crates = e["crates"].as_array().map_or(0, Vec::len);
            if !seen.insert((t0.to_owned(), clone.to_owned(), e["crates"].to_string())) {
                continue;
            }
            let start = epoch_iso(t0);
            if crates < MIN_CRATES
                || e["compiled"].as_u64().unwrap_or(0) < MIN_COMPILED
                || start < window.0
                || start >= window.1
            {
                continue;
            }
            out.push(Build {
                t0: t0.to_owned(),
                start,
                end: epoch_iso(t1),
                tree: clone.rsplit('/').next().unwrap_or_default().to_owned(),
            });
        }
    }
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    out
}

/// The window's samples, oldest first: each one's time, its `shared.used` in GiB (None where it has none) and its `oom_kill`.
fn samples(events: &Path, window: (f64, f64)) -> Vec<(f64, String, Option<f64>, Option<u64>)> {
    let mut out = Vec::new();
    for path in files(&events.join("samples"), |n| n.starts_with("mem-samples")) {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let utc = v["utc"].as_str().unwrap_or_default();
            let t = epoch_iso(utc);
            if t < window.0 || t >= window.1 || utc.is_empty() {
                continue;
            }
            #[expect(
                clippy::cast_precision_loss,
                reason = "bytes of memory, far below 2^52"
            )]
            let used = v["shared"]["used"].as_u64().map(|b| b as f64 / GIB);
            out.push((t, utc.to_owned(), used, v["oom_kill"].as_u64()));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// memguard's kills in the window: each notice's time and what it killed (`l7r-gate in the diagram container (1.6 GB)`).
fn kills(memwatch: &Path, window: (f64, f64)) -> Vec<(f64, String)> {
    let mut out: Vec<(f64, String)> = std::fs::read_dir(memwatch.join("events"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let stem = name.strip_suffix(".txt")?;
            if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let t = e
                .metadata()
                .ok()?
                .modified()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_secs_f64();
            let body = std::fs::read_to_string(e.path()).ok()?;
            let (_, after) = body.split_once("memguard killed ")?;
            let what = after.find(')').map_or(after, |i| &after[..=i]);
            (window.0 <= t && t < window.1).then(|| (t, what.trim().to_owned()))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// An epoch second as `YYYY-MM-DDTHH:MM:SSZ`.
fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds of the window, whole and after 1970"
    )]
    let (year, month, day, hour, minute, second) = l7r_shared::log::civil(t as u64);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// The report over the window.
fn report(dirs: &Dirs, window: (f64, f64)) -> String {
    let found = builds(&dirs.events, window);
    let sampled = samples(&dirs.events, window);
    let mut out = format!(
        "workspace coverage builds {}..{} (a cover-build Phase line, {MIN_CRATES} or more crates and {MIN_COMPILED} or more compiled: 470 T51's definition): {}\n",
        stamp(window.0),
        stamp(window.1),
        found.len()
    );
    if !found.is_empty() {
        out.push_str("  t0                         wall s  peak GiB  tree\n");
        for b in &found {
            let peak = sampled
                .iter()
                .filter(|s| b.start <= s.0 && s.0 <= b.end)
                .filter_map(|s| s.2)
                .reduce(f64::max)
                .map_or_else(|| "-".to_owned(), |p| format!("{p:.2}"));
            let _ = writeln!(
                out,
                "  {:26} {:6.1}  {peak:>8}  {}",
                b.t0,
                b.end - b.start,
                b.tree
            );
        }
        let mut walls: Vec<f64> = found.iter().map(|b| b.end - b.start).collect();
        let (lo, hi) = (
            walls.iter().copied().fold(f64::INFINITY, f64::min),
            walls.iter().copied().fold(0.0, f64::max),
        );
        let _ = writeln!(
            out,
            "wall time: median {:.1} s, range {lo:.1}-{hi:.1} s",
            median(&mut walls)
        );
    }
    out.push_str("peak memory (the samples' shared.used, memguard's reading): ");
    let read: Vec<(&String, f64)> = sampled.iter().filter_map(|s| Some((&s.1, s.2?))).collect();
    match read
        .iter()
        .copied()
        .reduce(|a, b| if b.1 > a.1 { b } else { a })
    {
        Some((utc, peak)) => {
            let _ = writeln!(out, "{peak:.2} GiB at {utc}, over {} samples", read.len());
        }
        None => out.push_str("no sample in the window\n"),
    }
    let counters: Vec<u64> = sampled.iter().filter_map(|s| s.3).collect();
    let oom: u64 = counters.windows(2).map(|w| w[1].saturating_sub(w[0])).sum();
    let _ = writeln!(
        out,
        "OOM kills (the samples' oom_kill counter's rises): {oom}"
    );
    let killed = kills(&dirs.memwatch, window);
    let _ = writeln!(
        out,
        "memguard kills (memwatch's notices, by their files' times): {}",
        killed.len()
    );
    for (t, what) in killed {
        let _ = writeln!(out, "  {}  {what}", stamp(t));
    }
    out
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure cover-builds: error: {why}\n"),
        2,
    )
}

/// `l7r-gate measure cover-builds --events <dir> [--memwatch <dir>] [--since ISO] [--until ISO]`, `now` the window's end when
/// `--until` is not given; `--memwatch` defaults to `$HOME/.claude/memwatch`.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--events"),
            Spec::value("--memwatch"),
            Spec::value("--since"),
            Spec::value("--until"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let until = at("--until").unwrap_or(now);
    let since = at("--since").unwrap_or_else(|| epoch_iso(T48_AT));
    if since <= 0.0 || until <= since {
        return usage("--since and --until take ISO UTC stamps, --since the earlier");
    }
    let events = PathBuf::from(p.text("--events", ""));
    if !events.is_dir() {
        return usage(&format!("--events {}: not a directory", events.display()));
    }
    let memwatch = match p.text("--memwatch", "") {
        "" => super::home().join(".claude/memwatch"),
        m => PathBuf::from(m),
    };
    reply(
        report(&Dirs { events, memwatch }, (since, until)),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
