// CRATES WHOSE TESTS GREW SLOW, from the logs that promotion's runs leave (`karo-lane/attempts/`), so that nothing is run or timed for it. In
// December 2026 one test waited out a real 160 s three times, and its crate took 487 s a run for 9 s before, for four days with nobody told.
//
// A crate is one where the fastest of its whole runs in the look's hours took over [`TIMES`] its median of the week before, and [`FLOOR_S`] or more.
// The fastest, because a slow test is slow in every run and a busy machine is not. What slowed all crates alike is the machine's: each time is
// first divided by the look's load, the median over the crates of what they took against their week. A crate that stays slow becomes its own week's
// median after some days, so the task that mends it is filed at the first looks or not at all.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::BTreeMap;
use std::path::Path;
use std::time::UNIX_EPOCH;

use karo_text::names::lane_dir;
use serde_json::{json, Value};

pub const NAME: &str = "crates-tests-slower";
// The logs of promotion's runs, in the lane's directory (`lane_base`'s `ask::ATTEMPTS`, a crate this one does not stand on).
const LOGS: &str = "attempts";
// The time before the look that a crate is held against, as the task asked.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
const WEEK_S: f64 = 604_800.0;
// PROCESS: GUESS
const TIMES: f64 = 2.0;
// PROCESS: GUESS
const FLOOR_S: f64 = 60.0;
// The runs of the week a crate's median wants, and the crates that a look's load wants.
// PROCESS: GUESS
const RUNS: usize = 10;
// PROCESS: GUESS
const CRATES: usize = 5;
// The crates not past it that a row keeps, the slowest first.
// PROCESS: NONE - how much a page prints
const KEPT: usize = 10;

// A crate's runs: the seconds of those in the look's hours and of those in the week before, and the slowest tests its last slow run named.
#[derive(Default)]
struct Runs {
    now: Vec<f64>,
    week: Vec<f64>,
    slowest: String,
}

// The crate and the seconds of a line that says a crate's whole tests passed; none for any other line, and for a run of some tests alone.
fn whole(line: &str) -> Option<(&str, f64)> {
    let (name, said) = line
        .strip_prefix("rust-checks: test on ")?
        .split_once(": ")?;
    let (_, said) = said.split_once("test result: ok. ")?;
    let (_, secs) = said.split_once("; 0 filtered out; finished in ")?;
    Some((name, secs.trim_end().strip_suffix('s')?.parse().ok()?))
}

fn median(of: &[f64]) -> Option<f64> {
    let mut of = of.to_vec();
    of.sort_by(f64::total_cmp);
    of.get(of.len() / 2).copied()
}

// The runs of each crate, from the logs written in the look's hours and the week before them.
fn runs(common: &Path, (since, now): (f64, f64)) -> BTreeMap<String, Runs> {
    let mut all: BTreeMap<String, Runs> = BTreeMap::new();
    let logs = std::fs::read_dir(lane_dir(common).join(LOGS));
    let at = |f: std::fs::DirEntry| {
        let written = f.metadata().ok()?.modified().ok()?;
        let at = written.duration_since(UNIX_EPOCH).ok()?.as_secs_f64();
        (at >= since - WEEK_S && at < now).then(|| (at, f.path()))
    };
    let mut logs: Vec<_> = logs
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(at)
        .collect();
    logs.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (at, path) in logs {
        let text = std::fs::read(path).unwrap_or_default();
        // the crate whose line came last, which a line of slowest tests is of
        let mut last = None;
        for l in String::from_utf8_lossy(&text).lines() {
            if let Some((name, secs)) = whole(l) {
                let of = all.entry(name.to_owned()).or_default();
                if at < since {
                    &mut of.week
                } else {
                    &mut of.now
                }
                .push(secs);
                last = Some(name.to_owned());
            } else if let Some((_, tests)) = l.split_once("SLOW: its slowest tests: ") {
                if let Some(of) = last.as_ref().and_then(|n| all.get_mut(n)) {
                    tests.clone_into(&mut of.slowest);
                }
            } else if l.starts_with("rust-checks: test on ") {
                last = None;
            }
        }
    }
    all
}

// What promotion's test runs from `since` to `now` took against their week: how many crates are slower, the load, and the crates, those past it
// first. A null where no whole run of a crate was read.
#[must_use]
pub fn read(common: &Path, hours: (f64, f64)) -> Value {
    let all = runs(common, hours);
    if all.values().all(|r| r.now.is_empty()) {
        return Value::Null;
    }
    let both = all.iter().filter_map(|(name, r)| {
        let week = median(&r.week).filter(|_| r.week.len() >= RUNS)?;
        let fastest = r.now.iter().copied().reduce(f64::min)?;
        Some((name, r, fastest, week))
    });
    let both: Vec<_> = both.collect();
    // a crate of a second or less says more of chance than of the machine
    let timed = both.iter().filter(|(_, _, _, week)| *week >= 1.0);
    let ratios: Vec<f64> = timed
        .filter_map(|(_, r, _, week)| Some(median(&r.now)? / week))
        .collect();
    let load = median(&ratios).filter(|_| ratios.len() >= CRATES);
    let load = load.unwrap_or(1.0).max(1.0);
    let is = |fastest: f64, week: f64| fastest / load >= FLOOR_S && fastest / load > TIMES * week;
    let (mut past, mut rest): (Vec<_>, Vec<_>) = both.into_iter().partition(|c| is(c.2, c.3));
    let n = past.len();
    for of in [&mut past, &mut rest] {
        of.sort_by(|a, b| b.2.total_cmp(&a.2));
    }
    let kept = past.into_iter().chain(rest.into_iter().take(KEPT));
    let crates: Vec<Value> = kept
        .map(|(name, r, fastest, week)| json!({"crate": name, "s": fastest, "week_s": week, "runs": r.now.len(), "slowest": r.slowest}))
        .collect();
    json!({"slower": n, "load": load, "crates": crates})
}

// The part of the page on it: each crate's time beside its week's, those past it with their slowest tests.
#[must_use]
pub fn page(tests: &Value) -> String {
    let secs = |v: &Value| v.as_f64().unwrap_or_default();
    let past = tests["slower"].as_u64().unwrap_or_default();
    let mut out = format!(
        "\nThe machine's load, taken out before a crate is judged: {:.2} times its week.\n\n",
        secs(&tests["load"])
    );
    for (n, c) in (0u64..).zip(tests["crates"].as_array().into_iter().flatten()) {
        let name = c["crate"].as_str().unwrap_or_default();
        out += &format!(
            "- {name}: {:.1} s, the fastest of {} runs; {:.1} s at the median of its week",
            secs(&c["s"]),
            c["runs"],
            secs(&c["week_s"])
        );
        if n < past {
            out += &match c["slowest"].as_str().unwrap_or_default() {
                "" => format!(". SLOWER; its tests by time: make test-times CRATE={name}"),
                tests => format!(". SLOWER; its slowest tests: {tests}"),
            };
        }
        out.push('\n');
    }
    out
}
