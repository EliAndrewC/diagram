// The lane's stalls that the watchdog can see. The lane's own lines tell of them too late or to no one: while the runners live, a
// quiet wait holds the heartbeat's line back, and it reaches the session only at a prompt. So the watch looks in the lane's
// records for:
//
// - The tier red ([`TIER_RED`]): a `run` of the correctness tier ended red, and for [`TIER_RED_S`] since then `develop` has taken
//   no snapshot (a `moved` line), no change has been ejected and no repair filed (an `owed` line naming a `change` or a
//   `repair`). A red that a later snapshot superseded no longer stands. One that an open task or a recorded ruling of the round
//   arbiter names is being dealt with, and is not said ([`placed`]).
// - A hand-in waited ([`HAND_IN`]): the oldest hand-in waiting on the lane and not yet on `develop` was handed in [`HAND_IN_S`]
//   ago or more.
// - The queue unmoved ([`QUEUED`]): hand-ins wait, no batch is open, and the lane's work has been kept from `develop` for
//   [`QUEUED_S`] by the heartbeat's own reading (`heartbeat::stall_in`). That reading's line is said whole, and beside it what
//   the lane waits on: the tier red, the open repairs, a handout that the memory refused within [`MEMORY_S`].
//
// Each is said once and then hourly. Its key is its clock's start and the number of times [`AGAIN_S`] has passed since its bound
// ([`period`]), so a wake line of the watchdog's log with that kind and key keeps it quiet until the next hour ([`said`]).

use std::path::Path;

use l7r_lane::lane_log::HandIn;
use serde_json::{json, Value};

use super::Finding;

// GUESS knob (`LANE_WATCHDOG_TIER_RED_S`): how long the correctness tier may stand red with nothing ejected and no repair filed.
// Twenty minutes is meant to outlast the bisection and the eject of an ordinary red snapshot; in the one case looked at, its
// repair was filed 6 minutes after the red.
// PROCESS: COORDINATOR_KEPT_AWAKE.lane_stall_said
pub const TIER_RED_S: f64 = 20.0 * 60.0;
pub const TIER_RED_KNOB: &str = "LANE_WATCHDOG_TIER_RED_S";
// GUESS knob (`LANE_WATCHDOG_HAND_IN_S`): how long a hand-in may wait on the lane.
// PROCESS: COORDINATOR_KEPT_AWAKE.lane_stall_said
pub const HAND_IN_S: f64 = 60.0 * 60.0;
pub const HAND_IN_KNOB: &str = "LANE_WATCHDOG_HAND_IN_S";
// GUESS knob (`LANE_WATCHDOG_QUEUED_S`): how long the lane's work may wait to reach `develop` with hand-ins queued and no batch
// open. It is half the heartbeat's hour.
// PROCESS: COORDINATOR_KEPT_AWAKE.lane_stall_said
pub const QUEUED_S: f64 = 30.0 * 60.0;
pub const QUEUED_KNOB: &str = "LANE_WATCHDOG_QUEUED_S";
// GUESS knob (`LANE_WATCHDOG_AGAIN_S`): the period at which a standing stall is said again.
// PROCESS: COORDINATOR_KEPT_AWAKE.lane_stall_said
pub const AGAIN_S: f64 = 60.0 * 60.0;
pub const AGAIN_KNOB: &str = "LANE_WATCHDOG_AGAIN_S";
// GUESS: how recent a handout's refusal for memory (`memory-refused` in the pool's log) must be to be named as what the queue
// waits on. The run list tries a handout again every minute, so ten minutes is several tries.
// PROCESS: GUESS
pub const MEMORY_S: f64 = 10.0 * 60.0;

// The findings' kinds in the watchdog's log.
pub const TIER_RED: &str = "tier-red";
pub const HAND_IN: &str = "hand-in-waited";
pub const QUEUED: &str = "queued-unmoved";

// The bounds, each its knob's value or its default.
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
    // The hand-ins waiting on the lane that `develop` does not hold yet.
    pub waiting: Vec<HandIn>,
    pub batch_open: bool,
    // The heartbeat's stall at [`Bounds::queued_s`]: its line and its clock's start in seconds.
    pub unmoved: Option<(String, f64)>,
    // The open repairs' ids.
    pub repairs: Vec<String>,
    // The texts that can place the tier's red ([`placed::placings`]), read only while a red stands.
    pub placed: Vec<String>,
    // A handout that the memory refused within [`MEMORY_S`], in a few words.
    pub memory: Option<String>,
}

// A red the tier stands in: since when (seconds), its snapshot and the attempt file that holds its output.
#[derive(Debug, Clone, PartialEq)]
pub struct Red {
    pub since: f64,
    pub id: String,
    pub attempt: String,
}

// The tier's red that stands at the end of `tier`: the first red `run` since the last line that settles one, which is a `moved`,
// an eject, a repair filed or a snapshot of another id, since that one has superseded it. None where none stands. A red run whose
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

// How many times a stall whose clock started at `since` has come round at `now`: none before `bound` has passed, then 0, and one
// more each `again`. An `again` of 0 or less never comes round.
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
pub(super) fn key(since: f64, n: u64) -> String {
    format!("{}#{n}", super::stamp(since))
}

// Minutes between `since` and `now`, whole.
fn minutes(since: f64, now: f64) -> f64 {
    ((now - since) / 60.0).floor()
}

// Each stall of `lane` that stands at `now` past its bound and that `log`, the watchdog's log, has not said this period, in the
// order of the module's comment.
#[must_use]
// PROCESS: COORDINATOR_KEPT_AWAKE.watchdog_idle_wake, COORDINATOR_KEPT_AWAKE.lane_stall_said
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

// The lane's records under `common` at `now`, with `queued_s` the bound at which the heartbeat's stall is read.
#[must_use]
pub fn read(common: &Path, now: f64, queued_s: f64) -> Lane {
    use l7r_lane::lane_wake::heartbeat;
    let r = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    // the tier's lines from its last move of `develop` on, which settles any red before it ([`tier_red`])
    let mut tier = Vec::new();
    crate::log::each(&crate::log::path(common), &["\"check\""], &mut |l| {
        if l["event"] == "moved" {
            tier.clear();
        }
        tier.extend(Some(l).filter(|l| l["tier"] == crate::tier::TIER));
    });
    let waiting = r
        .waiting()
        .iter()
        .filter(|h| !r.on_develop(&h.commit))
        .cloned()
        .collect();
    let unmoved = heartbeat::stall_in(&r, now, queued_s).map(|s| (s.line(), s.quiet.since));
    let pool = crate::log::pool_holding(common, &["\"memory-refused\""]);
    let placed = if tier_red(&tier).is_some() {
        placed::placings(&l7r_base::layout::Layout::from_common(common).coordinator())
    } else {
        Vec::new()
    };
    Lane {
        tier,
        waiting,
        // with validation off an open batch is parked and hides no queue; the heartbeat's line names the switch
        // PROCESS: VALIDATION_STOPS_APART.no_stall_said
        batch_open: !l7r_lane::validation::off(common)
            && r.batches().iter().any(l7r_lane::lane_log::Batch::open),
        unmoved,
        repairs: l7r_queue::builder_queue::repairs::open_read(&r)
            .iter()
            .map(|x| x.id.clone())
            .collect(),
        placed,
        memory: memory(&pool, now),
    }
}

pub mod placed;

#[cfg(test)]
mod tests;
