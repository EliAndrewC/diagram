// The repairs that no builder takes up. The lane's own heartbeat (`karo_lane::lane_wake::heartbeat`) says that work waits too long to
// reach `develop`, and nothing else tells of a repair left alone. So `make lane-wait` also looks for one ([`unheld`]) and writes an
// `owed` line, which ends the wait and which the prompt hook (`clone-sync-hooks`) shows like any other.
//
// It names each open repair entry that has stood [`UNHELD_S`] or more. Either no pool tree holds it and the lane's runner does not own
// it, said with why `make builder-next` passes it over (or `ready` where it does not), or its tree is held with no builder in it, said
// with the tree. The clock is the stall's ([`Open::since`]), not the filing's, and it is said once a stall, because one set aside on
// purpose would otherwise wake the session again and again. Under a recorded lane hold its line wakes no one, so it is said again once
// [`UNHELD_S`] has passed since the hold ended ([`Rest`]), which leaves the runner time to act first there too.
//
// It is asked only where nothing is stranded, so that a line naming a dead runner comes first. Promotion with nothing in test is the
// watchdog's to say (`crate::watchdog::idle`), and no second alarm for it belongs here.

use std::path::Path;

use karo_lane::lane_wake::INFO;
use serde_json::{json, Value};

use crate::log;

// GUESS knob (`LANE_REPAIR_UNHELD_S`): how long an open repair may stand with no builder at work on it before the wait says so. Over
// 193 repairs measured, the first brief or the end came a median 1.3 minutes after the filing, and 21 waited this long or more. The
// runner briefs a held tree with no builder again 5 minutes after its last brief (`handout::idle::stopped::GRACE_S`), so this leaves
// it time to act first.
// PROCESS: `COORDINATOR_KEPT_AWAKE.unheld_repair_said`
pub const UNHELD_S: f64 = 15.0 * 60.0;
pub const UNHELD_KNOB: &str = "LANE_REPAIR_UNHELD_S";
// GUESS: the least seconds between two askings of the open repairs ([`Watch::unheld`]), which read two logs and call git. A
// repair waits its [`UNHELD_S`] anyway, so a minute more is nothing. The heartbeat is asked no more often than this either
// (`crate::wake::step`).
// PROCESS: GUESS
pub const ASK_S: f64 = 60.0;
// What an unheld repair `make builder-next` would offer is said to wait on.
pub const READY: &str = "ready: no builder briefed for it";
// The `why` of the unheld repairs' `owed` line, whose `repairs` tell the wait which repairs have been said.
pub const UNHELD: &str = "unheld";

// What the wait asks for these wakes, handed in so a test drives them.
#[derive(Clone, Copy)]
pub struct Watch<'a> {
    // [`UNHELD_S`], or its knob.
    pub unheld_s: f64,
    // The open repair entries no builder works and the lane's runner does not own ([`unheld_of`]).
    pub unheld: &'a dyn Fn() -> Vec<Open>,
}

// A line's `utc` as epoch seconds.
fn at(l: &Value) -> Option<f64> {
    karo_os::iso::parse(l["utc"].as_str()?)
}

// An open repair no builder works.
#[derive(Debug, Clone, PartialEq)]
pub struct Open {
    pub id: String,
    // Why it is not held, or the tree that holds it with no builder in it.
    pub why: String,
    // The last sign of a builder on it, epoch seconds ([`last_sign`]); none where it never had one.
    pub since: Option<f64>,
}

// How a recorded lane hold bears on the repairs: whether one holds promotion now, and when one last did, in epoch seconds.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rest {
    pub on: bool,
    pub last: Option<f64>,
}

// The file, in the lane's directory, that keeps when [`step`] last saw a lane hold hold promotion: its epoch seconds.
const RESTED: &str = "repairs-rested";

impl Rest {
    // How it stands under `common` at `now`, kept there while a hold is on. A write that fails is passed over: a repair is then said
    // too soon after the hold, never missed.
    fn at(common: &Path, now: f64) -> Self {
        let on = super::stopped(common);
        if on {
            let _ = std::fs::write(common.join(log::DIR).join(RESTED), now.to_string());
        }
        let last = rested(common);
        Self { on, last }
    }
}

// When a lane hold under `common` last held promotion, as [`step`] saw it (epoch seconds); none where none was seen.
pub(crate) fn rested(common: &Path) -> Option<f64> {
    let kept = std::fs::read_to_string(common.join(log::DIR).join(RESTED)).ok()?;
    kept.trim().parse().ok()
}

// The fields of the unheld repairs' `owed` line at `now`, where one is owed. It names each of `open` whose stall began `bound`
// seconds or more ago and that no [`UNHELD`] line of `lane` has named since. A stall begins at the repair's first entry in
// `entries` (`repairs.jsonl`), or at the last sign of a builder on it where that is later. An entry whose filing time does not
// parse is not said, and a line with no time counts as said. A line marked [`INFO`] told no one, so it counts only while the hold of
// `rest` is on, and once that is over a stall is said only `bound` seconds after it.
#[must_use]
pub fn unheld(
    entries: &[Value],
    open: &[Open],
    lane: &[Value],
    now: f64,
    bound: f64,
    rest: Rest,
) -> Option<Value> {
    let rested = rest.last.filter(|_| !rest.on).unwrap_or(f64::MIN);
    let said = |id: &str, began: f64| {
        lane.iter().any(|l| {
            l["event"] == "owed"
                && l["why"] == UNHELD
                && (rest.on || l[INFO] != true)
                && at(l).is_none_or(|t| t >= began)
                && l["repairs"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|r| r == id))
        })
    };
    let due: Vec<(&Open, f64)> = open
        .iter()
        .filter_map(|o| {
            let filed = entries
                .iter()
                .find(|e| e["repair"] == o.id.as_str())
                .and_then(at)?;
            let began = o.since.map_or(filed, |s| s.max(filed));
            (now - began.max(rested) >= bound && !said(&o.id, began)).then_some((o, now - began))
        })
        .collect();
    if due.is_empty() {
        return None;
    }
    let named: Vec<String> = due
        .iter()
        .map(|(o, age)| format!("{} ({:.0} minutes; {})", o.id, age / 60.0, o.why))
        .collect();
    let said_line = format!(
        "lane: {} repair(s) owed with no builder at work on them past {:.0} minutes: {} - make builder-next names what can be handed out, make lane lists the lane's repairs (477 T104)",
        due.len(),
        bound / 60.0,
        named.join(", ")
    );
    let ids: Vec<&str> = due.iter().map(|(o, _)| o.id.as_str()).collect();
    Some(json!({"why": UNHELD, "repairs": ids, "line": said_line}))
}

// Whether the correctness tier's runner holds its lock under `common`.
pub fn tier_alive_of(common: &Path) -> impl Fn() -> bool + '_ {
    move || karo_lane_facts::runner::lock_held(common, karo_lane::lane_wake::CHECK_LOCK)
}

// The open repair entries under `common` that no builder works and the lane's runner does not own, each with the last sign of a
// builder on it: those no tree holds (`repairs::offer` over the pool's held trees, `ready` where `make builder-next` would offer
// it), and those whose tree is held with no builder in it ([`empty`]). One the runner owns is among them only where promotion left its
// builder's start to the thread beside its step and none has come since ([`unstarted`]).
pub fn unheld_of(common: &Path) -> impl Fn() -> Vec<Open> + '_ {
    use karo_queue::builder_queue::repairs::{offer, RUNNER_DUE, RUNNER_OWNS};
    move || {
        let held: Vec<_> = karo_text::builder_pool::read(common)
            .into_iter()
            .filter(|t| !t.free())
            .collect();
        let o = offer(common, &held);
        // both lists go through one chain, so that a test with either kind of entry runs every closure
        let ready = o.ready.into_iter().map(|r| (r, READY.to_owned()));
        let (in_flight, mut out): (Vec<_>, Vec<_>) = ready
            .chain(o.passed)
            .filter(|(_, w)| w != RUNNER_DUE)
            .map(|(r, w)| (r.id, w))
            .partition(|(_, w)| w.starts_with("in flight"));
        if !in_flight.is_empty() {
            out.extend(empty(common, &in_flight));
        }
        if out.is_empty() {
            return Vec::new();
        }
        let of: Vec<String> = out
            .iter()
            .flat_map(|(id, _)| [format!("\"{id}\""), format!("(repair {id})")])
            .collect();
        let of: Vec<&str> = of.iter().map(String::as_str).collect();
        let lane = log::holding(&log::path(common), &of);
        let pool = log::pool_holding(common, &SIGNS);
        let now = karo_os::iso::parse(&karo_gate_core::record::repo::utc_now()).unwrap_or_default();
        out.into_iter()
            .filter_map(|(id, why)| {
                if why != RUNNER_OWNS {
                    return Some((id, why));
                }
                unstarted(&lane, &id, now).then(|| (id, UNSTARTED.to_owned()))
            })
            .map(|(id, why)| Open {
                since: last_sign(&pool, &lane, &id),
                id,
                why,
            })
            .collect()
    }
}

// What a repair left to the thread beside promotion's step is said to wait on, where that thread has not started its builder.
// PROCESS: `COORDINATOR_KEPT_AWAKE.unheld_repair_said`
const UNSTARTED: &str =
    "promotion's runner left its builder's start to a thread beside its step, and none has started";

// Whether repair `id`'s last `owed` line in `lane` is one left to that thread (`tier::STARTING`) more than [`UNHELD_S`] before `now`: its
// brief hangs, or no runner lives to make it. A brief at work takes a minute, and took 10 at the longest.
fn unstarted(lane: &[Value], id: &str, now: f64) -> bool {
    let own = |l: &&Value| l["event"] == "owed" && l["repair"] == id;
    lane.iter().rfind(own).is_some_and(|l| {
        let since = at(l).unwrap_or(now);
        l[crate::dispatch::builder::tier::STARTING] == true && now - since > UNHELD_S
    })
}

// The repairs of `held` whose tree has no builder in it, each with its tree and how its builder ended. One whose end the runner has
// not read is among them, since a runner killed meanwhile, or out of memory's room, never reads it.
fn empty(common: &Path, held: &[(String, String)]) -> Vec<(String, String)> {
    use karo_queue::handout::idle::stopped::{standing, Stopped};
    let id = |s: &Stopped| s.brief["repair"].as_str().unwrap_or_default().to_owned();
    standing(common, &crate::real::proc(), std::time::SystemTime::now())
        .into_iter()
        .filter(|s| held.iter().any(|(h, _)| *h == id(s)))
        .map(|s| {
            let ended = s.ended.as_ref().map_or_else(
                || "it died or never started".to_owned(),
                |at| format!("it ended {at}"),
            );
            let tree = s.tree.tree.display();
            let why = format!("{tree} holds it with no builder in it - {ended}");
            (id(&s), why)
        })
        .collect()
}

// The pool log's events a sign is read from ([`last_sign`]), as its lines quote them.
const SIGNS: [&str; 4] = [
    "\"brief\"",
    "\"builder-ended\"",
    "\"release\"",
    "\"hand-release\"",
];

// The last sign of a builder on repair `id`, epoch seconds: its last `brief` line in the pool's log `pool`, the end or the release
// that followed in that brief's tree, the last move the runner logged on it in `lane`, or the last write of the output such a move
// names, which is a builder's end that no one has read. A refused brief is no sign: the runner writes one a minute, which would hold
// the clock back for good.
fn last_sign(pool: &[Value], lane: &[Value], id: &str) -> Option<f64> {
    let mut tree = &Value::Null;
    let mut last = None;
    for l in pool {
        let event = l["event"].as_str().unwrap_or_default();
        if event == "brief" && l["repair"] == id {
            tree = &l["tree"];
            last = at(l).or(last);
        } else if !tree.is_null() && l["tree"] == *tree {
            if event == "brief" {
                tree = &Value::Null;
            } else if ["builder-ended", "release", "hand-release"].contains(&event) {
                last = at(l).or(last);
            }
        }
    }
    let of_task = format!("(repair {id})");
    let moves = lane
        .iter()
        .filter(|l| l["event"] == crate::moves::MOVE && l["move"] != crate::dispatch::run::REFUSED)
        .filter(|l| l["repair"] == id || l["task"].as_str().is_some_and(|t| t.ends_with(&of_task)))
        .flat_map(|l| {
            let out = l["agent_log"].as_str();
            [at(l), out.and_then(crate::dispatch::reap::written)]
        })
        .flatten();
    moves.chain(last).reduce(f64::max)
}

// The repair entries of `repairs.jsonl` under `common`.
fn entries(common: &Path) -> Vec<Value> {
    log::lines_of(&common.join(log::DIR).join(crate::repairs::FILE))
}

// One poll's step of the wait: writes the unheld repairs' `owed` line, asked only once [`ASK_S`] has passed since `asked`, and moves
// `asked` when it asks. Whether it wrote one.
//
// # Errors
//
// The line that could not be written.
// PROCESS: `COORDINATOR_KEPT_AWAKE.unheld_repair_said`
pub fn step(
    common: &Path,
    p: &Watch,
    full: &[Value],
    now: f64,
    asked: &mut f64,
) -> Result<bool, String> {
    if now - *asked < ASK_S {
        return Ok(false);
    }
    *asked = now;
    let (rest, open) = (Rest::at(common, now), (p.unheld)());
    let Some(mut fields) = unheld(&entries(common), &open, full, now, p.unheld_s, rest) else {
        return Ok(false);
    };
    // under a recorded lane hold the lane rests by choice: the line is kept but wakes no one
    if rest.on {
        fields[INFO] = json!(true);
    }
    log::append(
        common,
        &karo_gate_core::record::repo::utc_now(),
        "owed",
        &fields,
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests;
