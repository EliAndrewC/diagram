// THE STALLS THE WATCHDOG CAN SEE (477 T617): on 2026-12-16 the correctness tier stood red from about 11:00Z to 13:00Z (check-2899,
// check-2900, `hooks-changed`) with nothing ejected and no repair filed, 8 to 12 hand-ins waiting, and the session learned of it
// only when the GM asked: the runners lived, so the quiet wait (477 T446) held the heartbeat's line, and the heartbeat's line itself
// (464 T160) reaches the session at a prompt, never as a wake. So the watch finds, from the lane's own records, each of:
//
// - THE TIER RED ([`TIER_RED`]): a `run` of the correctness tier ended red and, since, no `moved` line of the tier (develop took a
//   snapshot) and no `owed` line of the tier naming a `change` (an eject) or a `repair` (one filed), for [`TIER_RED_S`]; a red a
//   later snapshot superseded, or one an open task or a recorded ruling of the round arbiter names, is placed and not said
//   (501 T07, [`placed`]);
// - A HAND-IN WAITED ([`HAND_IN`]): the oldest hand-in waiting on the lane (`l7r_lane::lane_wake::Reading::waiting`, not on
//   `develop` - 477 T744: work need only reach it, `origin/main` before) handed in [`HAND_IN_S`] ago or more;
// - THE QUEUE UNMOVED ([`QUEUED`], the GM 2026-12-16 ~13:1xZ: "will that detect things like 'validation: 13 queued' with nothing
//   happening?"): hand-ins waiting, no batch open, and the lane's work kept from `develop` [`QUEUED_S`] by the heartbeat's own
//   reading (`heartbeat::stall_in`; 477 T744, `origin/main` unmoved before) - its line said whole, with what the lane waits on
//   beside it: the tier red, the open repairs, a handout the memory refused within [`MEMORY_S`].
//
// A held tree with no process past ten minutes is `super::orphan`'s finding. Each is said ONCE, THEN HOURLY: keyed by its clock's
// start and the count of [`AGAIN_S`] since its bound passed ([`period`]), so a wake line of the watchdog's log holding that kind and
// key keeps it quiet until the next hour ([`said`]). Each line names the next command. The session's idle is asked of them as of
// every finding (`super::watch`).

use std::path::Path;

use l7r_lane::lane_log::HandIn;
use serde_json::{json, Value};

use super::Finding;

// GUESS knob (`LANE_WATCHDOG_TIER_RED_S`, 477 T617): how long the correctness tier may stand red with nothing ejected and no repair
// filed. Twenty minutes, as the task line asks: a red snapshot's bisection and eject ran well inside it on 2026-12-16 (check-2897
// red at 10:57:21Z, its repair r570 filed 11:03:42Z).
// PROCESS: GUESS
pub const TIER_RED_S: f64 = 20.0 * 60.0;
// The knob's variable.
pub const TIER_RED_KNOB: &str = "LANE_WATCHDOG_TIER_RED_S";
// GUESS knob (`LANE_WATCHDOG_HAND_IN_S`, 477 T617): how long a hand-in may wait on the lane. An hour, as the task line asks.
// PROCESS: GUESS
pub const HAND_IN_S: f64 = 60.0 * 60.0;
// The knob's variable.
pub const HAND_IN_KNOB: &str = "LANE_WATCHDOG_HAND_IN_S";
// GUESS knob (`LANE_WATCHDOG_QUEUED_S`, 477 T617): how long the lane's work may wait to reach `develop` (477 T744; `origin/main`
// unmoved before) with hand-ins queued and no batch open.
// Thirty minutes, as the task line asks - half the heartbeat's hour.
// PROCESS: GUESS
pub const QUEUED_S: f64 = 30.0 * 60.0;
// The knob's variable.
pub const QUEUED_KNOB: &str = "LANE_WATCHDOG_QUEUED_S";
// GUESS knob (`LANE_WATCHDOG_AGAIN_S`, 477 T617): the period a standing stall is said again. An hour, as the task line asks.
// PROCESS: GUESS
pub const AGAIN_S: f64 = 60.0 * 60.0;
// The knob's variable.
pub const AGAIN_KNOB: &str = "LANE_WATCHDOG_AGAIN_S";
// GUESS: how recent a handout's memory refusal (the pool log's `memory-refused`) must be to be named as what the queue waits on -
// ten minutes, a few of the run list's minute retries (477 T450).
// PROCESS: GUESS
pub const MEMORY_S: f64 = 10.0 * 60.0;

// The findings' kinds, in the watchdog's log.
pub const TIER_RED: &str = "tier-red";
pub const HAND_IN: &str = "hand-in-waited";
pub const QUEUED: &str = "queued-unmoved";

// The bounds, each its knob's or its default.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub tier_red_s: f64,
    pub hand_in_s: f64,
    pub queued_s: f64,
    pub again_s: f64,
}

impl Bounds {
    // The bounds from `env`, a knob that is no number the error.
    //
    // # Errors
    // A knob that is no number.
    pub fn of(env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let knob = |k, d| crate::locks::knob(env, k, d);
        Ok(Self {
            tier_red_s: knob(TIER_RED_KNOB, TIER_RED_S)?,
            hand_in_s: knob(HAND_IN_KNOB, HAND_IN_S)?,
            queued_s: knob(QUEUED_KNOB, QUEUED_S)?,
            again_s: knob(AGAIN_KNOB, AGAIN_S)?,
        })
    }
}

// What the lane's records say, read once a check.
#[derive(Debug, Clone, Default)]
pub struct Lane {
    // The correctness tier's lines of the lane's log, in order.
    pub tier: Vec<Value>,
    // The hand-ins waiting on the lane, not on `develop` (477 T744).
    pub waiting: Vec<HandIn>,
    pub batch_open: bool,
    // The heartbeat's stall at [`Bounds::queued_s`]: its line and its clock's start (seconds).
    pub unmoved: Option<(String, f64)>,
    // The open repairs' ids.
    pub repairs: Vec<String>,
    // What can place the tier's red (501 T07, [`placed::placings`]): read only while a red stands.
    pub placed: Vec<String>,
    // A handout the memory refused within [`MEMORY_S`], said in a few words.
    pub memory: Option<String>,
}

// A red the tier has stood in: since when (seconds), the snapshot and its output.
#[derive(Debug, Clone, PartialEq)]
pub struct Red {
    pub since: f64,
    pub id: String,
    pub attempt: String,
}

// The tier's red standing at the end of `tier`: the first red `run` since the last `moved`, eject, repair filed or snapshot of
// another id (501 T07: check-3480, taken at 12:42Z on 2026-12-21, superseded check-3479's red); none where none stands. A line whose
// `utc` does not parse is passed over.
#[must_use]
pub fn tier_red(tier: &[Value]) -> Option<Red> {
    let mut red: Option<Red> = None;
    for l in tier {
        let settles = l["event"] == "moved"
            || (l["event"] == "owed" && (l["repair"].is_string() || l["change"].is_string()))
            || (l["event"] == "snapshot"
                && red
                    .as_ref()
                    .is_some_and(|r| l["id"].as_str() != Some(r.id.as_str())));
        if settles {
            red = None;
            continue;
        }
        let ran_red = l["event"] == "run"
            && (l["code"].as_i64().is_some_and(|c| c != 0)
                || l["red"].as_array().is_some_and(|r| !r.is_empty()));
        if !ran_red || red.is_some() {
            continue;
        }
        red = l["utc"]
            .as_str()
            .and_then(l7r_base::iso::parse)
            .map(|since| Red {
                since,
                id: l["id"].as_str().unwrap_or("?").to_owned(),
                attempt: l["attempt"].as_str().unwrap_or("?").to_owned(),
            });
    }
    red
}

// The repeat's count at `now` of a stall whose clock started at `since`: none before `bound` has passed, then 0, and one more each
// `again` (a period of 0 or less counts none).
#[must_use]
pub fn period(since: f64, now: f64, bound: f64, again: f64) -> Option<u64> {
    let past = now - since - bound;
    if past < 0.0 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a non-negative count of hours"
    )]
    let n = if again > 0.0 {
        (past / again).floor() as u64
    } else {
        0
    };
    Some(n)
}

// Whether a wake line of the watchdog's log `log` said a finding of `kind` keyed `key`.
#[must_use]
pub fn said(log: &[Value], kind: &str, key: &str) -> bool {
    log.iter()
        .filter(|l| l["event"] == "wake")
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .any(|f| f["kind"] == kind && f["evidence"]["key"] == key)
}

// The key of a stall whose clock started at `since`, in its `n`th period.
fn key(since: f64, n: u64) -> String {
    format!("{}#{n}", super::stamp(since))
}

// Minutes between `since` and `now`, whole.
fn minutes(since: f64, now: f64) -> f64 {
    ((now - since) / 60.0).floor()
}

// Each stall of `lane` standing at `now` past its bound and not said this period by `log` (the watchdog's log), in the order of
// the module's doc.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn stalls(lane: &Lane, log: &[Value], now: f64, b: &Bounds) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut fresh = |kind: &'static str, since: f64, bound: f64, line: String, more: Value| {
        let Some(n) = period(since, now, bound, b.again_s) else {
            return;
        };
        let k = key(since, n);
        if said(log, kind, &k) {
            return;
        }
        let mut evidence = json!({"key": k, "since": super::stamp(since)});
        for (f, v) in more.as_object().into_iter().flatten() {
            evidence[f] = v.clone();
        }
        out.push(Finding {
            kind,
            line,
            evidence,
        });
    };
    let red = tier_red(&lane.tier);
    if let Some(r) = red
        .as_ref()
        .filter(|r| placed::by(&lane.placed, &r.id).is_none())
    {
        let text = format!(
            "watchdog: the correctness tier has stood red {:.0} minutes (since {}, {}) with no change ejected and no repair filed - \
             make lane shows its state and {} its red; place it and file its repair (make task-add F=<feature> TITLE=\"<the red>\"), \
             or ask the round arbiter (make arbiter-ask)",
            minutes(r.since, now),
            super::stamp(r.since),
            r.id,
            r.attempt
        );
        fresh(
            TIER_RED,
            r.since,
            b.tier_red_s,
            text,
            json!({"snapshot": r.id}),
        );
    }
    let oldest = lane
        .waiting
        .iter()
        .filter_map(|h| Some((l7r_base::iso::parse(&h.at)?, h)))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((at, h)) = oldest {
        let short = h.commit.get(..10).unwrap_or(&h.commit);
        let text = format!(
            "watchdog: {} hand-in(s) wait on the lane, the oldest {} {} ({short}) handed in {:.0} minutes ago - make lane shows what \
             holds them",
            lane.waiting.len(),
            h.feature,
            h.tasks.join(","),
            minutes(at, now)
        );
        fresh(HAND_IN, at, b.hand_in_s, text, json!({"commit": h.commit}));
    }
    let queued = !lane.waiting.is_empty() && !lane.batch_open;
    if let Some((stall, since)) = lane.unmoved.as_ref().filter(|_| queued) {
        let mut on: Vec<String> = Vec::new();
        on.extend(red.as_ref().map(|r| {
            format!(
                "the correctness tier red since {} ({})",
                super::stamp(r.since),
                r.id
            )
        }));
        if !lane.repairs.is_empty() {
            on.push(format!("open repair(s) {}", lane.repairs.join(", ")));
        }
        on.extend(lane.memory.clone());
        if on.is_empty() {
            on.push("nothing the watchdog can name".to_owned());
        }
        let text = format!(
            "watchdog: validation has {} hand-in(s) queued and no batch open, and it waits on: {} - make lane shows its state:\n{stall}",
            lane.waiting.len(),
            on.join("; ")
        );
        fresh(
            QUEUED,
            *since,
            0.0,
            text,
            json!({"queued": lane.waiting.len()}),
        );
    }
    out
}

// The newest `memory-refused` line of the pool's log `pool` within [`MEMORY_S`] of `now`, said in a few words.
#[must_use]
pub fn memory(pool: &[Value], now: f64) -> Option<String> {
    let gib = |v: &Value| {
        v.as_f64().map_or_else(
            || "?".to_owned(),
            |b| format!("{:.1}", b / f64::from(1u32 << 30)),
        )
    };
    pool.iter()
        .rev()
        .filter(|l| l["event"] == "memory-refused")
        .find_map(|l| {
            let at = l7r_base::iso::parse(l["utc"].as_str()?)?;
            (now - at < MEMORY_S).then(|| {
                let m = &l["mem_use"];
                format!(
                    "memory: a handout ({}) refused at {} GiB in use against its line of {} GiB at {}",
                    l["detail"].as_str().unwrap_or("?"),
                    gib(&m["used"]),
                    gib(&m["line"]),
                    super::stamp(at)
                )
            })
        })
}

// The lane's records under `common` at `now`, the queue's ceiling `queued_s`: the tier's lines, the hand-ins waiting, whether a
// batch is open, the heartbeat's stall at that ceiling, the open repairs and a recent memory refusal.
#[must_use]
pub fn read(common: &Path, now: f64, queued_s: f64) -> Lane {
    use l7r_lane::lane_wake::heartbeat;
    let r = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let tier = crate::tier::lines(common);
    let waiting = r
        .waiting()
        .iter()
        .filter(|h| !r.on_develop(&h.commit))
        .cloned()
        .collect();
    let unmoved = heartbeat::stall_in(&r, now, queued_s).map(|s| (s.line(), s.quiet.since));
    let pool = crate::log::pool(common);
    let placed = if tier_red(&tier).is_some() {
        placed::placings(&l7r_base::layout::Layout::from_common(common).coordinator())
    } else {
        Vec::new()
    };
    Lane {
        tier,
        waiting,
        // 489 T08: a batch parked under validation off hides no queue - the heartbeat's stall names the switch
        batch_open: !l7r_lane::validation::off(common)
            && r.batches().iter().any(l7r_lane::lane_log::Batch::open),
        unmoved,
        repairs: l7r_queue::builder_queue::repairs::open(common)
            .into_iter()
            .map(|x| x.id)
            .collect(),
        placed,
        memory: memory(&pool, now),
    }
}

pub mod placed;

#[cfg(test)]
mod tests;
