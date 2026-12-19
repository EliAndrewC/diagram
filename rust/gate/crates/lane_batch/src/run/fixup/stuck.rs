// A FIX-UP NOBODY HANDS IN (feature 464 T158; the round arbiter's ruling `ask:lane-43-end`, its tooling fix). Lane-43's fix-up r80
// stopped at its builder's context cap ~13:30Z 2026-11-30; its three changes reached `origin/main` by the direct route (94976b7fd1,
// ~14:09Z); and the live runner waited on `refs/l7r/batch/lane-43` from 12:26Z to 00:56Z, about 12 hours, writing nothing - the
// session, woken only by the lane's lines, heard nothing. So, at each poll of a batch still awaiting its fix-up's commit
// ([`super::poll`]):
//
// 1. SUPERSEDED ([`superseded`]): where `origin/main` (as the repository last fetched it: no fetch a poll) holds every change of the batch
//    not ejected - by the lane's one rule of carried, `builder_done::held_by`, of which ancestry is the plain case and the direct
//    route's cherry-pick the other - the batch ends itself with no ruling: one `landed` line, `landed` empty (the lane landed
//    nothing) and an `ended` object (`by` the lane's runner, `why` [`SUPERSEDED`], `on_main` the changes), its ref deleted, the pool
//    tree its fix-up's brief took KEPT HELD (468 T38: its builder may still be at work there; the line names the carry and
//    `make builder-tree-release` for the tasks and feature of the pool's `brief` line naming the repair), and ONE `owed` line, `why` [`SUPERSEDED`]. Its repair entry closes with the batch (open only while it awaits its
//    fix-up), and the next step reads the changes landed - their done refs deleted (each
//    hand-in's commit holds its own tick since 486 T05; the step ticks nothing, 486 T06). A DECISION: the held-by rule and not bare ancestry (the ruling's words), so a change the direct route
//    cherry-picked ends the batch too; on lane-43 both read the same (its changes are ancestors of 94976b7fd1).
// 2. UNBUILT ([`reowe`]): a fix-up owed past [`FIXUP_UNBUILT_S`] with no commit on the ref, counted from the later of its `fixup`
//    line and the newest pool `brief` line naming its repair (a builder briefed within the ceiling is read as alive), writes an
//    `owed` line, `why` [`UNBUILT`] and `at` the runner's clock, naming the wait, the brief, what the ref holds and the brief to run again - and again each
//    further ceiling while it lasts, never said once. BUT A BUILDER AT WORK (468 T261, [`at_work`]): where the newest `dispatch`
//    move naming the repair has a pid that still lives with the batch's marker, the line is [`AT_WORK`] instead, owing nothing
//    (`INFO`, no wake): its pid, time at work and the `make` it runs - lane-224's r273 was asked "is its builder briefed and
//    alive? ... brief a fresh one" at 05:00Z 2026-12-06 while its builder (pid 1092886) was alive at 45:21, just done with a
//    14-minute `make lint-fix`; its end with nothing handed in still wakes the session (`dispatch::builder::stranded`, which
//    passes over such a line). AN IDLE ONE IS NOT AT WORK (477 T341, [`stop_wait_only`]): a builder whose only processes are
//    its Stop hook's wait (`memwatch-hook.sh wait`) - r434 of lane-371 sat so about 74 minutes on two forks and ended with
//    nothing handed in - gets the [`UNBUILT`] line, owing, saying it is alive but idle. A DECISION: once a ceiling and not every 5 s poll - a line a poll would wake the
//    session's `make lane-wait` 720 times an hour, each a turn. The wait's own once-said line past `LANE_FIXUP_STALL_S` (3 h,
//    `wake::awaiting`) stays; this is the runner's, so it is written while the runner lives, as lane-43's did.

use std::path::Path;

use serde_json::{json, Value};

use super::{asked, holds, KIND, REF};
use crate::log::Batch;
use crate::run::{landed_line, Lane};

// GUESS knob (`LANE_FIXUP_UNBUILT_S`; `docs/process/audits/lane-fixup.md`, "The unbuilt ceiling"): the seconds a fix-up may be owed with no
// commit, from its `fixup` line or its newest brief, before the runner says so - and the period it says so again. WHY 45 minutes:
// eleven fix-ups that arrived took 8 to 50 minutes from their brief (median 15; lane-34's r66 the 50), read 2026-12-01 from
// `lane.jsonl` and `builder-pool.log`; lane-43's r80 never arrived.
pub const FIXUP_UNBUILT_S: f64 = 45.0 * 60.0;
// The `why` of the `owed` line of a batch ended as superseded, and the `ended` object's.
pub const SUPERSEDED: &str = "superseded";
// The `why` of the `owed` line of a fix-up owed past the ceiling.
pub const UNBUILT: &str = l7r_queue::builder_queue::repairs::FIXUP_UNBUILT;
// The `why` of the `owed` line, owing nothing, of a fix-up past the ceiling whose dispatched builder still lives (468 T261).
pub const AT_WORK: &str = "fixup-at-work";

// The newest `brief` line of the pool's log under `common` naming `repair`.
fn brief_of(common: &Path, repair: &str) -> Option<Value> {
    let pool = crate::log::pool(common);
    pool.iter()
        .rev()
        .find(|l| l["event"] == "brief" && l["repair"] == repair)
        .cloned()
}

// The words of the fix-up's tree at the batch's end: the tree `brief` (a pool `brief` line) took, KEPT HELD (468 T38: lane-72's end
// freed `/diagram/.clones/diagram-backlog-b1` while repair r112's builder was mid-commit there, so the next brief could have taken
// the tree over live work). The builder may still be at work - nothing the lane reads says it stopped - so the tree is freed by
// that builder's own end or by name (`make builder-tree-release`); its work goes to the next fix-up the lane asks as a head start
// (468 T58, `fold.rs`), so the builder is told to hand in what it has now.
fn kept(l: &Lane, brief: Option<&Value>) -> String {
    let detail = brief.and_then(|b| b["detail"].as_str()).unwrap_or_default();
    let Some((feature, tasks)) = detail.split_once(' ') else {
        return "no pool tree was briefed for it".to_owned();
    };
    let at = brief.and_then(|b| b["tree"].as_str()).unwrap_or_default();
    let want: Vec<&str> = tasks.split(',').collect();
    let held = l7r_base::builder_pool::read_all(l.common)
        .into_iter()
        .any(|t| t.tree == Path::new(at) && t.feature == feature && t.tasks == want);
    if !held {
        return format!("{at} is no longer held for {detail} (its builder handed in or released it) - nothing to free");
    }
    format!(
        "{at} stays held for {detail} - its builder may still be at work there: tell it to hand in what it has now (make builder-done), since the next fix-up the lane asks takes its reds and that commit as a head start, never a carry (468 T58); free it by name once that builder has stopped: make builder-tree-release T={tasks} F={feature}"
    )
}

// THE BATCH SUPERSEDED (the module's doc, 1): true where the waiting batch `b` was ended so.
//
// # Errors
//
// A line that could not be written.
pub(super) fn superseded(l: &Lane, b: &Batch) -> Result<bool, String> {
    superseded_after(l, b, None)
}

// [`superseded`], where `gate` is the minutes of a gate beside the batch's owed review that main overtook (468 T166, `stream`'s
// `overtaken`): said on the `owed` line. A batch with no fix-up asked is owed its tier review no more.
//
// # Errors
//
// A line that could not be written.
pub(in crate::run) fn superseded_after(
    l: &Lane,
    b: &Batch,
    gate: Option<f64>,
) -> Result<bool, String> {
    let changes = crate::left::remaining(b, &std::collections::BTreeSet::new());
    if changes.is_empty() {
        return Ok(false);
    }
    let on = l7r_gate_task::builder_done::held_by(&l.coordinator_tree(), "origin/main", &changes);
    if changes.iter().any(|c| !on.contains(c)) {
        return Ok(false);
    }
    end(l, b, &changes, gate).map(|()| true)
}

// The superseded batch `b` ended, its `changes` all on `origin/main` ([`superseded_after`]): its `landed` line, its fix-up's end
// and its one `owed` line.
fn end(l: &Lane, b: &Batch, changes: &[String], gate: Option<f64>) -> Result<(), String> {
    let runs = b.lines.iter().filter(|x| x["event"] == "run").count();
    let (mut line, ejected, minutes, runs) = landed_line(&b.lines, &b.id, &[], runs);
    line["ended"] = json!({"by": "the lane's runner", "why": SUPERSEDED, "on_main": changes});
    l.append("landed", &line)?;
    super::ended(l, &b.id);
    let repair = asked(&b.lines, &b.id).and_then(|x| x["repair"].as_str());
    // a batch whose fix-up was asked names it and its tree; one stopped beside its owed review, the review (468 T166)
    let owed = repair.map_or_else(
        || "its tier review is owed no more".to_owned(),
        |r| format!("its fix-up {r} is owed no more"),
    );
    let tree = repair.map_or_else(String::new, |r| {
        format!(
            "; its fix-up's tree: {}",
            kept(l, brief_of(l.common, r).as_ref())
        )
    });
    let out = if ejected == 0 {
        String::new()
    } else {
        format!(", its {ejected} earlier ejection(s) standing")
    };
    let stopped = gate.map_or_else(String::new, |m| {
        format!(", its gate beside the review stopped at {m} minutes")
    });
    let words = format!(
        "lane: batch {} ended by the lane's runner as superseded - its {} change(s) are all on origin/main (landed by another route), so {owed}: nothing landed by the lane{out} ({runs} run(s), {minutes} minutes){stopped}{tree}; the next step ticks any task they leave open",
        b.id,
        changes.len()
    );
    l.append(
        "owed",
        &json!({"batch": b.id, "why": SUPERSEDED, "line": words}),
    )
}

// A line's `utc` in seconds since the epoch.
fn at(line: &Value) -> Option<f64> {
    l7r_base::iso::parse(line["utc"].as_str()?)
}

// The word of the Stop hook's wait on a process's command line (`sh -c 'bash ".../memwatch-hook.sh" wait'`, then `bash
// .../memwatch-hook.sh wait` and its `python3`): the host's `asyncRewake` waiter, armed when a turn ends with background work in
// flight (`dispatch::reap`'s doc). A fact of the host's hook, no knob.
// PROCESS: NONE
const STOP_WAIT: &str = "memwatch-hook.sh";

// Whether the processes `below` a builder are its Stop hook's wait alone (477 T341): some, and each a waiter - its command line
// naming [`STOP_WAIT`] and ending `wait` - or under one. WHY: r434 (lane-371, pid 3419604) sat about 74 minutes with that wait its
// only child, its turn ended on two forks, and the lane read it at work; a builder between its own calls has no child at all, so
// an empty `below` is no idle one.
fn stop_wait_only(proc: &Path, below: &[u32]) -> bool {
    use crate::dispatch::builder::descendants;
    let waits: Vec<u32> = below
        .iter()
        .copied()
        .filter(|p| {
            let cmd = std::fs::read(proc.join(p.to_string()).join("cmdline")).unwrap_or_default();
            let line = String::from_utf8_lossy(&cmd).replace('\0', " ");
            let line = line.trim_end().trim_end_matches(['"', '\'']);
            line.contains(STOP_WAIT) && line.ends_with(" wait")
        })
        .collect();
    let under: Vec<u32> = waits.iter().flat_map(|w| descendants(proc, *w)).collect();
    !waits.is_empty() && below.iter().all(|p| waits.contains(p) || under.contains(p))
}

// THE DISPATCHED BUILDER AT WORK (the module's doc, 2; 468 T261): where the newest `dispatch` move of batch `b`'s repair `repair`
// names a process that still lives in `proc` with the batch's marker (`agent::lives`), its pid, dispatch time, time at work to
// `now` and the `make` it runs (the outermost under it, `builder::making`), and whether it is IDLE (477 T341: its only processes
// its Stop hook's wait, [`stop_wait_only`], said in the make's place); none where no dispatch line names a pid or it ended.
fn at_work(proc: &Path, b: &Batch, repair: &str, now: f64) -> Option<(String, bool)> {
    use crate::dispatch::builder::{descendants, making};
    let sent = b.lines.iter().rev().find(|x| {
        x["event"] == crate::moves::MOVE
            && x["move"] == crate::dispatch::DISPATCH
            && x["repair"] == repair
    })?;
    let pid = sent["pid"].as_u64().and_then(|p| u32::try_from(p).ok())?;
    if !l7r_lane::lane_wake::agent::lives(proc, u64::from(pid), &b.id) {
        return None;
    }
    let utc = sent["utc"].as_str().unwrap_or_default();
    let secs = at(sent).map_or(0.0, |t| (now - t).max(0.0));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time at work is whole seconds well inside u64, floored and never below 0"
    )]
    let secs = secs as u64;
    let below = descendants(proc, pid);
    let idle = stop_wait_only(proc, &below);
    let running = if idle {
        format!("its only process its Stop hook's wait ({STOP_WAIT} wait)")
    } else {
        making(proc, &below)
            .map_or_else(|| "running no make".to_owned(), |m| format!("running {m}"))
    };
    Some((
        format!(
            "pid {pid}, dispatched by the runner at {utc}, at work {}:{:02}, {running}",
            secs / 60,
            secs % 60
        ),
        idle,
    ))
}

// THE FIX-UP OWED PAST THE CEILING (the module's doc, 2): the waiting batch `b`'s [`UNBUILT`] line written where it is due.
//
// # Errors
//
// A knob that is no number, or a line that could not be written.
pub(super) fn reowe(l: &Lane, b: &Batch) -> Result<(), String> {
    reowe_in(l, b, Path::new("/proc"))
}

// [`reowe`], its builder's processes read from `proc` (`/proc`; a test's scratch one).
//
// # Errors
//
// [`reowe`]'s.
fn reowe_in(l: &Lane, b: &Batch, proc: &Path) -> Result<(), String> {
    let ceiling = crate::locks::knob(l.env, "LANE_FIXUP_UNBUILT_S", FIXUP_UNBUILT_S)?;
    let Some(line) = asked(&b.lines, &b.id) else {
        return Ok(());
    };
    let Some(owed_at) = at(line) else {
        return Ok(());
    };
    let repair = line["repair"].as_str().unwrap_or_default();
    let brief = brief_of(l.common, repair);
    let briefed = brief.as_ref().and_then(at);
    let from = briefed.map_or(owed_at, |t| t.max(owed_at));
    let now = (l.now)();
    let last = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && (x["why"] == UNBUILT || x["why"] == AT_WORK))
        .and_then(|x| x["at"].as_f64());
    if now - from < ceiling || last.is_some_and(|t| now - t < ceiling) {
        return Ok(());
    }
    let name = line["ref"]
        .as_str()
        .map_or_else(|| format!("{REF}{}", b.id), str::to_owned);
    let work = at_work(proc, b, repair, now);
    if let Some((work, false)) = &work {
        let words = format!(
            "lane: batch {}'s fix-up {repair} is owed {:.0} minutes with no commit on {name}, but its builder is alive: {work} - nothing owed; its end with nothing handed in wakes the session, and this is said again each {:.0}-minute ceiling while it works",
            b.id,
            (now - owed_at) / 60.0,
            ceiling / 60.0
        );
        // owing nothing (`INFO`): `make lane-wait` shows it and ends on none (468 T261)
        return l.append(
            "owed",
            &json!({"batch": b.id, "why": AT_WORK, "at": now, "line": words, l7r_lane::lane_wake::INFO: true}),
        );
    }
    let when = match (&brief, briefed) {
        (Some(x), Some(t)) => format!(
            "briefed {:.0} minutes ago ({})",
            (now - t) / 60.0,
            x["utc"].as_str().unwrap_or_default()
        ),
        _ => "never briefed".to_owned(),
    };
    let again = b
        .lines
        .iter()
        .rev()
        .filter(|x| x["event"] == "owed")
        .find_map(|x| {
            x["line"]
                .as_str()?
                .split_once("brief it: ")
                .map(|(_, c)| c.to_owned())
        })
        .unwrap_or_else(|| format!("make builder-next (repair {repair}, kind {KIND})"));
    // 477 T341: a builder alive but idle (its only process its Stop hook's wait) is said so, and owes as one gone
    let alive = match work {
        Some((idle, _)) => format!(
            "its builder is alive but idle: {idle} - its turn ended with nothing handed in;"
        ),
        None => format!(
            "past the {:.0}-minute ceiling no fix-up builder is read as alive:",
            ceiling / 60.0
        ),
    };
    let words = format!(
        "lane: batch {}'s fix-up {repair} is owed {:.0} minutes with no commit on {name}, {when} - {alive} {} Where its builder stopped (its context cap), brief a fresh one: {again}; where its changes reach origin/main, the runner ends the batch as superseded at its next poll",
        b.id,
        (now - owed_at) / 60.0,
        holds(l.common, line, &b.id)
    );
    // `at` the runner's clock, which the next poll's ceiling is read against
    l.append(
        "owed",
        &json!({"batch": b.id, "why": UNBUILT, "at": now, "line": words}),
    )
}

#[cfg(test)]
mod tests;
