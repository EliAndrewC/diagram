// THE CORRECTNESS TIER'S REPAIR BUILDER (468 T98; the GM 2026-12-03, of the lane's fix-up builder: "Should that also apply for the
// staging -> develop promotion too?"): where the clone's `lane-dispatch` knob is `runner`, a repair the correctness tier files - a
// change its red snapshot ejected from `staging` (a bisection's or a placed red's, `lane_tier/src/snapshot/red.rs`'s `one`; a red of develop's
// own whose ONE repair this ejection files), a change whose revert cannot be made, a merge that took main found red, a taking of main
// stopped in conflict (468 T150, `snapshot.rs`'s `conflict`; the integrate entries) - is started by the tier's runner itself, as the lane's runner starts a batch's fix-up ([`super`], 468 T87): the very
// command `make builder-next` prints for that entry ([`brief_of`]: `make builder-brief T= F= KIND=fix [CRATE=] REPAIR=r<n>`) run in
// the coordinator's tree ([`super::brief`]), and a headless `claude -p` started in the pool tree its block names, on the block and
// the task ([`prompt`]), its environment marker the snapshot's id and the repair ([`marker`]). Its `owed` line is written MOVED,
// the tree and the brief beside it: no wake. A brief refused or a start failed writes the line unmoved at once, the session's as
// before the knob (a claimed tree named, as [`super::owe`] names it).
//
// THE COORDINATOR IS WOKEN ONLY WHERE THE BUILDER ENDS WITH NOTHING HANDED IN ([`wake`], swept by the tier's own runner after each
// step, `lane_runner/src/runner/check.rs`): the repair's last `owed` line moved, its process gone, the entry still open (`repairs::open`: no done
// line's `repair_of` answers it) - the line written again unmoved, naming the output file, the tree still held and the brief.
// A builder still running counts as the runner's work ([`running`], 468 T99), so the runner never idles out under one it must wake
// for. WHY its own reading: [`super::wake`] reads the lane's batches awaiting a fix-up, and a tier's repair is no batch's.
//
// A LATER EJECTION JOINED TO AN OPEN REPAIR (468 T200, `lane_tier/src/snapshot/red.rs`'s `joinable`) whose builder still runs starts no second
// builder: that builder is RESTARTED on the entry as it now stands (468 T201, [`joined`]) - stopped, and started again in its tree,
// the hold grown to the joined task and the joined change applied there - but where its hand-in runs, whose line the joined one
// rides (moved, its pid, tree, brief and [`AGENT`]), the entry, answered task by task, staying open for the joined task once that
// builder hands in its own - [`wake`] then says so.
//
// NOT STARTED HERE (decisions, the easier route): an ejection ATTACHED to a develop red's repair already filed - that repair's
// builder may be running on a brief that did not name this change, so its line stays the session's, as before; a change the
// tripwire holds (no repair, the round arbiter's); a red the tier cannot eject (no repair, `red/stuck.rs`).

use std::collections::BTreeMap;
use std::path::Path;

use l7r_lane::lane_wake::agent::{self, LOG, MOVED, PID};
use l7r_queue::builder_queue::repairs;
use serde_json::{json, Value};

use super::{send_as, Built, CLAIMED, FIELD};
use crate::dispatch::reap::{answered, ran_out, Sweep, RAN_OUT, REAP};
use crate::dispatch::run::one_path;
use crate::dispatch::{DISPATCH, WOKE};
use crate::log;
use crate::moves;
use crate::tier::TIER;

// The `owed` line's field holding the command that briefs its repair's builder (the one the runner ran).
pub const BRIEF: &str = "brief";
// The `owed` line's field holding the environment marker its builder was started with ([`marker`], 468 T201).
pub const AGENT: &str = "agent";

// The command `make builder-next` prints for repair `repair`'s open entry under `common`; none where it is not open.
#[must_use]
pub fn brief_of(common: &Path, repair: &str) -> Option<String> {
    repairs::open(common)
        .into_iter()
        .find(|r| r.id == repair)
        .map(|r| r.command())
}

// The environment marker of repair `repair`'s builder, snapshot `id`'s: one snapshot may eject (and file) more than one, and the
// marker names its output file too.
#[must_use]
pub fn marker(id: &str, repair: &str) -> String {
    format!("{id}-{repair}")
}

// THE BUILDER'S PROMPT: the `block` `make builder-brief` printed, then the task - repair `repair` of snapshot `id` - and `line`,
// the tier's `owed` line, to mend, cut where it is long ([`super::carried`], 477 T586).
#[must_use]
pub fn prompt(block: &str, (id, repair): (&str, &str), line: &str) -> String {
    format!(
        "{}\nTHE TASK: the correctness tier's repair {repair} (snapshot {id}), started headless by the tier's runner (468 T98): no session reads your final message - your report file is the record, and an end with nothing handed in wakes the coordinator. Mend:\n- {}\n",
        block.trim_end(),
        super::carried(line)
    )
}

// THE TIER'S OWED LINE OF A REPAIR, WRITTEN: `fields` (its `id`, `repair` and `line` among them) as a line of the tier's, its
// builder started by the runner where the knob says so (the line moved, its [`BRIEF`], and the dispatch logged as a move), else
// as it stood, the session's wake; `env` names the programs ([`crate::dispatch::PROGRAM`], [`super::SHELL`]).
//
// # Errors
//
// A line that cannot be written.
pub fn owe(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    fields: &Value,
) -> Result<Option<Built>, String> {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let (id, repair, mut line) = (text("id"), text("repair"), text("line"));
    let proc = Path::new("/proc");
    // 489 T60: one repair, one path - its turn held to its line, and a builder the run list started on it left alone
    let turn = one_path::turn(common, &repair, one_path::WAIT_S);
    if let Some(d) = one_path::at_work(common, proc, &repair) {
        one_path::yielded(&mut v, &d);
        let now = l7r_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &v)?;
        return Ok(None);
    }
    match joined(common, proc, &repair) {
        // 468 T200: a joined repair whose builder hands in starts no second one - its line rides that builder's, waking no session
        Join::Rides(running) => {
            for k in [MOVED, PID, LOG, FIELD, BRIEF, AGENT] {
                if let (Some(x), Some(m)) = (running.get(k), v.as_object_mut()) {
                    m.insert(k.to_owned(), x.clone());
                }
            }
            let now = l7r_gate_core::record::repo::utc_now();
            log::append(common, &now, "owed", &v)?;
            return Ok(None);
        }
        // 468 T201: one at work is stopped, then started again below in its tree on the entry as it now stands
        Join::Restart(running, pids) => {
            super::stop(&pids);
            ended(proc, &running);
            let said = |k: &str| running[k].as_str().unwrap_or_default().to_owned();
            line = format!(
                "{line} - the runner's builder of repair {repair}, briefed before this join, was stopped and restarted in its tree {} on the entry as it now stands (468 T201): the tree's uncommitted edits are its earlier run's work, carried on, not undone; hand in each task on its own, `make builder-done T=<that task>` (468 T202) - each hand-in commits the whole tree, so set the other tasks' changes aside first; the earlier line: {}",
                said(FIELD),
                said("line")
            );
            v["line"] = json!(line);
        }
        Join::Fresh => {}
    }
    let cmd = (!repair.is_empty() && l7r_lane::tiers::runner_dispatches(common))
        .then(|| brief_of(common, &repair))
        .flatten();
    let sent = cmd.as_deref().map_or(Err(None), |c| {
        // 497 T08: its brief under way, the tree it makes ready outside the builder count until this line is written
        if let Some(t) = &turn {
            t.briefs();
        }
        send_as(common, env, &marker(&id, &repair), c, |block| {
            prompt(block, (&id, &repair), &line)
        })
    });
    match (&sent, v.as_object_mut()) {
        (Ok(b), Some(m)) => {
            m.extend(b.fields());
            m.insert(BRIEF.to_owned(), json!(cmd));
            m.insert(AGENT.to_owned(), json!(marker(&id, &repair)));
        }
        // the start failed after the brief claimed its tree (f168, as the lane's): the line names the tree it is to brief into
        (Err(Some((tree, u))), Some(m)) => {
            let (said, claimed) = super::unstarted(&line, tree, u, "repair");
            m.insert("line".to_owned(), json!(said));
            if let Some(c) = claimed {
                m.insert(CLAIMED.to_owned(), json!(c));
            }
        }
        _ => {}
    }
    let built = sent.ok();
    let now = l7r_gate_core::record::repo::utc_now();
    log::append(common, &now, "owed", &v)?;
    if let Some(b) = &built {
        let mv = json!({"move": DISPATCH, "batch": id, "repair": repair, "pid": b.sent.pid, "agent_log": b.sent.log.to_string_lossy(), FIELD: b.tree.to_string_lossy()});
        log::append(common, &now, moves::MOVE, &mv)?;
    }
    Ok(built)
}

// The last `owed` line of each repair of the tier's under `common` whose builder the runner started (moved, its [`FIELD`]).
fn started(common: &Path) -> Vec<Value> {
    let mut last: BTreeMap<String, Value> = BTreeMap::new();
    for l in log::read(common)
        .iter()
        .filter(|l| l["event"] == "owed" && l["tier"] == TIER)
    {
        if let Some(r) = l["repair"].as_str() {
            last.insert(r.to_owned(), l.clone());
        }
    }
    last.into_values()
        .filter(|l| l[MOVED] == true && l[FIELD].is_string())
        .collect()
}

// The last `owed` line of repair `repair` whose builder the runner started and which still lives (`proc`): a later ejection that
// joined it (468 T200) rides it. The builder briefed before the join hands in its own tasks; the entry stays open for the joined
// one, and [`wake`] says so once that builder ends. None where that builder has handed in every task its brief named
// ([`handed_in`], 477 T09): one lingering after its hand-in works on nothing, so a joined ejection riding it would wait on it.
fn live_builder(common: &Path, proc: &Path, repair: &str) -> Option<Value> {
    if repair.is_empty() {
        return None;
    }
    let live = started(common)
        .into_iter()
        .find(|l| l["repair"] == repair && alive(proc, l))?;
    handed_in(common, &live, &repairs::open(common))
        .is_none()
        .then_some(live)
}

// The moment the builder of owed line `l` had handed in every task its brief named, where it has (477 T09): none of its brief's
// `T=` tasks is still among its entry's open tasks (`open`, `repairs::open`) - the entry answered whole, or only a task a later
// ejection joined left open - and a `done` or `moot` line of the pool's log names the repair, the last one's moment the answer
// (0 where it carries none). None for a line naming no repair, an open entry whose tasks its brief names, or an entry no such
// line answers. WHY THE LINE TOO: an entry is read closed by an empty or unreadable `repairs.jsonl` as well, and a `claude -p`
// writes its output file only at its end, so that file's quiet would not hold off the reap of a builder still at work.
fn handed_in(common: &Path, l: &Value, open: &[repairs::Repair]) -> Option<f64> {
    let repair = l["repair"].as_str()?;
    let brief = l[BRIEF].as_str().unwrap_or_default();
    let briefed: Vec<&str> = brief
        .split_whitespace()
        .find_map(|w| w.strip_prefix("T="))
        .map(|t| t.split(',').collect())
        .unwrap_or_default();
    let left = |r: &repairs::Repair| {
        briefed.is_empty() || r.tasks.iter().any(|t| briefed.contains(&t.as_str()))
    };
    if open.iter().any(|r| r.id == repair && left(r)) {
        return None;
    }
    answered(common, repair)
}

// Why a reaped repair builder's work is done (477 T09), its `reap` move's `why`.
pub const HANDED_IN: &str = "its hand-in is in";

// THE REAP OF A REPAIR BUILDER THAT OUTLIVES ITS HAND-IN (477 T09, as `crate::dispatch::reap` reaps the lane's own agents, 477
// T05): each builder the tier's runner started - the moved `owed` lines of the tier's naming a tree, newest first, a pid once (a
// line a joined ejection rode names the same) - that still lives (`proc`) and has [`handed_in`] every task its brief named, ended
// past `grace` after the later of that hand-in and its output's last write by [`Sweep::end`], its moves keyed by its `repair`. WHY
// HERE: its line names no batch of the lane, so the lane's reap never reads it, and its end is read by its repair entry. Swept by
// the lane's runner (`crate::moves`) and the tier's own (`lane_runner/src/runner/check.rs`); the move lines written.
#[must_use]
pub fn reap(common: &Path, now: &str, proc: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = l7r_base::iso::parse(now) else {
        return Vec::new();
    };
    let lane = log::read(common);
    let mut seen = Vec::new();
    let live: Vec<(u32, &Value)> = lane
        .iter()
        .rev()
        .filter(|l| {
            l["event"] == "owed" && l["tier"] == TIER && l[MOVED] == true && l[FIELD].is_string()
        })
        .filter_map(|l| Some((u32::try_from(l[PID].as_u64()?).ok()?, l)))
        .filter(|(pid, _)| {
            let first = !seen.contains(pid);
            seen.push(*pid);
            first
        })
        .filter(|(_, l)| alive(proc, l))
        .collect();
    // the entries read only where a builder lives: one read of the repairs, the pool's log and the lane's
    if live.is_empty() {
        return Vec::new();
    }
    let open = repairs::open(common);
    let reaped: Vec<&Value> = lane
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == REAP)
        .collect();
    let sweep = Sweep {
        common,
        now,
        clock,
        proc,
        grace,
        reaped: &reaped,
    };
    let mut made = Vec::new();
    for (pid, l) in live {
        // 477 T12: a run that ended with nothing handed in, held open by a hook's waiter, is reaped too
        let Some(done) = handed_in(common, l, &open)
            .map(|t| (t, HANDED_IN))
            .or_else(|| ran_out(l).map(|t| (t, RAN_OUT)))
        else {
            continue;
        };
        let (out, repair) = (
            l[LOG].as_str().unwrap_or_default(),
            l["repair"].as_str().unwrap_or_default(),
        );
        made.extend(sweep.end(pid, done, out, ("repair", repair)));
    }
    made
}

// Whether the builder that owed line `l` names still lives ([`agent::lives`], `proc`), by the marker it was started with: its
// [`AGENT`], else (a line before 468 T201) its own snapshot's. WHY: a line a later ejection rode names that builder's pid under its
// own snapshot's id, so read by that id a live builder was taken for an ended one - stranded, and the session woken for it.
fn alive(proc: &Path, l: &Value) -> bool {
    let text = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
    let started = l[AGENT]
        .as_str()
        .map_or_else(|| marker(&text("id"), &text("repair")), str::to_owned);
    agent::lives(proc, l[PID].as_u64().unwrap_or(0), &started)
}

// WHAT BECOMES OF REPAIR `repair`'s RUNNING BUILDER WHEN A LATER EJECTION JOINS IT (468 T201).
#[derive(Debug, Clone, PartialEq)]
enum Join {
    // No builder of the runner's runs: one is started on the entry as it now stands, as for any repair.
    Fresh,
    // Its hand-in runs under it, or the knob is no longer `runner`: the joined line rides its line, no builder stopped - the
    // entry stays open for the joined task once it hands in its own, and [`wake`] says so if no one takes it.
    Rides(Value),
    // It is stopped (these processes, it first) and started again in its tree on the entry as it now stands.
    Restart(Value, Vec<u32>),
}

// [`Join`] for repair `repair` under `common`, `proc` the `/proc` read. WHY A RESTART (468 T201, as the lane's fix-up's 468 T100,
// [`super::appended`]): a `claude -p` takes no second prompt, so the builder briefed before the join learns of it only by a new
// start whose brief names every task the entry now holds - its tree's hold grown to the joined task and the joined change applied
// there (the task crate's `builder_tree/grow.rs`) - where until then the joined task waited for a fresh builder after its hand-in.
// The work lost is its context; its edits stay in the tree. A hand-in under way is never cut (its apply and commit half done).
fn joined(common: &Path, proc: &Path, repair: &str) -> Join {
    let Some(live) = live_builder(common, proc, repair) else {
        return Join::Fresh;
    };
    let pid = live[PID]
        .as_u64()
        .and_then(|p| u32::try_from(p).ok())
        .unwrap_or_default();
    let below = super::descendants(proc, pid);
    if !l7r_lane::tiers::runner_dispatches(common) || super::handing_in(proc, &below) {
        return Join::Rides(live);
    }
    Join::Restart(live, [vec![pid], below].concat())
}

// The stopped builder of `live` (its `owed` line) awaited, at most [`ENDED_MS`]: its restart's brief reads and moves its tree.
fn ended(proc: &Path, live: &Value) {
    for _ in 0..ENDED_MS / 20 {
        if !alive(proc, live) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

// How long a restart waits for the builder it stopped to end, in ms (a GUESS knob: a `claude -p` ends at once on TERM).
const ENDED_MS: u64 = 10_000;

// Whether a repair builder the tier's runner started still runs (468 T99): the runner counts it as work, so it does not idle out
// ([`crate::locks::LANE_IDLE_S`]) while one runs and is there to [`wake`] the coordinator if it ends with nothing handed in.
#[must_use]
pub fn running(common: &Path, proc: &Path) -> bool {
    !at_work(common, proc).is_empty()
}

// The last `owed` line of each repair whose builder the tier's runner started and which still lives (`proc`; 494 T90,
// `crate::dispatch::finished`).
#[must_use]
pub fn at_work(common: &Path, proc: &Path) -> Vec<Value> {
    let mut lines = started(common);
    lines.retain(|l| alive(proc, l));
    lines
}

// The last `owed` line of each repair of the tier's whose builder the runner started (moved, its [`FIELD`]), whose process no
// longer lives ([`agent::lives`], `proc`) and whose entry is still open - nothing handed in.
#[must_use]
pub fn stranded(common: &Path, proc: &Path) -> Vec<Value> {
    let text = |l: &Value, k: &str| l[k].as_str().unwrap_or_default().to_owned();
    let gone: Vec<Value> = started(common)
        .into_iter()
        .filter(|l| !alive(proc, l))
        .collect();
    // the entries read only where a builder is gone: one read of the repairs, the pool's log and the lane's
    if gone.is_empty() {
        return Vec::new();
    }
    let open: Vec<String> = repairs::open(common).into_iter().map(|r| r.id).collect();
    gone.into_iter()
        .filter(|l| open.contains(&text(l, "repair")))
        .collect()
}

// THE WAKE (the module's doc): each [`stranded`] line written again unmoved at `now` under its repair's turn ([`super::claimed`]),
// and a `woke` move logged; the move lines written.
#[must_use]
pub fn wake(common: &Path, now: &str, proc: &Path) -> Vec<Value> {
    let mut made = Vec::new();
    for l in stranded(common, proc) {
        let Some(_turn) = super::claimed(common, &l, &|| stranded(common, proc)) else {
            continue;
        };
        // a stranded line is an `owed` event's, an object
        let mut m = l.as_object().cloned().unwrap_or_default();
        let text = |k: &str| {
            m.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let (out, tree, brief, said) = (text(LOG), text(FIELD), text(BRIEF), text("line"));
        for k in ["utc", "event", MOVED, PID, LOG, FIELD] {
            m.remove(k);
        }
        let woke = format!(
            "lane: the correctness tier's repair builder ended with its repair still open - nothing handed in, or a task a later ejection joined left (468 T200) ({}; its tree {tree}; its brief then: {brief}; make builder-next briefs the entry as it now stands) - {said}",
            crate::dispatch::outputs(&out)
        );
        m.insert("line".to_owned(), json!(woke));
        let mv = json!({"move": WOKE, "batch": m.get("id").cloned().unwrap_or_default(), "repair": m.get("repair").cloned().unwrap_or_default(), "agent_log": out, FIELD: tree});
        let written = log::append(common, now, "owed", &Value::Object(m))
            .and_then(|()| log::append(common, now, moves::MOVE, &mv));
        if written.is_ok() {
            made.extend(log::read(common).last().cloned());
        }
    }
    made
}

#[cfg(test)]
mod tests;
