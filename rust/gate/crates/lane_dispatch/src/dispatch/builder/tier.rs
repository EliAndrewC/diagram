// The correctness tier's repair builder. Where the clone's `lane-dispatch` knob is `runner`, the tier's runner itself starts the
// builder of a repair the tier files, as the lane's runner starts a batch's fix-up ([`super`]). Such a repair is one of these:
//
// - a change its red snapshot ejected from `staging`, by a bisection or a placed red (`one` in `lane_tier/src/snapshot/red.rs`),
//   or a red of develop's own whose one repair this ejection files;
// - a change whose revert cannot be made;
// - a merge that took main, found red, or a taking of main stopped in conflict (`conflict` in `snapshot.rs`).
//
// The command `make builder-next` prints for that entry ([`brief_of`]) is run in the coordinator's tree ([`super::brief`]), and a
// headless `claude -p` is started in the pool tree its block names, on the block and the task ([`prompt`]), its environment
// marker the snapshot's id and the repair ([`marker`]). Its `owed` line is written moved, the tree and the brief beside it, which
// wakes no one. A brief refused or a start failed writes the line unmoved at once, for the session to act on (a claimed tree
// named, as [`super::owe`] names it).
//
// The coordinator is woken only where the builder ends with nothing handed in ([`wake`], swept by the tier's own runner after
// each step, `lane_runner/src/runner/check.rs`, and by the lane's, `crate::moves::ended`, since the tier's may have idled out):
// the repair's last `owed` line is moved, its process is gone and the entry is still open (`repairs::open`: no done line's
// `repair_of` answers it). The line is then written again unmoved, naming the output file, the tree still held and the brief. A
// builder still running counts as the runner's work ([`running`]), so the runner never idles out under one it must wake for. This
// reading is separate from [`super::wake`] because that one reads the lane's batches awaiting a fix-up, and a repair of the
// tier's belongs to no batch.
//
// A light builder that gave its repair back to the Rust builders, by its report's step or its turned-back hand-in, wakes no one: the
// repair's builder is started again at once, in a Rust tree ([`to_rust`], swept just before [`wake`]).
//
// A later ejection may join an open repair (`joinable` in `lane_tier/src/snapshot/red.rs`) whose builder still runs. That starts
// no second builder: the one at work is stopped and started again in its tree on the entry as it now stands ([`joined`]), the
// hold grown to the joined task and the joined change applied there. Where its hand-in is running it is left alone, and the
// joined line rides its line (moved, its pid, tree, brief and [`AGENT`]). The entry is answered task by task, so it stays open
// for the joined task once that builder hands in its own, and [`wake`] then says so.
//
// Memory is asked before a repair's builder is started, as before any other's (`crate::dispatch::run::room`). With no room the line
// is written moved, saying why, with no tree and its words as they stood under [`HELD`]: the runner still owns the repair, so no
// session is woken and no pick offers it. The handouts' sweep briefs it once there is room, ahead of any new pick ([`unheld`]). A
// builder restarted for a joined ejection asks none, since it takes the place of the one just stopped.
//
// PROMOTION STARTS NO BUILDER IN ITS OWN STEP. A brief takes a median of 35 s and once took 10 minutes to be refused (check-3728),
// with every change behind it waiting. So while promotion's runner has its thread for repairs beside its step
// (`crate::dispatch::run::beside`, [`Beside`]), [`owe`] only writes the line, moved and marked [`STARTING`] under the same [`HELD`] words, and
// that thread's next sweep ([`unheld`], every poll) briefs the repair as `owe` would have: a fresh one, or one a later ejection joined. The line
// outlives a runner that is stopped or killed before the brief, and the next runner's first sweep takes it up. Anywhere else, where no
// thread would take it up, `owe` briefs the repair itself.
//
// A repair of a task whose own run-list builder is still at work starts no second one: that builder is told of it ([`told`]), and takes it
// up in its tree.
//
// DECISION: three lines start no builder here. An ejection attached to a develop red's repair already filed stays the session's,
// since that repair's builder may be running on a brief that did not name this change. A change the tripwire holds has no repair;
// it is the round arbiter's. A red the tier cannot eject has none either (`red/stuck.rs`).

mod told;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use karo_lane::lane_wake::agent::{LOG, MOVED, PID};
use karo_lane_facts::agent;
use karo_queue::builder_queue::repairs;
use serde_json::{json, Value};

use super::{send_as, Built, CLAIMED, FIELD};
use crate::dispatch::reap::{answered, ran_out, Sweep, RAN_OUT, REAP};
use crate::dispatch::run::{self, one_path};
use crate::dispatch::{effort, model, DISPATCH, WOKE};
use crate::log;
use crate::moves;
use crate::tier::TIER;

// The `owed` line's field holding the command that briefs its repair's builder (the one the runner ran).
pub const BRIEF: &str = "brief";
// The `owed` line's field holding the environment marker its builder was started with ([`marker`]).
pub const AGENT: &str = "agent";

// The command `make builder-next` prints for repair `repair`'s open entry under `common`; none where it is not open.
#[must_use]
pub fn brief_of(common: &Path, repair: &str) -> Option<String> {
    repairs::open(common)
        .into_iter()
        .find(|r| r.id == repair)
        .map(|r| r.command())
}

// The field of an `owed` line whose repair waits for memory: the line's words as they stood before the wait was said.
pub const HELD: &str = "held_line";
// The further field of such a line whose repair waits only for the thread beside promotion's step (the module's comment).
pub const STARTING: &str = "starting";

// The git directories whose promotion's runner has a thread for its repairs now, in this process.
static BESIDE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

// While it lives, a thread of this process sweeps the repairs of its git directory ([`unheld`]), so that [`owe`] leaves them to it.
#[derive(Debug)]
pub struct Beside(PathBuf);

impl Beside {
    #[must_use]
    pub fn of(common: &Path) -> Self {
        beside().push(common.to_owned());
        Self(common.to_owned())
    }
}

impl Drop for Beside {
    fn drop(&mut self) {
        let mut all = beside();
        if let Some(i) = all.iter().position(|p| *p == self.0) {
            all.swap_remove(i);
        }
    }
}

// The list is whole after a panic elsewhere: each change of it is one push or one removal.
fn beside() -> std::sync::MutexGuard<'static, Vec<PathBuf>> {
    BESIDE.lock().unwrap_or_else(PoisonError::into_inner)
}

// The environment marker of repair `repair`'s builder, snapshot `id`'s: one snapshot may eject (and file) more than one, and the
// marker names its output file too.
#[must_use]
pub fn marker(id: &str, repair: &str) -> String {
    format!("{id}-{repair}")
}

// The builder's prompt: the `block` `make builder-brief` printed, then the task - repair `repair` of snapshot `id` - and `line`,
// the tier's `owed` line, to mend, cut where it is long ([`super::carried`]).
#[must_use]
pub fn prompt(block: &str, (id, repair): (&str, &str), line: &str) -> String {
    format!(
        "{}\nTHE TASK: the correctness tier's repair {repair} (snapshot {id}), started headless by the tier's runner (468 T98): no session reads your final message - your report file is the record, and an end with nothing handed in wakes the coordinator. Mend:\n- {}\n",
        block.trim_end(),
        super::carried(line)
    )
}

// Writes the tier's `owed` line of a repair: `fields` (its `id`, `repair` and `line` among them) as a line of the tier's. Where
// the knob says so its builder is started by the runner (the line moved, with its [`BRIEF`], and the dispatch logged as a move);
// else the line stands as it is and wakes the session. `env` names the programs ([`crate::dispatch::PROGRAM`], [`super::SHELL`]).
//
// # Errors
//
// A line that cannot be written.
pub fn owe(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    fields: &Value,
) -> Result<Option<Built>, String> {
    // one repair is dispatched by one path: its turn is held until its line is written, and a builder the run list started on it
    // is left alone
    let repair = fields["repair"].as_str().unwrap_or_default();
    let turn = one_path::turn(common, repair, one_path::WAIT_S);
    // left to the thread beside only under the turn: a brief of the same repair under way there would else write its line after this one
    // and hide it
    if turn.is_some()
        && beside().iter().any(|p| p == common)
        && dispatched(common, repair).is_some()
    {
        return leave(common, fields).map(|()| None);
    }
    owe_in(common, env, fields, turn.as_ref())
}

// The brief of `repair` where the runner is the one to run it; none where the session dispatches, or the entry is not open.
fn dispatched(common: &Path, repair: &str) -> Option<String> {
    (!repair.is_empty() && karo_lane::tiers::runner_dispatches(common))
        .then(|| brief_of(common, repair))
        .flatten()
}

// The `owed` line of `fields` left to the thread beside promotion's step ([`STARTING`]). Where an earlier line of its repair still waits
// there, its words ride this one's, since only the last line of a repair is briefed.
fn leave(common: &Path, fields: &Value) -> Result<(), String> {
    let mut v = of_tier(fields);
    let mut line = v["line"].as_str().unwrap_or_default().to_owned();
    let waits = last_owed(common)
        .into_iter()
        .find(|l| l["repair"] == v["repair"] && l[HELD].is_string());
    if let Some(l) = waits {
        let earlier = l[HELD].as_str().unwrap_or_default();
        line = format!("{line}; the earlier line: {earlier}");
    }
    v[HELD] = json!(line);
    v[STARTING] = json!(true);
    v[MOVED] = json!(true);
    v["line"] = json!(format!(
        "{line} - the runner starts its builder beside promotion's step"
    ));
    let now = karo_gate_core::record::repo::utc_now();
    log::append(common, &now, "owed", &v)
}

// `fields` as a line of the tier's.
fn of_tier(fields: &Value) -> Value {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    v
}

// [`owe`] under the repair's `turn`, none where another path held it past its wait.
fn owe_in(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    fields: &Value,
    turn: Option<&one_path::Turn>,
) -> Result<Option<Built>, String> {
    let mut v = of_tier(fields);
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let (id, repair, mut line) = (text("id"), text("repair"), text("line"));
    let proc = &crate::dispatch::proc();
    if let Some(d) = one_path::at_work(common, proc, &repair) {
        one_path::yielded(&mut v, &d);
        let now = karo_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &v)?;
        return Ok(None);
    }
    if let Some(said) = told::tell(common, proc, &repair) {
        v["line"] = json!(format!("{line} - {said}"));
        v[karo_lane::lane_wake::INFO] = json!(true);
        let now = karo_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &v)?;
        return Ok(None);
    }
    let mut fresh = false;
    match joined(common, proc, &repair) {
        // a joined repair whose builder hands in starts no second one: its line rides that builder's, waking no session
        Join::Rides(running) => {
            for k in [MOVED, PID, LOG, FIELD, BRIEF, AGENT] {
                if let (Some(x), Some(m)) = (running.get(k), v.as_object_mut()) {
                    m.insert(k.to_owned(), x.clone());
                }
            }
            let now = karo_gate_core::record::repo::utc_now();
            log::append(common, &now, "owed", &v)?;
            return Ok(None);
        }
        // one at work is stopped, then started again below in its tree on the entry as it now stands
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
        Join::Fresh => fresh = true,
    }
    let cmd = dispatched(common, &repair);
    if fresh && cmd.is_some() && !run::room(common, env) {
        hold(&mut v, &line);
        let now = karo_gate_core::record::repo::utc_now();
        log::append(common, &now, "owed", &v)?;
        return Ok(None);
    }
    // a red of tests alone is started on Sonnet, its first builder only
    let mends = model::mends::repair(common, &log::read(common), &repair);
    let at = model::mends::effort(common);
    let on = mends.then_some((model::SONNET, at));
    let told = if mends { model::mends::GIVE_BACK } else { "" };
    let sent = cmd.as_deref().map_or(Err(None), |c| {
        // while its brief is under way, the tree it makes ready stays outside the builder count until this line is written
        if let Some(t) = turn {
            t.briefs();
        }
        send_as(common, env, &marker(&id, &repair), c, on, |block| {
            format!("{}{told}", prompt(block, (&id, &repair), &line))
        })
    });
    match (&sent, v.as_object_mut()) {
        (Ok(b), Some(m)) => {
            m.extend(b.fields());
            m.insert(BRIEF.to_owned(), json!(cmd));
            m.insert(AGENT.to_owned(), json!(marker(&id, &repair)));
        }
        // the start failed after the brief claimed its tree: the line names the tree it is to brief into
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
    let now = karo_gate_core::record::repo::utc_now();
    log::append(common, &now, "owed", &v)?;
    if let Some(b) = &built {
        let mut mv = json!({"move": DISPATCH, "batch": id, "repair": repair, "pid": b.sent.pid, "agent_log": b.sent.log.to_string_lossy(), FIELD: b.tree.to_string_lossy()});
        if mends {
            mv[model::FIELD] = json!(model::SONNET);
            mv[effort::FIELD] = json!(at);
        }
        log::append(common, &now, moves::MOVE, &mv)?;
    }
    Ok(built)
}

// Marks the `owed` line `v`, its words `line`, as a repair that waits for memory (see the module's comment).
fn hold(v: &mut Value, line: &str) {
    v[HELD] = json!(line);
    v[MOVED] = json!(true);
    v["line"] = json!(format!(
        "{line} - no builder started: the container has no room in memory for one more (start-room-mib, start-stall-pct of make tiers); the runner briefs it once there is, ahead of any new pick"
    ));
}

// The last `owed` line of each repair of the tier's under `common` that waits for memory or for the thread beside promotion's step
// ([`HELD`]) and is still open.
#[must_use]
pub fn held(common: &Path) -> Vec<Value> {
    let mut lines = last_owed(common);
    lines.retain(|l| l[HELD].is_string());
    // the entries read only where a repair waits
    if lines.is_empty() {
        return lines;
    }
    let open = repairs::open(common);
    lines.retain(|l| open.iter().any(|r| l["repair"] == r.id.as_str()));
    lines
}

// Briefs each repair that waits ([`held`]) while there is room, on its line as it stood and under its repair's turn
// ([`super::claimed`]), so that a joined ejection the tier's step owes meanwhile starts no second builder. Where the session has
// come to dispatch the builders, the line is written again as the session's, whatever the room. None is briefed under a wind-down;
// the first sweep after its release goes on. Returns the `owed` lines written.
#[must_use]
pub fn unheld(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Vec<Value> {
    let mut made = Vec::new();
    if karo_lane::lane_hold::winding(common).is_some() {
        return made;
    }
    for l in held(common) {
        // one not yet asked for memory goes on, to be said to wait for it where there is none ([`owe_in`])
        if l[STARTING] != true
            && karo_lane::tiers::runner_dispatches(common)
            && !run::room(common, env)
        {
            continue;
        }
        let Some(turn) = super::claimed(common, &l, &|| held(common)) else {
            continue;
        };
        let mut m = l.as_object().cloned().unwrap_or_default();
        for k in ["utc", "event", MOVED, HELD, STARTING] {
            m.remove(k);
        }
        m.insert("line".to_owned(), l[HELD].clone());
        if owe_in(common, env, &Value::Object(m), Some(&turn)).is_ok() {
            let now = last_owed(common);
            made.extend(now.into_iter().find(|x| x["repair"] == l["repair"]));
        }
    }
    made
}

// The last `owed` line of each repair of the tier's under `common`.
fn last_owed(common: &Path) -> Vec<Value> {
    last_of(common, &|_| true)
}

// The last `owed` line of each repair of the tier's that `counts`.
fn last_of(common: &Path, counts: &dyn Fn(&Value) -> bool) -> Vec<Value> {
    let mut last: BTreeMap<String, Value> = BTreeMap::new();
    for l in log::read(common)
        .iter()
        .filter(|l| l["event"] == "owed" && l["tier"] == TIER && counts(l))
    {
        if let Some(r) = l["repair"].as_str() {
            last.insert(r.to_owned(), l.clone());
        }
    }
    last.into_values().collect()
}

// Those of [`last_owed`] whose builder the runner started (moved, its [`FIELD`]). A line that waits for the thread beside ([`STARTING`]) is
// passed over: the builder at work before it is still the repair's until that thread restarts it.
fn started(common: &Path) -> Vec<Value> {
    let mut lines = last_of(common, &|l| l[STARTING] != true);
    lines.retain(|l| l[MOVED] == true && l[FIELD].is_string());
    lines
}

// The last `owed` line of repair `repair` whose builder the runner started and which still lives (`proc`), which a later ejection
// that joined the repair rides or restarts. None where that builder has handed in every task its brief named ([`handed_in`]): one
// lingering after its hand-in works on nothing, so a joined ejection would wait on it in vain.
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

// The moment the builder of owed line `l` had handed in every task its brief named, where it has. Two things must hold: none of
// its brief's `T=` tasks is still among its entry's open tasks (`open`, from `repairs::open`), the entry being answered whole or
// left open only for a task a later ejection joined; and a `done` or `moot` line of the pool's log names the repair, whose moment
// is the answer (the last one's, 0 where it carries none). The line is asked for too because an empty or unreadable
// `repairs.jsonl` also reads as an entry closed, and since a `claude -p` writes its output file only at its end, that file's
// quiet would not hold off the reap of a builder still at work.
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

// Why a reaped repair builder's work is done, its `reap` move's `why`.
pub const HANDED_IN: &str = "its hand-in is in";

// The reap of a repair builder that outlives its hand-in, as `crate::dispatch::reap` reaps the lane's own agents. It takes each
// builder the tier's runner started that still lives (`proc`) and has [`handed_in`] every task its brief named, or whose run
// ended ([`ran_out`]). They are read from the tier's moved `owed` lines naming a tree, newest first and each pid once, since a
// line that a joined ejection rode names the same one. [`Sweep::end`] ends each past `grace` after the later of that moment and
// its output's last write, its moves keyed by its `repair`. The lane's own reap never reads these builders, because their lines
// name no batch of the lane. Swept by the lane's runner (`crate::moves`) and the tier's own (`lane_runner/src/runner/check.rs`).
// Returns the move lines written.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it
#[must_use]
pub fn reap(common: &Path, now: &str, proc: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = karo_os::iso::parse(now) else {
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
        // a run that ended with nothing handed in, held open by a hook's waiter, is reaped too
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
// [`AGENT`], else, on a line that has none, its own snapshot's. A line that a later ejection rode names that builder's pid under
// its own snapshot's id; read by that id, a live builder would be taken for an ended one and the session woken for it.
fn alive(proc: &Path, l: &Value) -> bool {
    let text = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
    let started = l[AGENT]
        .as_str()
        .map_or_else(|| marker(&text("id"), &text("repair")), str::to_owned);
    agent::lives(proc, l[PID].as_u64().unwrap_or(0), &started)
}

// What becomes of a repair's running builder when a later ejection joins the repair ([`joined`]).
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

// [`Join`] for repair `repair` under `common`, `proc` the `/proc` read. The builder is restarted because a `claude -p` takes no
// second prompt: one briefed before the join learns of it only by a new start, whose brief names every task the entry now holds,
// its tree's hold grown to the joined task and the joined change applied there (`builder_tree/grow.rs` in the task crate). What
// is lost is its context; its edits stay in the tree. A hand-in under way is never cut, since its apply and commit would be left
// half done.
fn joined(common: &Path, proc: &Path, repair: &str) -> Join {
    let Some(live) = live_builder(common, proc, repair) else {
        return Join::Fresh;
    };
    let pid = live[PID]
        .as_u64()
        .and_then(|p| u32::try_from(p).ok())
        .unwrap_or_default();
    let below = super::descendants(proc, pid);
    if !karo_lane::tiers::runner_dispatches(common) || super::handing_in(proc, &below) {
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

// Whether a repair builder the tier's runner started still runs. The runner counts it as work, so it does not idle out
// ([`crate::locks::LANE_IDLE_S`]) while one runs and is there to [`wake`] the coordinator if it ends with nothing handed in.
#[must_use]
pub fn running(common: &Path, proc: &Path) -> bool {
    !at_work(common, proc).is_empty()
}

// The last `owed` line of each repair whose builder the tier's runner started and which still lives (`proc`).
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
    // one that the thread beside is to brief again wakes no one
    let waits = held(common);
    let gone: Vec<Value> = gone
        .into_iter()
        .filter(|l| !waits.iter().any(|w| w["repair"] == l["repair"]))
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

// The wake (see the module's comment): each [`stranded`] line is written again unmoved at `now` under its repair's turn
// ([`super::claimed`]), and a `woke` move is logged. Returns the log's last line after each.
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
        if log::append(common, now, "owed", &Value::Object(m)).is_ok() {
            made.extend(log::written(common, now, moves::MOVE, &mv));
        }
    }
    made
}

mod to_rust;
pub use to_rust::to_rust;

#[cfg(test)]
mod tests;
