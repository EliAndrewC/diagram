// WHAT A BATCH'S LINES SAY (494 T35): the names the runner writes on them and the counts the landed line and the status segment both
// read, moved down from `runner/run/` and `segment.rs`.

use serde_json::{json, Value};

// A snapshot batch's `batch` line's `mode`.
pub const MODE: &str = "snapshot";

// The batch line's field of the review-only changes (the module's doc, step 1).
pub const REVIEW_ONLY: &str = "review_only";

// The `owed` line's field that names the bundle of a review the batch waits for: the one [`log::BatchState::Reviewing`] reads.
pub const FIELD: &str = l7r_lane::lane_log::REVIEW_FIELD;

// The `owed` line's field that names the fix-up whose check the batch waits for (464 T28).
pub const FIXUP: &str = "fixup";

// The `beside` line's event: the gate run while a review or a fix-up check is owed (464 T66).
pub const BESIDE: &str = "beside";

// The `run` line's field naming the attempt `n` of the gate beside the review that run took in place of a gate of its own (468
// T215): its red read off it ([`gated`]), or `make land` on its green stamp, the push checks alone ([`land_or_beside`]).
pub const TOOK: &str = "took";

// The field of the runner's own `owed` line that says it stopped with its batch open (461 T15), so no death line follows it.
pub const STOPPED: &str = "stopped";

// The `move` line the runner parks its batch by on an error, where `run-dispatch` is `runner` (499 T39, `lane_runner/src/runner/
// parked.rs`; a `move` of the lane's log, `lane_dispatch/src/moves.rs`, so no new event is owed `data-model.md`).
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

// Whether the newest runner of `lines` (its newest `start` with no batch) has its batch parked (499 T88): `make lane-wait` reads a
// parked batch as it reads the switch `validation`'s park, its silence by design - the runner lives on, dispatching builders.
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

// The gate runs of a batch's lines `own` (468 T214): each `beside` and each `run` (a prefix's too, a halving's own gate) but a
// run that took the gate beside it; and that `beside`'s `done` while no line has read it yet - the batch's last `beside`, not
// dropped, of the attempt after the last `run` (`n`, as `review::standing` holds it), with no `run`, `carry`, `again`, `flaky` run
// again or `fixed` (the head moved) after it. A `run` line written since 468 T215 took that gate only where it names it in `took`
// ([`since_t215`], 470 T138). WHY: a landing after a gate beside its review gates nothing again - lane-211
// (2026-12-05) gated twice and read `gate run #4`, its first landing `review::gated` reading beside 1's output, its second
// `make land` on beside 2's stamp, the push checks alone.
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

// The landing of 468 T215 itself (lane-217's `landed` line): every `run` line the runner wrote after it names the gate beside it
// that it took in `took` ([`TOOK`]), and one that names none gated its own tree.
const T215_LANDED: &str = "2026-12-05T21:58:10Z";

// Whether the `run` line `x` was written since 468 T215 landed (470 T138, the tier review's finding f266): read by its own `took`,
// not inferred. WHY: the snapshot road rebuilds the lane's tree on a moved main and writes no line saying so, so a landing that
// gated afresh after an unread `beside` read as taking it - the landed line and the segment counted 1 run where 2 ran. A line with
// no time is read as an older one.
fn since_t215(x: &Value) -> bool {
    x["utc"].as_str().is_some_and(|t| t > T215_LANDED)
}

// THE `landed` LINE of batch `id` (its `lines`, from its `batch` line on) ended with `landed`: every change its `eject` lines name
// listed as ejected, its runs ([`counted`]) and its minutes ([`batch_minutes`]: its `run` and `beside` lines') - with that count
// of ejected, those minutes and those runs. The one form [`ended_batch`] and `make lane-end` (`crate::end`, 464 T44) both write,
// so every reader of the lane's log reads either ended.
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

// THE BATCH'S MINUTES (470 T137): the sum of its `run` lines' and its `beside` lines' minutes, to a tenth - every gate it ran, as
// [`counted`] counts its runs. WHY: lane-214 (2026-12-05) gated 9.9 and 3.4 minutes beside its review and its fix-up check, then
// landed by a 1.4-minute `run` on the second's stamp, and its landed line read `1.4 minutes`, the `run` lines alone.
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

// The batch's runs (470 T132): every gate run its `lines` hold as the status segment counts them ([`gate_runs`]:
// each `beside` and each `run` but a landing's on a gate beside it), and each attempt of the runner's own count `runs` (its `run`
// lines' and its own steps') that no `run` line holds yet. WHY: lane-214 (2026-12-05) gated beside its review and again beside its
// fix-up's check, then landed on that gate's stamp, and its landed line read `1 run(s)`, the `run` lines alone.
#[must_use]
pub fn counted(lines: &[Value], runs: usize) -> usize {
    let logged = lines.iter().filter(|x| x["event"] == "run").count();
    gate_runs(lines).0 + runs.saturating_sub(logged)
}

#[cfg(test)]
mod tests;
