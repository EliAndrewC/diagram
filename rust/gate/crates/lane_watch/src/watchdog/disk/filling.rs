// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
// A disk running out while its sweeps end on time, so that [`super::found`] is silent. Builds take tens of gigabytes and give them back
// within hours, and none of that is said: a disk is short under its floor, or where the fall of its low point from one day to the next
// would bring it there within a day. The rest stays in the sweeps' record, which gives, for the disk of the repository and the build output
// (the image) and for `/tmp`'s, what was freed, what was free as the sweep ended, and the largest folders passed over and why
// (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly/passed.rs`). Said for each disk once and then hourly. Before either, and
// whatever is free, comes a sweep whose time ran out with no build folder reached: that one gives nothing back.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{stall, stamp, Finding};

// GUESS knob: below this many gigabytes free the image is short. A runner starts a sweep at once at 40, so that sweep has had its try
// before anything is said.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const IMAGE_FLOOR_GB: f64 = 30.0;
pub const IMAGE_FLOOR_KNOB: &str = "LANE_WATCHDOG_DISK_FLOOR_GB";
// GUESS knob: the same for `/tmp`'s disk.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const TMP_LOW_GB: f64 = 20.0;
pub const TMP_LOW_KNOB: &str = "LANE_WATCHDOG_TMP_LOW_GB";

// The two days compared, and the time between two sayings of a sweep that reached no build folder.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
const DAY: f64 = 86_400.0;

// The finding's kind in the watchdog's log.
pub const KIND: &str = "disk-filling";

// The gigabytes free under which each disk is short.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub image: f64,
    pub tmp: f64,
}

impl Bounds {
    // The bounds from `env`; a knob that is no number is the default.
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let knob = |k, d| crate::locks::knob(env, k, d).unwrap_or(d);
        Self {
            image: knob(IMAGE_FLOOR_KNOB, IMAGE_FLOOR_GB),
            tmp: knob(TMP_LOW_KNOB, TMP_LOW_GB),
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
                t: karo_os::iso::parse(l["utc"].as_str()?)?,
                freed: gb(&l["freed"][disk])?,
                free: gb(&l[free])?,
                passed: &l["passed"][disk],
            })
        })
        .collect()
}

// A disk's low point of one day and of the day after it, and when the same fall again reaches the floor.
struct Trend {
    was: f64,
    low: f64,
    at: f64,
}

// The trend at the sweep at `i` where it reaches `floor` within a day; None where that sweep left more free than the one before, or the
// record does not hold two days. A low point already under the floor was said as it stood, and a disk back above it has recovered.
fn trend(all: &[Pass], i: usize, floor: f64) -> Option<Trend> {
    let now = all[i].t;
    let rose = i > 0 && all[i].free > all[i - 1].free;
    if rose || now - all[0].t < 2.0 * DAY {
        return None;
    }
    // the low point of the sweeps that ended `from` to `to` days before this one
    let low = |from: f64, to: f64| {
        let aged = all[..=i]
            .iter()
            .filter(|p| (from * DAY..to * DAY).contains(&(now - p.t)));
        aged.map(|p| p.free).min_by(f64::total_cmp)
    };
    let (was, low) = (low(1.0, 2.0)?, low(0.0, 1.0)?);
    let days = (low - floor) / (was - low);
    (was > low && low >= floor && days < 1.0).then_some(Trend {
        was,
        low,
        at: now + days * DAY,
    })
}

// The largest folders the last sweep in `all` to size any passed over, as the finding names them. A sweep that freed something sizes none.
fn largest(all: &[Pass]) -> String {
    let Some((p, folders)) = all
        .iter()
        .rev()
        .find_map(|p| Some((p, p.passed["largest"].as_array()?)))
    else {
        return "none sized".to_owned();
    };
    let named: Vec<String> = folders
        .iter()
        .filter_map(|f| {
            let gb = f["bytes"].as_f64()? / 1e9;
            let (folder, why) = (f["folder"].as_str()?, f["why"].as_str()?);
            Some(format!("{folder} {gb:.1} GB ({why})"))
        })
        .collect();
    let left = match p.passed["unsized"].as_u64() {
        Some(n) if n > 0 => format!("; {n} more not sized"),
        _ => String::new(),
    };
    let named = if named.is_empty() {
        "none sized".to_owned()
    } else {
        named.join(", ")
    };
    format!("{named}{left}, as of {}", stamp(p.t))
}

// The key of a run of sweeps that began at `since`, for `what`, in its period of `again` seconds at `now`; None where `log`, the
// watchdog's, has said it or the clock is behind the sweep's.
fn fresh(log: &[Value], what: &str, since: f64, now: f64, again: f64) -> Option<String> {
    let n = stall::period(since, now, 0.0, again)?;
    let key = format!("{what}:{}", stall::key(since, n));
    (!stall::said(log, KIND, &key)).then_some(key)
}

// The finding where the last sweep in `record`, ended within `bound` seconds, ran out of time with none of the build folders reached. Said
// once for an unbroken run of such sweeps and then daily, since a mend takes its hours to reach the tools the sweep runs.
fn unreached(record: &[Value], log: &[Value], now: f64, bound: f64) -> Option<Finding> {
    let ends: Vec<(f64, &Value)> = record
        .iter()
        .filter_map(|l| Some((karo_os::iso::parse(l["utc"].as_str()?)?, l)))
        .collect();
    let none = |l: &Value| {
        let of = l["folders"]["of"].as_u64().unwrap_or(0);
        l["cut"] == true && of > 0 && l["folders"]["reached"] == 0
    };
    let run = ends.iter().rev().take_while(|(_, l)| none(l));
    let since = run.last()?.0;
    let (t, last) = ends.last().filter(|(t, _)| now - t < bound)?;
    let key = fresh(log, "unreached", since, now, DAY)?;
    let free = last["free_after"].as_f64().unwrap_or(0.0) / 1e9;
    Some(Finding {
        kind: KIND,
        line: format!(
            "watchdog: the disk sweep ended at {} reached none of the {} build folders: its {} s ran out first, so it gave none of their \
             space back ({free:.1} GB free) - find what took the time (its line in karo-lane/disk-sweep.jsonl gives each part) and file the \
             mend, or do nothing where an open task mends it; a folder freed by hand or lower ages do not",
            stamp(*t),
            last["folders"]["of"],
            last["secs"],
        ),
        evidence: json!({"key": key, "free_gb": free}),
    })
}

// The findings at `now`: a last sweep that reached no build folder, then one for each disk that is short or will be within a day as its
// last sweep, ended within `bound` seconds, left it, and which `log`, the watchdog's, has not said in this period of `again` seconds. The
// periods count from the first such sweep of an unbroken run of them. An older sweep is [`super::found`]'s to say.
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
            b.image,
            "the image (repository and build output)",
        ),
        ("tmp", "tmp_free_after", b.tmp, "/tmp"),
    ];
    let mut out: Vec<Finding> = unreached(&record, log, now, bound).into_iter().collect();
    for (disk, free, floor, name) in disks {
        let all = passes(&record, disk, free);
        let short = |i: usize| all[i].free < floor || trend(&all, i, floor).is_some();
        let run = (0..all.len()).rev().take_while(|i| short(*i)).last();
        let (Some(first), Some(last)) = (run, all.last()) else {
            continue;
        };
        if now - last.t >= bound {
            continue;
        }
        let Some(key) = fresh(log, disk, all[first].t, now, again) else {
            continue;
        };
        let how = trend(&all, all.len() - 1, floor).map_or_else(
            || format!("under {floor:.0} GB"),
            |t| {
                format!(
                    "under {floor:.0} GB by {} at this rate: its low point of a day fell from {:.1} to {:.1} GB",
                    stamp(t.at),
                    t.was,
                    t.low
                )
            },
        );
        out.push(Finding {
            kind: KIND,
            line: format!(
                "watchdog: {name} has {:.1} GB free, {how}; the disk sweep ended at {} freed {:.1} GB - the largest passed over: {} - free \
                 one of them by hand once nothing uses it, or lower the ages the sweep goes by (make disk-sweep lists what it would take now)",
                last.free,
                stamp(last.t),
                last.freed,
                largest(&all),
            ),
            evidence: json!({"key": key, "free_gb": last.free, "freed_gb": last.freed}),
        });
    }
    out
}

#[cfg(test)]
mod tests;
