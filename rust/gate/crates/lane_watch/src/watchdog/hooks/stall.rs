// A moment in which the machine stood still: the disk or the memory kept every process waiting, and any hook that ran then was slow. The
// hook has nothing to mend, so its run is recorded as the stall's, with what the disk, the memory and the processor were doing, and
// `make watchdog-report` counts the stalls ([`tally`]). None wakes the session.
//
// The memory sampler's lines hold the pressure of each ten seconds. Where they cover a slow run they alone decide: two hooks slow together can
// also be waiting on one lock of ours, which is theirs to mend. With no sample there, a hook of another session slow at the same time is the sign.
//
// PROCESS: STOP_HOOKS_TIME_BUDGET.stall_recorded

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::Run;

// GUESS: the share of the last ten seconds, in percent, in which every process waited for the disk, from which it is a stall. It was at 41,
// 48 and 59 beside the three wakes with nothing to do, and at 30 or more in a tenth of the samples of the 38 hours to 2026-12-26T01:41Z.
// PROCESS: STOP_HOOKS_TIME_BUDGET.stall_recorded
pub const IO_FULL: f64 = 30.0;
// GUESS: the same for memory, whose waits are rarer and read the disk as well.
// PROCESS: STOP_HOOKS_TIME_BUDGET.stall_recorded
pub const MEM_FULL: f64 = 10.0;
// The seconds from one sample to the next, about: the sample that follows a run holds its last seconds.
// PROCESS: NONE - the match of one record's line to the other's
const LAG_S: f64 = 10.0;
// GUESS: slow runs no further apart than this are of one stall.
// PROCESS: NONE - how a count joins its lines
const JOIN_S: f64 = 30.0;

// The record, in the lane's directory: a line for each stall.
const FILE: &str = "stalls.jsonl";
// What of a sample a stall's line keeps, beside its time.
// no setting: `max` here is a field's name, no effort
const KEPT: [&str; 10] = [
    "utc", "host", "own", "others", "load1", "cur", "max", "rustc", "held", "top_args",
];

fn file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join(FILE)
}

// One sample: when, and the disk's and the memory's pressure, the host's or the container's, whichever is higher.
struct Sample {
    at: f64,
    disk: f64,
    memory: f64,
    row: Value,
}

impl Sample {
    // How far past its mark the worse of the two is.
    fn weight(&self) -> f64 {
        (self.disk / IO_FULL).max(self.memory / MEM_FULL)
    }
}

// The samples of `common` that its file's end holds.
fn samples(common: &Path) -> Vec<Sample> {
    let text = super::tail(&common.join(karo_gate_memory::memuse::SAMPLES));
    let one = |line: &str| {
        let row: Value = serde_json::from_str(line).ok()?;
        let most = |key: &str| {
            let of = |place: &str| row[place][key][0].as_f64().unwrap_or_default();
            of("host").max(of("own"))
        };
        Some(Sample {
            at: karo_os::iso::parse(row["utc"].as_str()?)?,
            disk: most("io_full"),
            memory: most("mem_full"),
            row,
        })
    };
    text.lines().filter_map(one).collect()
}

// The worst sample of the time `from` to `to`; none where none was taken.
fn worst(samples: &[Sample], from: f64, to: f64) -> Option<&Sample> {
    let near = |s: &&Sample| s.at >= from && s.at <= to + LAG_S;
    let by = |a: &&Sample, b: &&Sample| a.weight().total_cmp(&b.weight());
    samples.iter().filter(near).max_by(by)
}

// What stalled the machine while `r` ran, one of the runs `slow`; none where nothing did.
fn cause(r: &Run, slow: &[Run], samples: &[Sample]) -> Option<&'static str> {
    let from = r.at - r.secs;
    if let Some(s) = worst(samples, from, r.at) {
        let by = if s.disk / IO_FULL >= s.memory / MEM_FULL {
            "disk"
        } else {
            "memory"
        };
        return (s.weight() >= 1.0).then_some(by);
    }
    let beside = |o: &Run| o.session != r.session && o.at >= from && o.at - o.secs <= r.at;
    slow.iter().any(beside).then_some("not sampled")
}

// Records under `common` the stalls that the runs `slow` met, in order of time, and gives the runs that met none.
pub fn note<'a>(common: &Path, slow: &'a [Run]) -> Vec<&'a Run> {
    if slow.is_empty() {
        return Vec::new();
    }
    let samples = samples(common);
    let mut own = Vec::new();
    // each stall's start and end, what stalled and the runs
    let mut stalls: Vec<(f64, f64, &str, Vec<&Run>)> = Vec::new();
    for r in slow {
        let Some(by) = cause(r, slow, &samples) else {
            own.push(r);
            continue;
        };
        let from = r.at - r.secs;
        match stalls.last_mut().filter(|s| from <= s.1 + JOIN_S) {
            Some(s) => {
                (s.0, s.1) = (s.0.min(from), r.at);
                s.3.push(r);
            }
            None => stalls.push((from, r.at, by, vec![r])),
        }
    }
    let mut text = String::new();
    for (from, to, by, runs) in stalls {
        let hook = |r: &&Run| json!({"at": super::super::stamp(r.at), "cause": r.cause(), "secs": r.secs, "session": r.session, "tree": r.tree});
        let hooks: Vec<Value> = runs.iter().map(hook).collect();
        let sample = worst(&samples, from, to).map(|s| {
            let kept = KEPT.iter().map(|k| ((*k).to_owned(), s.row[*k].clone()));
            Value::Object(kept.collect())
        });
        let line = json!({"utc": super::super::stamp(from), "from": from, "to": to, "by": by, "hooks": hooks, "sample": sample});
        text += &format!("{line}\n");
    }
    if text.is_empty() {
        return own;
    }
    // a record that cannot be written costs the watch nothing
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file(common))
        .and_then(|mut f| f.write_all(text.as_bytes()));
    own
}

// One stall as the record's lines make it: its start and end, what stalled, and its hooks.
type Stall = (f64, f64, String, BTreeSet<String>);

// The stalls under `common`, in order. Lines that touch are one: a stall that two checks saw, or one that a check cut off wrote twice.
fn read(common: &Path) -> Vec<Stall> {
    let text = std::fs::read_to_string(file(common)).unwrap_or_default();
    let one = |line: &str| {
        let v: Value = serde_json::from_str(line).ok()?;
        let hooks = v["hooks"].as_array()?.iter().map(Value::to_string);
        let by = v["by"].as_str()?.to_owned();
        Some((v["from"].as_f64()?, v["to"].as_f64()?, by, hooks.collect()))
    };
    let mut lines: Vec<Stall> = text.lines().filter_map(one).collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Stall> = Vec::new();
    for s in lines {
        match out.last_mut().filter(|o| s.0 <= o.1 + JOIN_S) {
            Some(o) => {
                o.1 = o.1.max(s.1);
                o.3.extend(s.3);
            }
            None => out.push(s),
        }
    }
    out
}

// The stalls of the day and the week to `now`, for the watchdog's report: how many, their minutes, the hooks they slowed and what stalled.
#[must_use]
pub fn tally(common: &Path, now: f64) -> String {
    let all = read(common);
    let of = |days: f64| {
        let new: Vec<&Stall> = all
            .iter()
            .filter(|s| now - s.1 <= days * 86_400.0)
            .collect();
        let mins = new.iter().fold(0.0, |t, s| t + s.1 - s.0) / 60.0;
        let hooks: usize = new.iter().map(|s| s.3.len()).sum();
        let by = |what: &str| new.iter().filter(|s| s.2 == what).count();
        let (disk, memory, other) = (by("disk"), by("memory"), by("not sampled"));
        format!(
            "{} in {days} day(s), {mins:.1} min, {hooks} slow hook run(s), the disk's {disk}, the memory's {memory}, not sampled {other}",
            new.len()
        )
    };
    format!("{}; {} ({FILE} in the lane's directory)", of(1.0), of(7.0))
}
