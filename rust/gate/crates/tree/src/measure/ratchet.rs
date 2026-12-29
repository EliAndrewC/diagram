// PROCESS: TARGET_TIME_RATCHETED
//
// Runtime ratchets: a target that gets slower fails, instead of getting slower quietly. The table is `rust/gate/crates/tree/ratchets.json`, one
// row for each target. Four properties matter:
//
// - A ceiling stated in the table (`hard_ceiling`) is the bar whatever the baseline, so a baseline moved up never raises it. A row that
//   also gives `hard_at_or_below` waits for its baseline to come down to that; until then, and where no ceiling is stated, the ceiling
//   is derived from the baseline ([`derive_ceiling`]).
// - The baseline is pinned, not rolling, and moves only with a written reason.
// - What is compared, this run or the median of recent green runs, differs by target and by how many runs there are.
// - A new target is a row, not a mechanism.
//
// A run at or over a stated ceiling is first corrected for a busy host, where the row allows it (`calibration_s`): a fixed calculation,
// the loop, is timed on several threads at once and compared with the time it took when the row was pinned ([`slowdown`]).

use std::path::Path;
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde_json::Value;

use super::reply;

const USAGE_LOG_TOOL: &str = "ratchet"; // the name its runs are recorded under in the usage log (`usage_log`)
const TABLE: &str = "rust/gate/crates/tree/ratchets.json";
// PROCESS: TARGET_TIME_RATCHETED.quick_net_of_load
// A slowdown under the least, 2.43, of seven runs of one unchanged `make quick` that came to 3.7 to 36 s net, two of them over the ceiling
// (S1435). Two runs of feature 440 were still put right at 2.74 and 3.00, so the number is a cautious one.
const TRUSTED_SLOWDOWN: f64 = 2.24;
#[cfg(not(test))]
const CALIBRATION_N: u64 = 300_000_000;
#[cfg(test)]
const CALIBRATION_N: u64 = 1000;

// One row of the table.
#[derive(Clone, Debug, Default)]
pub struct Ratchet {
    pub baseline: i64,
    pub reason: String,
    pub hard_ceiling: Option<i64>,
    pub hard_at_or_below: Option<i64>,
    pub compare: String,
    pub armed: bool,
    pub calibration_s: Option<f64>,
    pub calibration_reason: String,
    pub min_runs: i64,
}

fn row(v: &Value) -> Ratchet {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    Ratchet {
        baseline: v["baseline"].as_i64().unwrap_or(0),
        reason: text("reason"),
        hard_ceiling: v["hard_ceiling"].as_i64(),
        hard_at_or_below: v["hard_at_or_below"].as_i64(),
        compare: text("compare"),
        armed: v["armed"].as_bool().unwrap_or(true),
        calibration_s: v["calibration_s"].as_f64(),
        calibration_reason: text("calibration_reason"),
        min_runs: v["min_runs"].as_i64().unwrap_or(5),
    }
}

// PROCESS: TARGET_TIME_RATCHETED.target_is_a_row
// The row for `target`, if the table holds one.
pub fn find(root: &Path, target: &str) -> Option<Ratchet> {
    let data: Value = serde_json::from_str(
        &std::fs::read_to_string(karo_text::settings_dir::at(root, TABLE)).ok()?,
    )
    .ok()?;
    data.get(target).map(row)
}

// PROCESS: TARGET_TIME_RATCHETED.ceiling_derived
// The ceiling derived from a baseline, for a target with no stated ceiling in force.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "Python's int(baseline * 1.3) of a small count of seconds"
)]
#[must_use]
pub fn derive_ceiling(baseline: i64) -> i64 {
    (baseline + 4).max((baseline as f64 * 1.3) as i64)
}

// PROCESS: TARGET_TIME_RATCHETED.quick_on_the_run
// PROCESS: TARGET_TIME_RATCHETED.done_on_the_median
// The ceiling in force, and what is compared against it: a stated ceiling is held against the run itself, from the start or, where the
// row gives `hard_at_or_below`, once the baseline is at or below it.
#[must_use]
pub fn ceiling_for(r: &Ratchet) -> (i64, String) {
    if let Some(ceiling) = r.hard_ceiling {
        if r.hard_at_or_below.is_none_or(|at| r.baseline <= at) {
            return (ceiling, "run".to_owned());
        }
    }
    (derive_ceiling(r.baseline), r.compare.clone())
}

fn spin(n: u64) -> f64 {
    let began = Instant::now();
    let mut s: u64 = 0;
    for i in 0..n {
        s = s.wrapping_add(std::hint::black_box(i).wrapping_mul(i));
    }
    std::hint::black_box(s);
    began.elapsed().as_secs_f64()
}

// The slowest of `workers` loops run at once.
fn round_of(workers: usize, n: u64) -> f64 {
    std::thread::scope(|s| {
        let running: Vec<_> = (0..workers).map(|_| s.spawn(move || spin(n))).collect();
        running
            .into_iter()
            .map(|t| t.join().unwrap_or(0.0))
            .fold(0.0, f64::max)
    })
}

// The best of `rounds` rounds' slowest loop.
pub fn best_round(workers: usize, rounds: usize, run: &dyn Fn(usize) -> f64) -> f64 {
    (0..rounds)
        .map(|_| run(workers))
        .fold(f64::INFINITY, f64::min)
}

// PROCESS: TARGET_TIME_RATCHETED.quick_net_of_load
// How much slower the host runs the loop now than when its time was pinned; never below 1, so that a run is never held to a tighter bar than
// the stated one.
pub fn slowdown(r: &Ratchet, workers: usize, rounds: usize, run: &dyn Fn(usize) -> f64) -> f64 {
    r.calibration_s.map_or(1.0, |pinned| {
        (best_round(workers, rounds, run) / pinned).max(1.0)
    })
}

// To the nearest integer, a tie to the even one.
#[expect(clippy::cast_possible_truncation, reason = "seconds, far inside i64")]
#[must_use]
pub fn round_even(x: f64) -> i64 {
    let down = x.floor();
    let diff = x - down;
    let up = (diff - 0.5).abs() < f64::EPSILON && (down as i64) % 2 != 0 || diff > 0.5;
    (if up { down + 1.0 } else { down }) as i64
}

// What a verdict is asked about.
#[derive(Clone, Copy, Default)]
pub struct Asked<'a> {
    pub seconds: Option<i64>,
    pub median: Option<i64>,
    pub scope: Option<&'a str>,
    pub runs: Option<i64>,
}

// PROCESS: TARGET_TIME_RATCHETED.slower_fails
// PROCESS: TARGET_TIME_RATCHETED.baseline_pinned
// The message of a run over its ceiling: what, against what, and the only way the baseline moves.
fn over(
    target: &str,
    r: &Ratchet,
    (measured, raw, slow): (i64, i64, f64),
    ceiling: i64,
    mode: &str,
) -> String {
    let net = if measured == raw {
        String::new()
    } else {
        format!(" ({raw}s raw, net of the host's {slow:.2}x slowdown)")
    };
    let what = if mode == "run" {
        "this run"
    } else {
        "the median of recent green runs"
    };
    let base = r.baseline;
    format!(
        "\n\x1b[1m{target} is at {measured}s{net}, at or over its {ceiling}s ceiling.\x1b[0m\nMeasured on {what}, against a pinned baseline of {base}s.\nSTOP and find out what got slower - that is the point of this failing rather than you\nnoticing in three days' time. `make audit` shows the history; `make test-times CRATE=<dir>`\ntimes a crate's tests one by one.\nIf the new time is legitimate and permanent, move the pinned baseline in rust/gate/crates/tree/ratchets.json\nWITH a written reason - that is the only way it ever moves (feature 171, FR-003/FR-010).\n"
    )
}

// (ok, message): a target with no row, an unarmed row or nothing measured is silent.
#[expect(
    clippy::cast_precision_loss,
    reason = "seconds, far inside f64's exact range"
)]
#[must_use]
pub fn verdict(target: &str, r: Option<&Ratchet>, a: Asked<'_>, slow: f64) -> (bool, String) {
    let Some(r) = r.filter(|r| r.armed) else {
        return (true, String::new());
    };
    let (ceiling, mut mode) = ceiling_for(r);
    // PROCESS: TARGET_TIME_RATCHETED.few_runs_on_the_run
    if a.runs.is_some_and(|n| n < r.min_runs) {
        // the baselines are measured at reference scope: a full run does more work, and the median it is asked with holds its own time
        if a.scope != Some("reference") {
            return (true, String::new());
        }
        "run".clone_into(&mut mode); // judge THIS run: never "pass for lack of evidence"
    }
    let Some(raw) = (if mode == "run" { a.seconds } else { a.median }) else {
        return (true, String::new());
    };
    let measured = if slow > 1.0 && mode == "run" {
        round_even(raw as f64 / slow)
    } else {
        raw
    };
    if measured >= ceiling && mode == "run" && slow > TRUSTED_SLOWDOWN {
        return (true, format!("{target}: {raw}s raw, not judged: the host is slowed {slow:.2}x, and the correction for that is trusted up to {TRUSTED_SLOWDOWN}x"));
    }
    if measured >= ceiling {
        return (
            false,
            over(target, r, (measured, raw, slow), ceiling, &mode),
        );
    }
    if r.calibration_s.is_none() || mode != "run" {
        return (true, String::new());
    }
    let says = if raw >= ceiling {
        format!("{target}: {raw}s raw, {measured}s net of the host's {slow:.2}x slowdown - under its {ceiling}s ceiling")
    } else {
        format!("{target}: {raw}s, under its {ceiling}s ceiling (the host's slowdown not measured: asked only at the ceiling)")
    };
    (true, says)
}

fn digits(words: &[String], at: usize) -> Option<i64> {
    words
        .get(at)
        .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()))
        .and_then(|w| w.parse().ok())
}

// PROCESS: TARGET_TIME_RATCHETED.quick_on_the_run
// Whether a launcher built one of the project's programs under `dir` from the second `since` on. It gives a program the time its build
// began, and the notes it keeps beside one all have an extension.
fn built_since(dir: &Path, since: u64) -> bool {
    let from = UNIX_EPOCH + Duration::from_secs(since);
    ["tool", "cheap"]
        .iter()
        .filter_map(|kind| std::fs::read_dir(dir.join(kind)).ok())
        .flatten()
        .flatten()
        .filter(|f| f.path().extension().is_none())
        .filter_map(|f| f.metadata().ok())
        .any(|m| m.is_file() && m.modified().is_ok_and(|at| at >= from))
}

fn workers_of(setting: Option<String>) -> usize {
    setting.and_then(|w| w.parse().ok()).unwrap_or(6)
}

// `karo-gate measure ratchet <target> <seconds> [median] [scope] [runs] | <target> <seconds> --built <dir> <epoch> | --calibrate [workers]`.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> crate::Reply {
    let workers = workers_of(std::env::var("XDIST_WORKERS").ok());
    decide(args, root, workers, &|w| round_of(w, CALIBRATION_N))
}

fn decide(
    args: &[String],
    root: &Path,
    workers: usize,
    run: &dyn Fn(usize) -> f64,
) -> crate::Reply {
    if args.first().is_some_and(|a| a == "--calibrate") {
        return reply(
            format!(
                "{:.3}\n",
                best_round(
                    digits(args, 1)
                        .and_then(|n| usize::try_from(n).ok())
                        .unwrap_or(workers),
                    5,
                    run
                )
            ),
            String::new(),
            0,
        );
    }
    let target = args.first().map_or("", String::as_str);
    let mut args = args;
    if let Some(at) = args.iter().position(|a| a == "--built") {
        let since = args.get(at + 2).and_then(|s| s.parse().ok());
        if since.is_some_and(|s| built_since(Path::new(&args[at + 1]), s)) {
            let says = format!("{target}: not judged, as this run built a tool\n");
            return reply(says, String::new(), 0);
        }
        args = &args[..at];
    }
    let a = Asked {
        seconds: digits(args, 1),
        median: digits(args, 2),
        scope: args.get(3).map(String::as_str).filter(|s| !s.is_empty()),
        runs: digits(args, 4),
    };
    let r = find(root, target);
    // PROCESS: TARGET_TIME_RATCHETED.quick_net_of_load
    // the loop runs only for a run at or over the stated ceiling, so that it costs a run under it nothing
    let slow = match (&r, a.seconds) {
        (Some(row), Some(s))
            if row.calibration_s.is_some() && s >= row.hard_ceiling.unwrap_or(i64::MAX) =>
        {
            slowdown(row, workers, 5, run)
        }
        _ => 1.0,
    };
    let (ok, message) = verdict(target, r.as_ref(), a, slow);
    let outcome = match ok {
        true if message.contains("not judged") => "unjudged",
        true => "passed",
        false => "refused",
    };
    crate::stamp::record_for(root, USAGE_LOG_TOOL, outcome);
    if !ok {
        return reply(String::new(), message + "\n", 1);
    }
    reply(
        if message.is_empty() {
            message
        } else {
            message + "\n"
        },
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
