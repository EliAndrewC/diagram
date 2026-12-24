// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
// A disk that goes on filling while its sweeps end and free next to nothing: the sweeps run on time, so [`super::found`] is silent, and
// nothing else says that they no longer help. The sweep's record gives, for the disk of the repository and the build output (the image)
// and for `/tmp`'s, what it freed, what was free as it ended, and the largest folders it passed over and why
// (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly/passed.rs`). Said for each disk once and then hourly.

use std::path::Path;

use l7r_base::names::{SWEEP_LITTLE_GB, SWEEP_LITTLE_KNOB};
use serde_json::{json, Value};

use super::super::{stall, stamp, Finding};
use crate::dispatch::disk::{LOW_GB, LOW_KNOB};

// GUESS knob: below this many gigabytes free on `/tmp`'s disk it is short. The image's bound is the one at which a runner starts a sweep at
// once ([`LOW_GB`]).
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const TMP_LOW_GB: f64 = 20.0;
pub const TMP_LOW_KNOB: &str = "LANE_WATCHDOG_TMP_LOW_GB";
// GUESS knob: a disk that lost this many gigabytes over the last [`PASSES`] sweeps is filling, however much is left. The image once fell by
// 14 GB in 40 minutes.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const FALL_GB: f64 = 10.0;
pub const FALL_KNOB: &str = "LANE_WATCHDOG_DISK_FALL_GB";
// GUESS: how many sweeps back the fall is counted from, about three hours.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const PASSES: usize = 3;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "disk-filling";

// The gigabytes a finding is judged by.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    // A sweep that freed less freed next to nothing.
    pub little: f64,
    pub image_low: f64,
    pub tmp_low: f64,
    pub fall: f64,
}

impl Bounds {
    // The bounds from `env`; a knob that is no number is the default.
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let knob = |k, d| crate::locks::knob(env, k, d).unwrap_or(d);
        Self {
            little: knob(SWEEP_LITTLE_KNOB, SWEEP_LITTLE_GB),
            image_low: knob(LOW_KNOB, LOW_GB),
            tmp_low: knob(TMP_LOW_KNOB, TMP_LOW_GB),
            fall: knob(FALL_KNOB, FALL_GB),
        }
    }
}

// One disk's part of a sweep that ended: when, and its gigabytes freed and left free.
struct Pass<'a> {
    t: f64,
    freed: f64,
    free: f64,
    passed: &'a Value,
}

// `disk`'s part of each sweep in `record`, in order, its free space under `free`. A line that lacks one of the figures is no pass.
fn passes<'a>(record: &'a [Value], disk: &str, free: &str) -> Vec<Pass<'a>> {
    let gb = |v: &Value| v.as_f64().map(|b| b / 1e9);
    record
        .iter()
        .filter_map(|l| {
            Some(Pass {
                t: l7r_base::iso::parse(l["utc"].as_str()?)?,
                freed: gb(&l["freed"][disk])?,
                free: gb(&l[free])?,
                passed: &l["passed"][disk],
            })
        })
        .collect()
}

// The gigabytes the disk lost over the [`PASSES`] sweeps up to the one at `i`, and how many there were.
fn fell(all: &[Pass], i: usize) -> (f64, usize) {
    let first = i.saturating_sub(PASSES);
    (all[first].free - all[i].free, i - first)
}

// The largest folders passed over, as the finding names them.
fn largest(passed: &Value) -> String {
    let named: Vec<String> = passed["largest"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let gb = f["bytes"].as_f64()? / 1e9;
            let (folder, why) = (f["folder"].as_str()?, f["why"].as_str()?);
            Some(format!("{folder} {gb:.1} GB ({why})"))
        })
        .collect();
    let left = match passed["unsized"].as_u64() {
        Some(n) if n > 0 => format!("; {n} more not sized"),
        _ => String::new(),
    };
    if named.is_empty() {
        format!("none sized{left}")
    } else {
        named.join(", ") + &left
    }
}

// The findings at `now`, one for each disk whose last sweep, ended within `bound` seconds, freed next to nothing while the disk is short or
// falling, and which `log`, the watchdog's, has not said in this period of `again` seconds. The periods count from the first such sweep of
// an unbroken run of them. An older sweep is [`super::found`]'s to say.
#[must_use]
pub fn found(
    common: &Path,
    log: &[Value],
    now: f64,
    (bound, again): (f64, f64),
    b: &Bounds,
) -> Vec<Finding> {
    let record = super::record(common);
    let disks = [
        (
            "image",
            "free_after",
            b.image_low,
            "the image (repository and build output)",
        ),
        ("tmp", "tmp_free_after", b.tmp_low, "/tmp"),
    ];
    let mut out = Vec::new();
    for (disk, free, low, name) in disks {
        let all = passes(&record, disk, free);
        let helpless =
            |i: usize| all[i].freed < b.little && (all[i].free < low || fell(&all, i).0 >= b.fall);
        let run = (0..all.len()).rev().take_while(|i| helpless(*i)).last();
        let (Some(first), Some(last)) = (run, all.last()) else {
            continue;
        };
        if now - last.t >= bound {
            continue;
        }
        let since = all[first].t;
        let Some(n) = stall::period(since, now, 0.0, again) else {
            continue;
        };
        let key = format!("{disk}:{}", stall::key(since, n));
        if stall::said(log, KIND, &key) {
            continue;
        }
        let (down, over) = fell(&all, all.len() - 1);
        let short = if last.free < low {
            format!(", under {low:.0} GB")
        } else {
            String::new()
        };
        let falling = if down >= b.fall {
            format!(", down {down:.1} GB over the last {over} sweeps")
        } else {
            String::new()
        };
        out.push(Finding {
            kind: KIND,
            line: format!(
                "watchdog: the disk sweep ended at {} freed {:.1} GB of {name}, which goes on filling: {:.1} GB free{short}{falling} - the \
                 largest passed over: {} - free one of them by hand once nothing uses it, or lower the ages the sweep goes by (make disk-sweep \
                 lists what it would take now)",
                stamp(last.t),
                last.freed,
                last.free,
                largest(last.passed),
            ),
            evidence: json!({"key": key, "free_gb": last.free, "freed_gb": last.freed}),
        });
    }
    out
}

#[cfg(test)]
mod tests;
