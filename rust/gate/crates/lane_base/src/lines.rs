// What a batch's lines say: the names the runner writes on them, and the counts that the landed line and the status segment both
// read.

use serde_json::{json, Value};

// A snapshot batch's `batch` line's `mode`.
pub const MODE: &str = "snapshot";

// The batch line's field that lists commits the batch's review reads though they are none of its hand-ins: the integrate
// repairs', and, in a batch of `develop`'s own commits alone, each that touches engine code.
pub const REVIEW_ONLY: &str = "review_only";

// The `owed` line's field that names the bundle of a review the batch waits for: the one `log::BatchState::Reviewing` is read
// from.
pub const FIELD: &str = karo_lane::lane_log::REVIEW_FIELD;

// The `owed` line's field that names the fix-up whose check the batch waits for.
pub const FIXUP: &str = "fixup";

// The `beside` line's event: a gate run while a review or a fix-up check is still owed.
pub const BESIDE: &str = "beside";

// The `run` line's field that names the attempt whose gate beside the review this run took in place of a gate of its own: its red
// read off that gate, or, that gate green, `make land` run on its stamp with the push checks alone.
pub const TOOK: &str = "took";

// The field of the runner's own `owed` line that says it stopped with its batch open, so that no line of its death follows.
pub const STOPPED: &str = "stopped";

// The `move` line by which the runner parks its batch on an error, where `run-dispatch` is `runner`: the runner lives on and goes
// on dispatching builders.
pub const PARKED: &str = "parked";

// The `move` line a parked batch is taken up again by.
pub const UNPARKED: &str = "unparked";

// Whether the runner of `pid` has a batch parked in `lines`: its newest [`PARKED`] line after its newest `start` with no
// [`UNPARKED`] after it.
#[must_use]
pub fn parked_in(lines: &[Value], pid: u32) -> bool {
    lines
        .iter()
        .rev()
        .filter(|l| l["pid"] == pid && l["batch"].is_null())
        .find(|l| l["event"] == "start" || [PARKED, UNPARKED].iter().any(|m| l["move"] == *m))
        .is_some_and(|l| l["move"] == PARKED)
}

// Whether the newest runner of `lines` (its newest `start` with no batch) has its batch parked. `make lane-wait` asks it because
// a parked batch is silent on purpose.
#[must_use]
pub fn runner_parked(lines: &[Value]) -> bool {
    lines
        .iter()
        .rev()
        .find(|l| l["event"] == "start" && l["batch"].is_null())
        .and_then(|l| l["pid"].as_u64())
        .and_then(|p| u32::try_from(p).ok())
        .is_some_and(|pid| parked_in(lines, pid))
}

// The lane log's event of a change asked ejected by hand.
pub const EVENT: &str = "eject-asked";

// The gate runs a batch's lines `own` hold, and the exit of a gate beside its review that no run has read yet.
//
// A landing after a gate beside its review gates nothing again, so counting every line would count one gate twice. Counted are
// each `beside` and each `run` (a prefix's or a halving's too), but not a run that took the gate beside it. A `run` line written
// since the log began to say so took that gate only where it names it in `took` ([`since_t215`]); an older one, unless it is a
// prefix's, is taken to have where an unread `beside` stands before it.
//
// The unread gate is the batch's last `beside` where it was not dropped, is of the attempt after the last `run`, and has after it
// no `run`, `carry`, `again`, `flaky` with the set run again, or `fixed` (the head moved).
#[must_use]
pub fn gate_runs(own: &[Value]) -> (usize, Option<i64>) {
    let (mut ran, mut runs, mut unread) = (0, 0, None);
    for x in own {
        match x["event"].as_str().unwrap_or_default() {
            "carry" | "again" | "fixed" => unread = None,
            "flaky" if x["again"] == true => unread = None,
            "beside" => {
                ran += 1;
                unread = (x["dropped"] != true && x["n"] == runs + 1)
                    .then(|| x["done"].as_i64().unwrap_or(-1));
            }
            "run" => {
                let beside = unread.take().is_some();
                let took = if since_t215(x) {
                    x.get(TOOK).is_some()
                } else {
                    beside && !x["prefix"].is_string()
                };
                ran += usize::from(!took);
                runs += 1;
            }
            _ => {}
        }
    }
    (ran, unread)
}

// When the lane began to name, in a `run` line's `took` ([`TOOK`]), the gate beside it that the run took. A line since then that
// names none gated its own tree.
const T215_LANDED: &str = "2026-12-05T21:58:10Z";

// Whether the `run` line `x` is new enough to be read by its own `took`. Inferring it from the lines before is wrong where the
// lane's tree was rebuilt on a moved main, which no line says: that landing gated afresh and would be counted as having taken the
// gate beside it. A line with no time is read as an older one.
fn since_t215(x: &Value) -> bool {
    x["utc"].as_str().is_some_and(|t| t > T215_LANDED)
}

// The `landed` line of batch `id`, whose `lines` run from its `batch` line on, ended with `landed`: every change its `eject`
// lines name listed as ejected, its runs ([`counted`]) and its minutes ([`batch_minutes`]). Returned with the number ejected, the
// minutes and the runs. The runner's own end of a batch and `make lane-end` both write this one form, so a reader of the log need
// not know which of them ended it.
#[must_use]
pub fn landed_line(
    lines: &[Value],
    id: &str,
    landed: &[String],
    runs: usize,
) -> (Value, usize, f64, usize) {
    let runs = counted(lines, runs);
    let ejected: Vec<String> = lines
        .iter()
        .filter(|x| x["event"] == "eject")
        .filter_map(|x| x["change"].as_str().map(str::to_owned))
        .collect();
    let minutes = batch_minutes(lines);
    let n = ejected.len();
    (
        json!({"batch": id, "landed": landed, "ejected": ejected, "runs": runs, "minutes": minutes}),
        n,
        minutes,
        runs,
    )
}

// The batch's minutes, to a tenth: its `run` lines' and its `beside` lines'. The `run` lines alone would leave out a gate beside
// a review, which can be the longer one, and would disagree with the runs [`counted`] counts.
#[must_use]
pub fn batch_minutes(lines: &[Value]) -> f64 {
    let minutes: f64 = lines
        .iter()
        .filter(|x| x["event"] == "run" || x["event"] == "beside")
        .filter_map(|x| x["minutes"].as_f64())
        // a fold from 0.0: an empty `sum` is -0.0, which prints `-0 minutes`
        .fold(0.0, |a, m| a + m);
    (minutes * 10.0).round() / 10.0
}

// The batch's runs: every gate run its `lines` hold, as [`gate_runs`] counts them, and each attempt of the runner's own count
// `runs` that no `run` line holds yet.
#[must_use]
pub fn counted(lines: &[Value], runs: usize) -> usize {
    let logged = lines.iter().filter(|x| x["event"] == "run").count();
    gate_runs(lines).0 + runs.saturating_sub(logged)
}

#[cfg(test)]
mod tests;
