//! THE RUN LIST TAKEN BY THE LANE'S RUNNER (477 T416, RN-191; the GM 2026-12-12: "is it just better to not have that stuff report
//! to you unless you are specifically waiting for either a particular task or for all tasks to be done?"): where the clone's
//! `run-dispatch` knob is `runner` (`l7r_shared::tiers::run_dispatches`) and a run list stands (`make pool-run`), the runner's
//! sweep after every step (`crate::moves::sweep`) hands a freed tree the run list's next task itself, as it starts its fix-up
//! builders ([`super::builder`]): `make builder-next`'s pick as a free tree would be offered it ([`pick`]: the walk the pool-idle
//! Stop and the watchdog ask, `crate::wake::offer::free_verdict`, so the memory line, the count and the overlaps refuse it there
//! first), its own `make builder-brief` run as an ORDINARY brief - no `L7R_LANE_AGENT` on it, so the brief holds it to the same
//! tree, memory and count checks as the session's ([`super::builder::brief_as`]) - and a headless builder started in the tree
//! the block names on the block and the task ([`prompt`]), its marker `run-<feature>-<task>` ([`marker`]). One `run-dispatch`
//! `move` line records it. WHY: on 2026-12-12 the coordinator took 151 wakes from 04:40Z to 19:53Z, 40 of them a builder's report
//! (6 saying `nothing owed`), with 34 tasks ticked on `origin/main` that day - and a builder's end that owed nothing still cost
//! a wake to hand the freed tree its next task (each wake re-reading the session, feature 383 R20: median ~405k tokens).
//!
//! THE COORDINATOR IS WOKEN ONLY FOR WHAT IT OWES ([`ended`], [`landed`]): a run builder's end is read from its report file (the
//! block's REPORT line, [`report_of`]) - handed in (or stopped before building) with `FOR THE SESSION: nothing owed` writes an
//! `owed` line [`INFO`] (no wake; summed up at the next); anything else - a FOR THE SESSION item, no hand-in, no report - an
//! `owed` line that wakes, naming the report or the output. A brief refused, or a builder that did not start, wakes once and is
//! not tried again under that run list ([`next`]). And ONCE when every listed task (and every follow-up joined) is ticked on
//! `develop`, and once on `origin/main` ([`landed`], keyed by the run's `utc`). A withdrawn task counts as settled: `make
//! task-withdraw` ticks its box, ` Withdrawn <date>: <why>` appended (the task crate's `task_withdraw.rs`).
//! The session's own `make builder-brief` stays as it was: a hand brief takes the tree first and the runner's pick then passes
//! that task over as in flight. And the session is not offered the runner's picks (477 T419): while this runner lives, `make
//! builder-next`, the pool-idle Stop, `make lane-wait`'s offer and the watchdog pass over each listed task it would brief
//! (`l7r_shared::builder_queue::policy::run::runners`), where [`pick`] walks as the runner (`free_verdict`, `runner_walk_in`).
//!
//! LABELS: the knob's default `session` is the rule before it (a runner-started run-list builder is a new kind of dispatch no
//! live run has measured); a refusal waking once and never retried under that run list is the easier route (a decision,
//! unmeasured) - the walk asks the count, the memory line and the overlaps first, so a refusal it did not foresee is no transient
//! the next poll cures.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_queue::{Idle, Verdict};
use l7r_shared::lane_wake::{agent, INFO};
use l7r_shared::pool_hold::run::Run;
use serde_json::{json, Value};

use super::builder::{brief_as, command, FIELD};
use super::{cache_flags, outputs, start_in};
use crate::{log, moves};

/// The move a run-list dispatch logs.
pub const DISPATCHED: &str = "run-dispatch";
/// The move a run-list builder's end logs, once.
pub const ENDED: &str = "run-ended";
/// The move a refused brief or a failed start logs: that task is not tried again under that run list.
pub const REFUSED: &str = l7r_shared::builder_queue::policy::run::RUNNER_REFUSED;
/// The move the run list's landing logs, once a branch.
pub const LANDED: &str = "run-landed";
/// The `why` of the `owed` lines this module writes.
pub const WHY: &str = "run";
/// The branches the run list's landing is said on, in order.
pub const BRANCHES: [&str; 2] = ["develop", "origin/main"];

/// The run list's next task as `make builder-next` would hand it a free tree now: its name and its `make builder-brief` command,
/// where the run list stands and the pick is one of its tasks; none otherwise.
#[must_use]
pub fn pick(common: &Path) -> Option<(String, String)> {
    let run = l7r_shared::pool_hold::run::read(common)?;
    of_verdict(crate::wake::offer::free_verdict(common), &run)
}

/// The run list's pick of verdict `v` ([`listed`]), none for a verdict that is no idle one.
#[must_use]
pub fn of_verdict(v: Option<Verdict>, run: &Run) -> Option<(String, String)> {
    match v {
        Some(Verdict::Idle(i)) => listed(&i, run),
        _ => None,
    }
}

/// The pick of `idle` where `run` lists it by name: the first unlisted task's brief, else the queue entry's. A lane repair (its
/// name decorated `(repair r<n>)`) is the lane's or the session's, never taken here.
#[must_use]
pub fn listed(idle: &Idle, run: &Run) -> Option<(String, String)> {
    let (name, cmd) = idle.unlisted.first().map_or_else(
        || (idle.tasks.clone(), idle.command.clone()),
        |u| (u.tasks.clone(), u.command.clone()),
    );
    (run.place(&name).is_some() && cmd.starts_with("make builder-brief ")).then_some((name, cmd))
}

/// The marker a run-list builder carries (`L7R_LANE_AGENT`), from its task's name: `477 T416` -> `run-477-T416`.
#[must_use]
pub fn marker(name: &str) -> String {
    format!(
        "run-{}",
        name.split_whitespace().collect::<Vec<_>>().join("-")
    )
}

/// The run-list builder's prompt: the block, then its task.
#[must_use]
pub fn prompt(block: &str, name: &str) -> String {
    format!(
        "{}\nTHE TASK: {name}, the run list's next task, started headless by the lane's runner (477 T416): no session reads your final message - your report file is the record. Its FOR THE SESSION line wakes the coordinator unless it is `nothing owed`, as does an end with nothing handed in or no report.\n",
        block.trim_end()
    )
}

/// The report file the block's REPORT line names (`<git common dir>/l7r-reports/<file>.md`), under `common`.
#[must_use]
pub fn report_of(common: &Path, block: &str) -> Option<PathBuf> {
    let line = block.lines().find(|l| l.starts_with("REPORT"))?;
    let at = line.find("l7r-reports/")? + "l7r-reports/".len();
    let file = line[at..].split_whitespace().next()?;
    let file = file.trim_end_matches(|c: char| !c.is_alphanumeric());
    let file = if Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    {
        file.to_owned()
    } else {
        format!("{file}.md")
    };
    Some(common.join("l7r-reports").join(file))
}

/// Whether `lines` (the lane's log) hold a [`REFUSED`] move for `name` under the run list set at `run`.
fn refused_under(lines: &[Value], run: &str, name: &str) -> bool {
    lines.iter().any(|l| {
        l["event"] == moves::MOVE && l["move"] == REFUSED && l["run"] == run && l["task"] == name
    })
}

/// The `owed` line of the module, waking (`info` false) or not, and its `move` line, at `now`; the lines written.
fn said(common: &Path, now: &str, owed: &Value, mv: &Value) -> Vec<Value> {
    let written = log::append(common, now, "owed", owed)
        .and_then(|()| log::append(common, now, moves::MOVE, mv));
    written
        .map(|()| {
            let lines = log::read(common);
            lines[lines.len().saturating_sub(2)..].to_vec()
        })
        .unwrap_or_default()
}

/// THE DISPATCH (the module's doc) of `pick` ([`pick`]'s) at `now`, where the run list stands: its brief run and its builder
/// started, one [`DISPATCHED`] move; a brief refused or a start failed, one waking `owed` line and a [`REFUSED`] move, never tried
/// again under that run list. `env` names the programs (`super::PROGRAM`, `super::builder::SHELL`); none under a test with no
/// program named (`super::program`). The lines written.
#[must_use]
pub fn next(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    pick: Option<(String, String)>,
) -> Vec<Value> {
    let (Some((name, cmd)), Some(run)) = (pick, l7r_shared::pool_hold::run::read(common)) else {
        return Vec::new();
    };
    if refused_under(&log::read(common), &run.utc, &name) {
        return Vec::new();
    }
    let Some(program) = super::program(env, cfg!(test)) else {
        return Vec::new();
    };
    let refused = |why: String| {
        let line = format!("lane: the runner's brief of the run list's {name} did not start a builder - {why}; brief it by hand: {cmd}");
        let owed = json!({"why": WHY, "task": name, "line": line});
        let mv = json!({"move": REFUSED, "task": name, "run": run.utc, "said": why});
        said(common, now, &owed, &mv)
    };
    let (block, tree) = match brief_as(common, env, &cmd, None) {
        Ok(b) => b,
        Err(why) => return refused(format!("refused: {why}")),
    };
    let mark = marker(&name);
    let mut argv = command(&program, &prompt(&block, &name));
    argv.extend(cache_flags(env("HOME").as_deref(), &tree, false));
    let Some(sent) = start_in(common, &tree, &mark, &argv) else {
        return refused(format!(
            "its brief took the pool tree {} but the builder did not start, so that tree is held for it",
            tree.display()
        ));
    };
    let report = report_of(common, &block).map(|p| p.to_string_lossy().into_owned());
    let mv = json!({"move": DISPATCHED, "task": name, "run": run.utc, "pid": sent.pid, "agent_log": sent.log.to_string_lossy(), FIELD: tree.to_string_lossy(), "marker": mark, "report": report});
    log::append(common, now, moves::MOVE, &mv)
        .map(|()| log::read(common).pop().into_iter().collect())
        .unwrap_or_default()
}

/// The [`DISPATCHED`] moves of `lines` no [`ENDED`] move answers (by its output file).
fn open(lines: &[Value]) -> Vec<&Value> {
    let is = |l: &Value, m: &str| l["event"] == moves::MOVE && l["move"] == m;
    lines
        .iter()
        .filter(|l| is(l, DISPATCHED))
        .filter(|d| {
            !lines
                .iter()
                .any(|e| is(e, ENDED) && e["agent_log"] == d["agent_log"])
        })
        .collect()
}

/// Whether a run-list builder the runner started still lives (`proc`, the `/proc` read): the runner's idle clock holds while one
/// does, so its end is read (`runner::work`).
#[must_use]
pub fn in_flight(common: &Path, proc: &Path) -> bool {
    open(&log::read(common)).iter().any(|d| lives(proc, d))
}

/// Whether the builder of dispatch line `d` lives.
fn lives(proc: &Path, d: &Value) -> bool {
    let marker = d["marker"].as_str().unwrap_or_default();
    agent::lives(proc, d["pid"].as_u64().unwrap_or(0), marker)
}

/// What a run builder's report `text` owes the session: none where its STATE says it handed in (or stopped before building) and its
/// FOR THE SESSION line is `nothing owed`; else that line, or what is missing.
#[must_use]
pub fn owes(text: Option<&str>) -> Option<String> {
    let Some(text) = text else {
        return Some("it wrote no report".to_owned());
    };
    let line = |head: &str| {
        text.lines()
            .map(str::trim)
            .find_map(|l| l.strip_prefix(head).map(str::trim))
    };
    let state = line("STATE:").unwrap_or_default();
    let session = line("FOR THE SESSION:");
    let handed = state.contains("handed in") || state.contains("stopped before building");
    match session {
        Some(s) if handed && s.starts_with("nothing owed") => None,
        Some(s) if handed => Some(format!("FOR THE SESSION: {s}")),
        Some(s) => Some(format!("STATE: {state} - FOR THE SESSION: {s}")),
        None => Some(format!(
            "its report has no FOR THE SESSION line (STATE: {state})"
        )),
    }
}

/// THE END (the module's doc): each run-list builder the runner started whose process no longer lives (`proc`), read from its
/// report at `now` - one `owed` line, waking only where [`owes`] says so, and one [`ENDED`] move. The lines written.
#[must_use]
pub fn ended(common: &Path, now: &str, proc: &Path) -> Vec<Value> {
    let lines = log::read(common);
    let mut made = Vec::new();
    for d in open(&lines).into_iter().filter(|d| !lives(proc, d)) {
        let name = d["task"].as_str().unwrap_or_default();
        let out = d["agent_log"].as_str().unwrap_or_default();
        let report = d["report"].as_str().unwrap_or_default();
        let text = (!report.is_empty())
            .then(|| std::fs::read_to_string(report).ok())
            .flatten();
        let owed = owes(text.as_deref());
        let line = match &owed {
            None => format!("lane: the runner's run-list builder for {name} handed in, nothing owed (its report {report})"),
            Some(o) => format!(
                "lane: the runner's run-list builder for {name} ended - {o} (its report {report}; {}; its tree {})",
                outputs(out),
                d[FIELD].as_str().unwrap_or_default()
            ),
        };
        let mut fields = json!({"why": WHY, "task": name, "line": line});
        if owed.is_none() {
            fields[INFO] = json!(true);
        }
        let mv = json!({"move": ENDED, "task": name, "agent_log": out, "owes": owed.is_some()});
        made.extend(said(common, now, &fields, &mv));
    }
    made
}

/// The listed tasks of `run` (follow-ups joined included) by feature: `477 T416` read as (`477`, `T416`); a repair's id skipped.
fn by_feature(run: &Run) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let names = run.tasks.iter().chain(&run.joined);
    let tasks = names
        .filter_map(|n| n.split_once(' '))
        .filter(|(_, t)| t.starts_with('T') && !t.contains(' '));
    for (f, t) in tasks {
        match out.iter_mut().find(|(k, _)| k == f) {
            Some((_, ts)) if !ts.iter().any(|x| x == t) => ts.push(t.to_owned()),
            Some(_) => {}
            None => out.push((f.to_owned(), vec![t.to_owned()])),
        }
    }
    out
}

/// Whether every task of `tasks` of feature `feature` has its box ticked on `branch` under `common`: one `git grep` over the
/// feature's `specs/<feature>-*` files (its tasks.md, its parts and its archive), as `l7r_shared::wait_for` reads a line there.
#[must_use]
pub fn ticked_on(common: &Path, branch: &str, feature: &str, tasks: &[String]) -> bool {
    let pattern = format!(r"^- \[[xX]\] ({})( |$)", tasks.join("|"));
    let spec = format!("specs/{feature}-*");
    let out = std::process::Command::new("git")
        .arg("--git-dir")
        .arg(common)
        .args(["grep", "-h", "-o", "-E", &pattern, branch, "--", &spec])
        .output();
    let Ok(out) = out else { return false };
    let text = String::from_utf8_lossy(&out.stdout);
    tasks.iter().all(|t| {
        text.lines().any(|l| {
            l.split_once(']')
                .and_then(|(_, id)| id.split_whitespace().next())
                == Some(t.as_str())
        })
    })
}

/// THE RUN LIST LANDED (the module's doc): once a branch of [`BRANCHES`] and a run list (its `utc`), where every listed task is
/// ticked there, one waking `owed` line and a [`LANDED`] move at `now`. The lines written.
#[must_use]
pub fn landed(common: &Path, now: &str) -> Vec<Value> {
    let Some(run) = l7r_shared::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let groups = by_feature(&run);
    if groups.is_empty() {
        return Vec::new();
    }
    let lines = log::read(common);
    let mut made = Vec::new();
    for branch in BRANCHES {
        let said_before = lines.iter().any(|l| {
            l["event"] == moves::MOVE
                && l["move"] == LANDED
                && l["run"] == run.utc.as_str()
                && l["on"] == branch
        });
        if said_before
            || !groups
                .iter()
                .all(|(f, ts)| ticked_on(common, branch, f, ts))
        {
            continue;
        }
        let n: usize = groups.iter().map(|(_, ts)| ts.len()).sum();
        let line = format!(
            "lane: the run list set {} is ticked whole on {branch} ({n} tasks) - make pool-run lists it; a new list, CLEAR=1 or make pool-resume ends it",
            run.utc
        );
        let owed = json!({"why": WHY, "line": line, "on": branch});
        let mv = json!({"move": LANDED, "run": run.utc, "on": branch, "tasks": n});
        made.extend(said(common, now, &owed, &mv));
    }
    made
}

/// The run list's sweep at `now` (`crate::moves::sweep`), where the `run-dispatch` knob is `runner`: each ended builder read, the
/// landing said, then the next task dispatched; the lines written. `proc` is `/proc`; `env` names the programs.
#[must_use]
pub fn sweep(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    if !l7r_shared::tiers::run_dispatches(common) {
        return Vec::new();
    }
    let mut made = ended(common, now, proc);
    made.extend(landed(common, now));
    made.extend(next(common, env, now, pick(common)));
    made
}

/// THE RUNNER STARTED BY `make pool-run` (477 T420, T416's follow-up): [`sweep`] runs only in the lane's runner, which a hand-in
/// starts (`crate::runner::on_hand_in`) and [`crate::runner::LANE_IDLE_S`] ends an hour after the last - so a run list set over
/// idle trees with no runner alive started nothing until the session briefed a task by hand. `verb` the task verb that answered
/// `done` from `cwd`: a `pool-run` that succeeded and leaves a run list standing, where the `run-dispatch` knob is `runner` and the
/// lane serves hand-ins (`origin` or `staged`, as the hand-in's start asks; at `clone` the coordinator lands by hand), starts the
/// runner as a hand-in does, its line after the verb's; any other verb or case is `done` unchanged, and the start's failure (a
/// hold, a build) is said without changing the verb's exit. `make builder-done ALREADY_BUILT=` needs nothing here: it is `l7r-gate
/// land --hand-in`, whose success starts the runner already (the binary's `land_or_hand_in`). PROCESS: `POOL_TREES_KEPT_BUSY`
#[must_use]
pub fn after_verb(verb: &str, mut done: Reply, cwd: &Path, exe: &Path) -> Reply {
    if verb != "pool-run" || done.code != 0 {
        return done;
    }
    let Ok(Some(common)) = crate::runner::clone_of::of(cwd) else {
        return done;
    };
    let serves = l7r_shared::lane_wake::serves_hand_ins(&l7r_shared::tiers::hand_in_base(&common));
    if !(serves
        && l7r_shared::tiers::run_dispatches(&common)
        && l7r_shared::pool_hold::run::read(&common).is_some())
    {
        return done;
    }
    let exe = crate::runner::runner_exe(&common, exe);
    let started = crate::runner::start(&common, &exe, "setsid", crate::runner::START_WAIT_S);
    done.stdout += &started.stdout;
    done.stderr += &started.stderr;
    done
}

#[cfg(test)]
mod tests;
