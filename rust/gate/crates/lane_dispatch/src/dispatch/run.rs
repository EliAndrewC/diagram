// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// THE RUN LIST TAKEN BY THE LANE'S RUNNER (477 T416, RN-191; the GM 2026-12-12: "is it just better to not have that stuff report
// to you unless you are specifically waiting for either a particular task or for all tasks to be done?"): where the clone's
// `run-dispatch` knob is `runner` (`l7r_lane::tiers::run_dispatches`) and a run list stands (`make pool-run`), the runner's
// sweep after every step (`crate::moves::sweep`) hands a freed tree the run list's next task itself, as it starts its fix-up
// builders ([`super::builder`]): `make builder-next`'s pick as a free tree would be offered it ([`pick`]: the walk the pool-idle
// Stop and the watchdog ask, `crate::offer::free_verdict`, so the memory line, the count and the overlaps refuse it there
// first), its own `make builder-brief` run as an ORDINARY brief - no `L7R_LANE_AGENT` on it, so the brief holds it to the same
// tree, memory and count checks as the session's ([`super::builder::brief_as`]) - and a headless builder started in the tree
// the block names on the block and the task ([`prompt`]), its marker `run-<feature>-<task>` ([`marker`]). One `run-dispatch`
// `move` line records it. WHY: on 2026-12-12 the coordinator took 151 wakes from 04:40Z to 19:53Z, 40 of them a builder's report
// (6 saying `nothing owed`), with 34 tasks ticked on `origin/main` that day - and a builder's end that owed nothing still cost
// a wake to hand the freed tree its next task (each wake re-reading the session, feature 383 R20: median ~405k tokens).
//
// THE COORDINATOR IS WOKEN ONLY FOR WHAT IT OWES ([`ended`], [`landed`]): a run builder's end is read from its report file (the
// block's REPORT line, [`report_of`]) - handed in (or stopped before building) with `FOR THE SESSION: nothing owed`, `none` or
// the heading blank with no item under it (477 T486) writes an `owed` line [`INFO`] (no wake; summed up at the next); anything
// else - a FOR THE SESSION item, no hand-in, no report - an `owed` line that wakes, naming the report or the output, a blank
// heading's items read from the lines under it. A brief refused, or a builder that did not start, is written [`INFO`] once under
// that run list (477 T486: the GM's RN-191 - it owes the session nothing, the runner trying it again) and is TRIED AGAIN (477
// T453, below; [`next`]). And ONCE when every listed task (and every follow-up joined) is ticked on `develop`, and once on `origin/main` ([`landed`], keyed by the run's `utc`; every list seen, set again since or not, 477 T468). A withdrawn task counts as settled: `make
// task-withdraw` ticks its box, ` Withdrawn <date>: <why>` appended (the task crate's `task_withdraw.rs`).
// The session's own `make builder-brief` stays as it was: a hand brief takes the tree first and the runner's pick then passes
// that task over as in flight. And the session is not offered the runner's picks (477 T419): while this runner lives, `make
// builder-next`, the pool-idle Stop, `make lane-wait`'s offer and the watchdog pass over each listed task it would brief
// (`l7r_queue::builder_queue::policy::run::runners`), where [`pick`] walks as the runner (`free_verdict`, `runner_walk_in`).
//
// RETRIED, AND SWEPT BESIDE THE STEP (477 T453; on 2026-12-13 the GM saw the status line read 0 / 4 builders active):
// a refused task is held back ([`held_back`]) - the runner's walk passing over it to the next listed task - for [`RETRY_S`] after its refusal, or until
// `staging` or the coordinator's `HEAD` moves ([`heads`]: a filing, the cause of the clone's refusal, cleared), then briefed again;
// its refusals write their move alone until it has been refused past [`refused::FREE_S`] (497 T16). Each sweep briefs listed tasks
// until no free tree, count or pick is left ([`dispatch_all`]), and the sweep runs beside the batch step every poll ([`with_beside`]; its ends and its handouts each on a
// thread of their own since 494 T90), not after that step, which holds the runner's loop for a gate's minutes. WHY: at 04:39:29Z 477 T446's brief was refused (the clone held an unfiled commit) and,
// never tried again, stayed the walk's pick, so five free trees stood idle with 26 tasks listed; the list set again at 04:52:52Z
// started nothing until 05:10:12Z, lane-437's fix-up step holding the loop from 04:53Z, then one task a step (05:10, 05:11, 05:14,
// 05:15, 05:17); and 483 T59's list was set again three times (10:43Z, 10:46Z, 10:51Z) to retry its refused brief.
//
// BRIEFED AGAIN IN ITS HELD TREE (477 T522, [`resume`]): a run builder that ends owing the session, its task still holding its
// tree - stopped with the work uncommitted at a BLOCKED review or its context cap - is briefed again there on a RESUME line, its
// end then waking no one, up to [`RESUMES`] times; past them a fresh reviewer decides each restart ([`restart`], 489 T98). The
// walk never offers a held tree's task, so 486 T09 and T16 waited on the session's hand brief (2026-12-14).
//
// LABELS: the knob's default `session` is the rule before it (a runner-started run-list builder is a new kind of dispatch no
// live run has measured); [`RETRY_S`] is a GUESS knob, and the heads that release a back-off at once are a decision (unmeasured):
// a memory refusal clears with no commit, so it waits the minute.

use std::path::{Path, PathBuf};

use l7r_lane::lane_wake::silent::repair_of;
use l7r_lane::lane_wake::{agent, INFO};
use l7r_lane::pool_hold::run::Run;
use l7r_queue::builder_queue::{Idle, Verdict};
use serde_json::{json, Value};

use super::builder::{brief_as, command, FIELD};
use super::{cache_flags, outputs};
use crate::{log, moves};

// The move a run-list dispatch logs; `make builder-brief` refuses a hand brief of its task while its builder lives (477 T484).
pub const DISPATCHED: &str = l7r_gate_task_base::run_held::DISPATCHED;
// The move a run-list builder's end logs, once.
pub const ENDED: &str = l7r_gate_task_base::run_held::ENDED;
// The move a refused brief or a failed start logs: that task is not tried again under that run list.
pub const REFUSED: &str = l7r_queue::builder_queue::policy::run::RUNNER_REFUSED;
// The move the run list's landing logs, once a branch.
pub const LANDED: &str = "run-landed";
// The move recording a run list's names as a sweep saw them (477 T468).
pub const LISTED: &str = "run-listed";
// The `why` of the `owed` lines this module writes.
pub const WHY: &str = "run";
// The branches the run list's landing is said on, in order.
pub const BRANCHES: [&str; 2] = ["develop", "origin/main"];
// GUESS knob (`LANE_RUN_RETRY_S`, 477 T453): how long a refused run-list task is held back before its brief is tried again, where
// [`heads`] have not moved. A minute is twelve polls: a refusal's brief runs `make builder-brief` once a minute, not every poll,
// and a memory refusal (07:42:51Z, 477 T450) is asked again well inside a builder's minutes.
// PROCESS: GUESS
pub const RETRY_S: f64 = 60.0;

// GUESS knob (477 T522, [`resume`]): how many times the runner briefs a run-list task again in the tree it still holds after
// its builder stopped there with the work uncommitted, unreviewed; past it each restart is a reviewer's to decide ([`restart`],
// 489 T98). Two: 486 T09 and 486 T16 each needed one fresh builder (2026-12-14).
// PROCESS: GUESS
pub const RESUMES: usize = 2;

// The run list's next task as `make builder-next` would hand it a free tree now: its name and its `make builder-brief` command,
// where the run list stands and the pick is one of its tasks; none otherwise. A task `back` names (`477 T446`, [`held_back`]) is
// passed over as the handout's refusal is.
#[must_use]
pub fn pick(common: &Path, back: &[String]) -> Option<(String, String)> {
    let run = l7r_lane::pool_hold::run::read(common)?;
    let held = |p: &l7r_queue::handout::Pick| holds(back, p);
    of_verdict(crate::offer::free_verdict(common, &held), &run)
}

// Whether the names `back` ([`held_back`]) hold back the pick `p`: a task by its `<feature> <task>`, a lane repair by its own name
// `<feature> <tasks> (repair <id>)` (477 T482), never by its task's - nor its task by the repair's.
#[must_use]
pub fn holds(back: &[String], p: &l7r_queue::handout::Pick) -> bool {
    if p.repair {
        let name = format!("{} {} (repair ", p.key, p.tasks.join(","));
        return back.iter().any(|b| b.starts_with(&name));
    }
    p.tasks
        .iter()
        .any(|t| back.contains(&format!("{} {t}", p.key)))
}

// What [`held_back`] compares: the coordinator's `HEAD` and `staging`'s tip under `common`, as `git rev-parse` prints them (a name
// it cannot read printed as given, so an unread pair still compares equal).
#[must_use]
pub fn heads(common: &Path) -> String {
    let tree = crate::git::pool_tree(common);
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(&tree)
        .args(["rev-parse", "HEAD", "refs/heads/staging"])
        .output();
    out.map(|o| {
        String::from_utf8_lossy(&o.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
    .unwrap_or_default()
}

// THE BACK-OFF (477 T453, the module's doc): the tasks of the lane's `lines` whose last [`REFUSED`] move under the run list set at
// `run` is under `retry_s` old at `now` (epoch seconds) and names the same `heads` as now; the rest are briefed again.
#[must_use]
pub fn held_back(lines: &[Value], run: &str, now: f64, retry_s: f64, heads: &str) -> Vec<String> {
    let mut last: Vec<(&str, &Value)> = Vec::new();
    let refusals = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == REFUSED && l["run"] == run);
    for l in refusals {
        let task = l["task"].as_str().unwrap_or_default();
        last.retain(|(t, _)| *t != task);
        last.push((task, l));
    }
    last.into_iter()
        .filter(|(_, l)| {
            let at = l["utc"]
                .as_str()
                .and_then(l7r_base::iso::parse)
                .unwrap_or(0.0);
            now - at < retry_s && l["heads"] == heads
        })
        .map(|(t, _)| t.to_owned())
        .collect()
}

// The run list's pick of verdict `v` ([`listed`]), none for a verdict that is no idle one.
#[must_use]
pub fn of_verdict(v: Option<Verdict>, run: &Run) -> Option<(String, String)> {
    match v {
        Some(Verdict::Idle(i)) => listed(&i, run),
        _ => None,
    }
}

// The pick of `idle` where `run` lists it by name: the first unlisted task's brief, else the queue entry's. A LANE REPAIR the walk
// names (477 T482; the ranking keeps every one owed, listed or not, ahead of the list since 477 T493) is taken too, by its name
// `477 T455 (repair r492)` (`l7r_queue::builder_queue::policy::run::runner_name`), the walk's `, a FRESH builder` dropped -
// the session's offers pass it over as the runner's while it lives. WHY: on 2026-12-13 lane-446's per-task eject repairs
// r492-r498 were left to the session, which briefed them as builder subagents of its own, each waking it.
#[must_use]
pub fn listed(idle: &Idle, run: &Run) -> Option<(String, String)> {
    let (name, cmd) = match idle.unlisted.first() {
        _ if idle.pick.repair => (
            idle.tasks.trim_end_matches(", a FRESH builder").to_owned(),
            idle.command.clone(),
        ),
        Some(u) => (u.tasks.clone(), u.command.clone()),
        None => (idle.tasks.clone(), idle.command.clone()),
    };
    let ours = idle.pick.repair || run.place(&name).is_some();
    (ours && cmd.starts_with("make builder-brief ")).then_some((name, cmd))
}

// The marker a run-list builder carries (`L7R_LANE_AGENT`), from its task's name: `477 T416` -> `run-477-T416`, a repair's by its
// repair alone, `477 T455 (repair r492)` -> `run-477-r492`. WHY (477 T513): the marker names the builder's output file, and
// lane-468's fix-up r512 named its 43 tasks there, a file name past the file system's 255 bytes, so its builder never started.
#[must_use]
pub fn marker(name: &str) -> String {
    let mut words = name.split_whitespace();
    let feature = words.next().unwrap_or_default();
    let rest: Vec<&str> = words.collect();
    match rest.iter().position(|w| *w == "(repair") {
        Some(i) => {
            let repair = rest.get(i + 1).map_or("", |r| r.trim_end_matches(')'));
            format!("run-{feature}-{repair}")
        }
        None => format!("run-{feature}-{}", rest.join("-")),
    }
}

// The run-list builder's prompt: the block, then its task.
#[must_use]
pub fn prompt(block: &str, name: &str) -> String {
    format!(
        "{}\nTHE TASK: {name}, the run list's next task, started headless by the lane's runner (477 T416): no session reads your final message - your report file is the record. Its FOR THE SESSION field wakes the coordinator unless it is `nothing owed` or `none`, as does an end with nothing handed in or no report.\n",
        block.trim_end()
    )
}

// The report file the block's REPORT line names (`<git common dir>/l7r-reports/<file>.md`), under `common`.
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

// The `owed` line of the module, waking (`info` false) or not, and its `move` line, at `now`; the lines written.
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

// THE DISPATCH (the module's doc) of `pick` ([`pick`]'s) at `now`, where the run list stands: its brief run and its builder
// started, one [`DISPATCHED`] move; a brief refused or a start failed, a [`REFUSED`] move naming the [`heads`] it was refused
// under and the `step` it stopped at, after one `owed` line once the task has been refused past [`refused::FREE_S`] (497 T16; at the
// first refusal under that run list before, 477 T453) - a launch's end, its tree released or kept, is said each time (477 T613,
// [`launch`]) - written [`INFO`] since 477 T486: the runner tries it again itself, so it is summed up at the next wake and wakes no one. `env`
// names the programs (`super::PROGRAM`, `super::builder::SHELL`); none under a test with no program named (`super::program`).
// The lines written.
#[must_use]
pub fn next(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    pick: Option<(String, String)>,
) -> Vec<Value> {
    let (Some((name, cmd)), Some(run)) = (pick, l7r_lane::pool_hold::run::read(common)) else {
        return Vec::new();
    };
    let Some(program) = super::program(env, crate::gate::exe().is_none()) else {
        return Vec::new();
    };
    // 489 T60: a lane repair is dispatched by one path - passed over while the path that filed it dispatches it, and once that has
    // (`pick` was read before either); the next sweep's walk reads it as the runner's
    let turn = repair_of(&name).map(|r| (r, one_path::turn(common, r, 0.0)));
    if let Some((r, held)) = &turn {
        if held.is_none()
            || l7r_queue::builder_queue::repairs::runner_owned(common)
                .iter()
                .any(|o| o == r)
        {
            return Vec::new();
        }
    }
    let unstarted = |u: launch::Unlaunched| {
        let why = u.why;
        let mut mv = json!({"move": REFUSED, "task": name, "run": run.utc, "said": why, "heads": heads(common), "step": u.step});
        if u.step == launch::LAUNCH {
            mv["tries"] = json!(launch::TRIES);
        }
        if let Some(t) = &u.released {
            mv["released"] = json!(t.to_string_lossy());
        }
        // 477 T613: a launch's end (its tree released or kept) is said every time; 497 T16: a brief's refusal once, past the bound
        let stood = if u.step == launch::BRIEF {
            let Some(minutes) = refused::minutes_owed(common, env, now, (&run.utc, &name)) else {
                return log::append(common, now, moves::MOVE, &mv)
                    .map(|()| log::read(common).last().cloned().into_iter().collect())
                    .unwrap_or_default();
            };
            mv[refused::TOLD] = json!(true);
            format!("has started no builder in {minutes:.0} minutes")
        } else {
            "did not start a builder".to_owned()
        };
        let line = format!("lane: the runner's brief of the run list's {name} {stood} - {why}; it tries it again a minute on, or at once once staging or the coordinator's HEAD moves; brief it by hand: {cmd}");
        let owed = json!({"why": WHY, "task": name, "line": line, INFO: true});
        said(common, now, &owed, &mv)
    };
    // 477 T611: the task's briefing lock held from before its brief to after its dispatch line - a hand brief of it between the
    // two (485 T126's at 08:44:28Z, 2026-12-16) is refused (`run_held::enter`); let go when this returns
    let briefing = l7r_gate_task_base::run_held::briefing(common, &name, std::process::id());
    // 497 T72: ...and while a hand brief of it, or another command, has that lock, none is started
    if briefing.missed() {
        return unstarted(launch::Unlaunched::brief(resume::MISSED.to_owned()));
    }
    let mv = match started(common, env, &program, (&name, &cmd), "") {
        Ok(mv) => mv,
        Err(why) => return unstarted(why),
    };
    dispatched(common, now, mv, &run.utc)
}

// The brief `cmd` of the run list's `name` run ([`brief_as`]) and its builder started in the block's tree as `program` on
// [`prompt`], `then` (a RESUME line, [`resume`]) after it: the [`DISPATCHED`] move's fields but its `run` - its brief command kept
// (`cmd`, 477 T522: the runner's brief of it again) - or why none started, at which step: a launch that started nothing tried
// once more, then the tree the brief took released, but one its task held before the brief, a resume's or one a live builder
// works under this very hold ([`launch`], 477 T613, 489 T60).
fn started(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    program: &str,
    (name, cmd): (&str, &str),
    then: &str,
) -> Result<Value, launch::Unlaunched> {
    // 499 T26: the account chosen before the brief takes a tree, so a refused one (every key spent) holds none
    let account = super::account::at_dispatch(common, env)
        .map_err(|why| launch::Unlaunched::brief(format!("refused: {why}")))?;
    let before = launch::held(common);
    let (block, tree) = brief_as(common, env, cmd, None)
        .map_err(|why| launch::Unlaunched::brief(format!("refused: {why}")))?;
    let mark = marker(name);
    let mut argv = command(program);
    argv.extend(cache_flags(env("HOME").as_deref(), &tree, false));
    let fed = format!("{}{then}", prompt(&block, name));
    // 477 T556: launched under the pool's turn, refused where a live builder the runner launched works the tree
    let go = || super::alone::start(common, &tree, &mark, &argv, (&fed, &account));
    // tried once more where the first started nothing
    let sent = match go().or_else(|first| go().map_err(|second| (first, second))) {
        Ok(sent) => sent,
        Err((first, second)) => {
            let own = [&first, &second]
                .iter()
                .any(|u| launch::own_hold(common, &tree, u));
            let kept = launch::kept(!then.is_empty(), before.contains(&tree), own);
            let at = (block.as_str(), tree.as_path());
            return Err(launch::unlaunched(common, env, at, (&first, &second), kept));
        }
    };
    let report = report_of(common, &block).map(|p| p.to_string_lossy().into_owned());
    Ok(
        json!({"move": DISPATCHED, "task": name, "pid": sent.pid, "agent_log": sent.log.to_string_lossy(), FIELD: tree.to_string_lossy(), "marker": mark, "report": report, "cmd": cmd}),
    )
}

// The [`DISPATCHED`] move `mv` under the run list set at `run` written at `now`; the line written.
fn dispatched(common: &Path, now: &str, mut mv: Value, run: &str) -> Vec<Value> {
    mv["run"] = json!(run);
    log::append(common, now, moves::MOVE, &mv)
        .map(|()| log::read(common).last().cloned().into_iter().collect())
        .unwrap_or_default()
}

// The [`DISPATCHED`] moves of `lines` no [`ENDED`] move answers (by its output file).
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

// Whether a run-list builder the runner started, or a reviewer of a restart (489 T98), still lives (`proc`, the `/proc` read): the runner's idle clock holds while one
// does, so its end is read (`runner::work`).
#[must_use]
pub fn in_flight(common: &Path, proc: &Path) -> bool {
    let lines = log::read(common);
    open(&lines).iter().any(|d| lives(proc, d)) || restart::in_flight(&lines, proc)
}

// Whether the builder of dispatch line `d` lives.
fn lives(proc: &Path, d: &Value) -> bool {
    let marker = d["marker"].as_str().unwrap_or_default();
    agent::lives(proc, d["pid"].as_u64().unwrap_or(0), marker)
}

// What a run builder's report `text` owes the session: none where its STATE says it handed in (or stopped before building) and its
// FOR THE SESSION field says nothing - `nothing owed`, `none`, or a blank heading with no item under it (477 T486); else its items
// ([`session_of`]), or what is missing.
#[must_use]
pub fn owes(text: Option<&str>) -> Option<String> {
    let Some(text) = text else {
        return Some("it wrote no report".to_owned());
    };
    let state = text
        .lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix("STATE:").map(str::trim))
        .unwrap_or_default();
    let session = session_of(text);
    let handed = state.contains("handed in") || state.contains("stopped before building");
    let nothing = |s: &str| s.starts_with("nothing owed") || s.trim_end_matches('.') == "none";
    match session.as_deref() {
        Some(s) if handed && nothing(s) => None,
        Some(s) if handed => Some(format!("FOR THE SESSION: {s}")),
        Some(s) => Some(format!("STATE: {state} - FOR THE SESSION: {s}")),
        None => Some(format!(
            "its report has no FOR THE SESSION line (STATE: {state})"
        )),
    }
}

// The FOR THE SESSION field of report `text`, none where it has no such heading: the heading's own words, or where it stands blank
// the lines under it (a leading `- ` or `* ` cut), up to a blank line past them or the next field's heading (`CANDIDATES:`), joined
// by ` | ` - `none` where there are none. WHY (477 T486): 9 of the trial's 11 waking ends of 2026-12-13 bulleted their items under a
// blank heading, and the wake's line read `FOR THE SESSION:` with nothing after it (`477-t459-run-list-wakes`).
fn session_of(text: &str) -> Option<String> {
    let mut lines = text.lines().map(str::trim);
    let own = lines
        .find_map(|l| l.strip_prefix("FOR THE SESSION:"))?
        .trim();
    if !own.is_empty() {
        return Some(own.to_owned());
    }
    let heading = |l: &str| {
        l.split_once(':').is_some_and(|(h, _)| {
            !h.is_empty() && h.chars().all(|c| c.is_ascii_uppercase() || c == ' ')
        })
    };
    let items: Vec<&str> = lines
        .skip_while(|l| l.is_empty())
        .take_while(|l| !l.is_empty() && !heading(l))
        .map(|l| l.trim_start_matches(['-', '*']).trim())
        .collect();
    Some(if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(" | ")
    })
}

// THE END (the module's doc): each run-list builder the runner started whose process no longer lives (`proc`), read from its
// report at `now` - one `owed` line, waking only where [`owes`] says so, and one [`ENDED`] move. One that owes and stopped in the
// tree its task still holds is BRIEFED AGAIN there ([`resume::again`], 477 T522; `env` names the program), its line then waking
// no one. The lines written.
#[must_use]
pub fn ended(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    let lines = log::read(common);
    let mut made = Vec::new();
    let mut entries: Option<Vec<String>> = None;
    for d in open(&lines).into_iter().filter(|d| !lives(proc, d)) {
        let name = d["task"].as_str().unwrap_or_default();
        let out = d["agent_log"].as_str().unwrap_or_default();
        // 494 T49: one the session stopped owes nothing, and is neither briefed again nor reviewed
        if let Some(s) = stop::of(&lines, d) {
            let (fields, mv) = stop::end(d, s);
            made.extend(said(common, now, &fields, &mv));
            continue;
        }
        let mut report = d["report"].as_str().unwrap_or_default().to_owned();
        // 477 T543: a report written before this builder started is another's of the same name, never its own
        let stale = super::reap::written(&report).is_some_and(|t| t < started_at(d));
        let text = (!report.is_empty() && !stale)
            .then(|| std::fs::read_to_string(&report).ok())
            .flatten();
        let mut owed = if stale {
            Some(STALE.to_owned())
        } else {
            owes(text.as_deref())
        };
        // 477 T543: a repair's builder that ends with its entry still open handed nothing in, whatever its report says
        let empty = repair_of(name).filter(|r| {
            entries
                .get_or_insert_with(|| {
                    l7r_queue::builder_queue::repairs::open(common)
                        .into_iter()
                        .map(|e| e.id)
                        .collect()
                })
                .iter()
                .any(|e| e == r)
        });
        let before = empty.map_or(0, |r| {
            lines
                .iter()
                .filter(|l| l["event"] == moves::MOVE && l["move"] == ENDED && l["empty"] == r)
                .count()
        });
        let early = early::held(common, now, name, text.as_deref()); // 499 T73: held off, not briefed again at once
        let again = match owed {
            Some(_) if !early => resume::again(common, env, now, (&lines, d), text.as_deref()),
            _ => resume::Again::No,
        };
        let (rebriefed, note) = again.said();
        if let resume::Again::Started(_, kept) = &again {
            report.clone_from(kept);
        }
        owed = owed.map(|o| format!("{o}{note}"));
        let report = report.as_str();
        // 477 T509: a builder the runner ended past its report ([`outlived`]) - said in its line; 477 T515: one it ended for its
        // silence said so instead (its task briefed again by [`resume::again`] as any owing end is)
        // 494 T90: one it ended on its final message says that
        let by_runner = |why: Option<&str>| {
            lines.iter().any(|l| {
                l["event"] == moves::MOVE
                    && l["move"] == super::reap::REAP
                    && l["agent_log"] == out
                    && why.is_none_or(|w| l["why"] == w)
            })
        };
        let reaped = if super::silent::reaped_silent(&lines, out) {
            format!("; {}", super::silent::ENDED_SILENT)
        } else if by_runner(Some(super::finished::FINAL)) {
            format!("; {}", super::finished::ENDED_FINAL)
        } else if by_runner(Some(report::OVERDUE)) {
            format!("; {}", report::ENDED_OVERDUE)
        } else if by_runner(None) {
            format!("; {ENDED_BY_RUNNER}")
        } else {
            String::new()
        };
        let tree = d[FIELD].as_str().unwrap_or_default();
        let stalled = empty.filter(|_| before > 0);
        let line = match (&owed, empty) {
            // 477 T543: the second empty end of one repair is a stall, said whatever this end's report says
            _ if stalled.is_some() => format!(
                "lane: STALLED - the runner's builders of {name} ended {} times with repair {} still open - nothing handed in (this end: {}; its report {report}; {}; its tree {tree}{reaped}); the runner briefs it again each time: read the reports, then mend it, brief it by hand or close it (make repair-moot R={} REASON=)",
                before + 1,
                empty.unwrap_or_default(),
                owed.as_deref().unwrap_or("it said it handed in, nothing owed"),
                outputs(out),
                empty.unwrap_or_default()
            ),
            (None, Some(r)) => format!("lane: the runner's run-list builder for {name} said it handed in, nothing owed, but its repair {r} is still open - nothing handed in (its report {report}{reaped})"),
            (None, None) => format!("lane: the runner's run-list builder for {name} handed in, nothing owed (its report {report}{reaped})"),
            (Some(o), _) => format!(
                "lane: the runner's run-list builder for {name} ended - {o} (its report {report}; {}; its tree {tree}{reaped})",
                outputs(out)
            ),
        };
        let mut fields = json!({"why": WHY, "task": name, "line": line});
        if stalled.is_none() && (owed.is_none() || rebriefed) {
            fields[INFO] = json!(true);
        }
        let mut mv = json!({"move": ENDED, "task": name, "agent_log": out, "owes": owed.is_some()});
        if let Some(r) = empty {
            mv["empty"] = json!(r);
        }
        made.extend(said(common, now, &fields, &mv));
    }
    made
}

// What a run builder's end owes where its report file was written before it started (477 T543).
pub const STALE: &str = "its report predates its start, another builder's of the same name, so it wrote none of its own";

// When the builder of dispatch line `d` started, in epoch seconds: its line's `utc`, 0 where unread.
fn started_at(d: &Value) -> f64 {
    d["utc"]
        .as_str()
        .and_then(l7r_base::iso::parse)
        .unwrap_or(0.0)
}

// The names of `run`: its listed tasks, then the follow-ups joined.
fn names(run: &Run) -> Vec<String> {
    run.tasks.iter().chain(&run.joined).cloned().collect()
}

// The listed tasks `names` (follow-ups joined included) by feature: `477 T416` read as (`477`, `T416`); a repair's id skipped.
fn by_feature(names: &[String]) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let tasks = names
        .iter()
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

// The ids ticked in feature `feature`'s `specs/<feature>-*` files (its tasks.md, its parts and its archive) on `branch` under
// `common`: one `git grep`, as `l7r_lane::wait_for` reads a line there; none where git cannot run.
fn ticked_ids(common: &Path, branch: &str, feature: &str) -> Vec<String> {
    // either layout (498 T03)
    let specs = l7r_gate_core::spec_dir::pathspecs_of(feature);
    let out = std::process::Command::new("git")
        .arg("--git-dir")
        .arg(common)
        .args([
            "grep",
            "-h",
            "-o",
            "-E",
            r"^- \[[xX]\] T[^ ]+",
            branch,
            "--",
        ])
        .args(&specs)
        .output();
    let Ok(out) = out else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_once(']').map(|(_, id)| id.trim().to_owned()))
        .collect()
}

// Whether every task of `tasks` of feature `feature` has its box ticked on `branch` under `common` ([`ticked_ids`]).
#[must_use]
pub fn ticked_on(common: &Path, branch: &str, feature: &str, tasks: &[String]) -> bool {
    let ids = ticked_ids(common, branch, feature);
    tasks.iter().all(|t| ids.contains(t))
}

// EVERY RUN LIST SEEN (477 T468): each run list's names by its `utc`, in the order first seen - each [`LISTED`] move of the
// lane's `lines`, its last names standing for its list - and `standing`'s own names over them.
#[must_use]
pub fn lists(lines: &[Value], standing: Option<&Run>) -> Vec<(String, Vec<String>)> {
    let recorded = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == LISTED)
        .map(|l| {
            let words = l["tasks"].as_array().into_iter().flatten();
            let names = words.filter_map(|t| t.as_str().map(str::to_owned));
            (
                l["run"].as_str().unwrap_or_default().to_owned(),
                names.collect(),
            )
        });
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for (utc, names) in recorded.chain(standing.map(|r| (r.utc.clone(), names(r)))) {
        match out.iter_mut().find(|(u, _)| *u == utc) {
            Some(slot) => slot.1 = names,
            None => out.push((utc, names)),
        }
    }
    out
}

// THE RUN LIST LANDED (the module's doc): once a branch of [`BRANCHES`] and a run list (its `utc`), where every listed task is
// ticked there, one `owed` line - waking only for the standing list on `develop`, else written `info` (477 T546) - and a
// [`LANDED`] move at `now`; the lines written. EVERY LIST SEEN IS OWED ITS LANDING (477 T468): the standing list's names are recorded, a [`LISTED`] move, where the lane's log does not hold them as they stand,
// and each list so recorded ([`lists`]) is said as it lands, set again or cleared since or not - each feature's ticks read once
// a branch ([`ticked_ids`]), however many lists wait. WHY: `landed` read the standing list alone, so the list of
// 2026-12-13T04:52:52Z (19 tasks), set again at 09:02:53Z with 17 settled, never had its `run-landed` line (477 T459's record).
#[must_use]
pub fn landed(common: &Path, now: &str) -> Vec<Value> {
    let standing = l7r_lane::pool_hold::run::read(common);
    let lines = log::read(common);
    if let Some(r) = &standing {
        let held = lists(&lines, None).contains(&(r.utc.clone(), names(r)));
        let mv = json!({"move": LISTED, "run": r.utc, "tasks": names(r)});
        let _ = held || log::append(common, now, moves::MOVE, &mv).is_ok();
    }
    let mut ticks: Vec<((&str, String), Vec<String>)> = Vec::new();
    let mut made = Vec::new();
    for (utc, names) in lists(&lines, standing.as_ref()) {
        let groups = by_feature(&names);
        for branch in BRANCHES {
            let said_before = lines.iter().any(|l| {
                l["event"] == moves::MOVE
                    && l["move"] == LANDED
                    && l["run"] == utc.as_str()
                    && l["on"] == branch
            });
            if groups.is_empty() || said_before {
                continue;
            }
            let settled = groups.iter().all(|(f, ts)| {
                let key = (branch, f.clone());
                let at = ticks.iter().position(|(k, _)| *k == key);
                let at = at.unwrap_or_else(|| {
                    ticks.push((key, ticked_ids(common, branch, f)));
                    ticks.len() - 1
                });
                ts.iter().all(|t| ticks[at].1.contains(t))
            });
            if !settled {
                continue;
            }
            let n: usize = groups.iter().map(|(_, ts)| ts.len()).sum();
            let line = if standing.as_ref().is_some_and(|r| r.utc == utc) {
                format!("lane: the run list set {utc} is ticked whole on {branch} ({n} tasks) - make pool-run lists it; a new list, CLEAR=1 or make pool-resume ends it")
            } else {
                format!("lane: the run list set {utc} (set again since) is ticked whole on {branch} ({n} tasks)")
            };
            let mut owed = json!({"why": WHY, "line": line, "on": branch});
            // 477 T546: only the standing list's first landing (develop, `BRANCHES[0]`) asks the session for its next list; a list
            // set again since, or its landing again on `origin/main`, asks nothing - written `info`, no wake
            if !(standing.as_ref().is_some_and(|r| r.utc == utc) && branch == BRANCHES[0]) {
                owed[INFO] = json!(true);
            }
            let mv = json!({"move": LANDED, "run": utc, "on": branch, "tasks": n});
            made.extend(said(common, now, &owed, &mv));
        }
    }
    made
}

// Why a run-list builder whose report is written is reaped (477 T509), its `reap` move's `why`.
pub const REPORTED: &str = "its report is written";
// Why a run-list builder whose task was withdrawn in its tree is reaped with no grace (477 T693), its `reap` move's `why`.
pub const WITHDRAWN: &str = "its task is withdrawn";

// The words a run-list builder's end line adds where the runner ended it ([`outlived`], 477 T509).
pub const ENDED_BY_RUNNER: &str = "its process outlived its report and the runner ended it";

// THE REAP OF A RUN-LIST BUILDER THAT OUTLIVES ITS REPORT (477 T509, as `super::reap` reaps the lane's own agents, 477 T05): each
// builder the runner started ([`open`]) that still lives (`proc`) and whose report file is written - or whose output holds its
// final message (`super::reap::ran_out`, 477 T12) - ended by `super::reap::Sweep::end` past `grace` after the later of that write
// and its output's, its `reap` moves keyed by its output file; its end is then read by [`ended`], whose line says so
// ([`ENDED_BY_RUNNER`]). WHY: session 59455a97 (`claude -p`, BUILDER-BRIEF 485 T17, b1) wrote its report at 13:07Z 2026-12-13 and
// lived on 4 h 46 min, held by the host's `memwatch` Stop hook's waiter (a 5 s loop up to 86,400 s) - its tree held, its end never
// read, and the stall watchdog marking it on the GM's pane. A report counts only where its builder is finished ([`report`], 497
// T22: handed in, or it says it stops; else it is a draft), and a live `make` of its own holds the end up to a bound, past which
// the two are ended; quiet the grace (`LANE_AGENT_REAP_S`, 900 s, a GUESS knob), it leaves nothing of its work. One whose task is withdrawn in its tree
// since its start (a `withdrawn` line of the pool's log) and whose report is written is ended with no grace, [`WITHDRAWN`] (477
// T693: 477 T687's builder lived 15 minutes past its withdrawal while the handout took its tree four times). The move lines written.
#[must_use]
pub fn outlived(common: &Path, now: &str, proc: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = l7r_base::iso::parse(now) else {
        return Vec::new();
    };
    let lines = log::read(common);
    let reaped: Vec<&Value> = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == super::reap::REAP)
        .collect();
    let sweep = super::reap::Sweep {
        common,
        now,
        clock,
        proc,
        grace,
        reaped: &reaped,
    };
    // 477 T693: a builder whose task is withdrawn in its tree and whose report is written is ended with no grace
    let at_once = super::reap::Sweep {
        grace: 0.0,
        ..sweep
    };
    let pool = withdrawals(common);
    let mut made = Vec::new();
    let live = open(&lines)
        .into_iter()
        .filter(|d| lives(proc, d))
        .filter_map(|d| Some((u32::try_from(d["pid"].as_u64()?).ok()?, d)));
    for (pid, d) in live {
        let out = d["agent_log"].as_str().unwrap_or_default();
        let path = d["report"].as_str().unwrap_or_default();
        // 477 T543: a report older than its builder's start is another's: r526's three builders were each ended 900 s in by r525's
        let reported = super::reap::written(path).filter(|t| *t >= started_at(d));
        if let (Some(r), Some(w)) = (reported, withdrawn_at(&pool, d)) {
            made.extend(at_once.end(pid, (r.max(w), WITHDRAWN), out, ("agent_log", out)));
            continue;
        }
        let checks = reported.map(|_| report::checking(proc, d, clock));
        let written = reported.and_then(|t| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            match checks? {
                report::Checking::Waits => None,
                _ if report::finished(&log::pool(common), d, &text) => Some((t, REPORTED)),
                report::Checking::Overdue => Some((t, report::OVERDUE)),
                report::Checking::No => None,
            }
        });
        let Some(done) =
            written.or_else(|| super::reap::ran_out(d).map(|t| (t, super::reap::RAN_OUT)))
        else {
            continue;
        };
        let end = sweep.end(pid, done, out, ("agent_log", out));
        if end.is_some() && checks == Some(report::Checking::Overdue) {
            report::end_checks(proc, d);
        }
        made.extend(end);
    }
    made
}

// The `withdrawn` lines of the pool's log under `common` (`make builder-done ALREADY_BUILT=`'s, the task crate's
// `builder_done/withdrawn.rs`).
fn withdrawals(common: &Path) -> Vec<Value> {
    std::fs::read_to_string(common.join(l7r_base::names::POOL_LOG))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|l| l["event"] == "withdrawn")
        .collect()
}

// When the task of dispatch line `d` was withdrawn in its tree, in epoch seconds: the last of `pool`'s withdrawals there since
// the builder started (one tree, one launched builder: 477 T556); none where none was.
fn withdrawn_at(pool: &[Value], d: &Value) -> Option<f64> {
    let start = started_at(d);
    pool.iter()
        .filter(|l| l["tree"] == d[FIELD])
        .filter_map(|l| l["utc"].as_str().and_then(l7r_base::iso::parse))
        .filter(|t| *t >= start)
        .reduce(f64::max)
}

// The run list's sweep at `now`: its [`ends`], then its [`handouts`], as a test asks them one after the other; the lines written.
#[must_use]
pub fn sweep(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    let mut made = ends(common, env, now, proc);
    made.extend(handouts(common, env, now));
    made
}

// THE ENDS ([`beside`]'s first thread) at `now`: each of the runner's builders whose final message stands ended, whatever the
// knobs say (494 T90, `super::finished`), and what follows a repair builder's end made (`moves::ended`); then, where the `run-dispatch` knob is `runner`, each builder that outlives its report
// ended ([`outlived`], 477 T509) and each ended builder read, one that owes briefed again. `proc` is `/proc`; `env` names the
// programs, the home of the transcripts and the graces.
#[must_use]
pub fn ends(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    use super::finished;
    let home = PathBuf::from(env("HOME").unwrap_or_default());
    let stood = crate::locks::knob(env, finished::KNOB, finished::FINAL_S);
    let stood = stood.unwrap_or(finished::FINAL_S);
    let mut made = finished::reap(common, now, proc, &home, stood);
    made.extend(moves::ended(common, env, now, proc));
    if !l7r_lane::tiers::run_dispatches(common) {
        return made;
    }
    made.extend(outlived(common, now, proc, super::reap::grace(env)));
    // 489 T98: the restart reviews asked before this sweep read first, then the ends that ask new ones
    made.extend(restart::sweep(restart::At { common, env, now }, proc));
    made.extend(ended(common, env, now, proc));
    made
}

// THE HANDOUTS ([`beside`]'s second thread) at `now`, where the `run-dispatch` knob is `runner`: the landing said, then the listed
// tasks dispatched ([`dispatch_all`]), one whose builder's end is not read yet ([`open`]) left to the [`ends`], which may brief it
// again.
#[must_use]
pub fn handouts(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Vec<Value> {
    if !l7r_lane::tiers::run_dispatches(common) {
        return Vec::new();
    }
    let mut made = landed(common, now);
    let retry_s = crate::locks::knob(env, "LANE_RUN_RETRY_S", RETRY_S).unwrap_or(RETRY_S);
    // 499 T10: at the weekly soft cap the runner pauses the pool itself, once
    made.extend(soft_cap::at_cap(common, env, now));
    // 477 T751: a wind-down briefs no listed task, its ends and landings still read
    if l7r_lane::lane_hold::winding(common).is_some() {
        return made;
    }
    // the light builders' places too, their trees made as they are first taken (497 T07)
    let most = l7r_base::builder_pool::read(common).len() + l7r_base::builder_pool::lights();
    made.extend(dispatch_all(
        common,
        env,
        (now, retry_s),
        &|back| pick(common, &[back, &unread(common)].concat()),
        most,
    ));
    // 489 T73: what is left to start read once the free trees are filled
    made.extend(dry::said(common, now, l7r_base::builder_pool::lights()));
    made
}

// The names of the run-list builders whose end no [`ENDED`] move has said ([`open`]), at work or just gone.
#[must_use]
pub fn unread(common: &Path) -> Vec<String> {
    open(&log::read(common))
        .iter()
        .filter_map(|d| d["task"].as_str().map(str::to_owned))
        .collect()
}

// A pick of the run list given the names held back: its name and its brief command ([`pick`]'s).
pub type Picker<'a> = &'a dyn Fn(&[String]) -> Option<(String, String)>;

// EVERY FREE TREE BRIEFED (477 T453): [`next`] of `pick`'s pick (given the tasks [`held_back`] at `now` with `retry_s`) again and
// again while it dispatches, at most `most` times (the pool's trees); a refusal, or no pick, ends it, the next sweep going on.
#[must_use]
pub fn dispatch_all(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (now, retry_s): (&str, f64),
    pick: Picker<'_>,
    most: usize,
) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::read(common) else {
        return Vec::new();
    };
    let at = l7r_base::iso::parse(now).unwrap_or(0.0);
    let mut made = Vec::new();
    for _ in 0..most {
        let back = held_back(&log::read(common), &run.utc, at, retry_s, &heads(common));
        let got = next(common, env, now, pick(&back));
        let dispatched = got.last().is_some_and(|l| l["move"] == DISPATCHED);
        made.extend(got);
        if !dispatched {
            break;
        }
    }
    made
}

// `work` (the runner's loop, `crate::runner::work_cli`'s) run with [`beside`]'s threads, two every `poll_s`, stopped and joined
// before `work`'s end is returned and acted on (the runner's `exec` onto a moved tool would drop a brief half made) (477 T453).
pub fn with_beside<T>(common: &Path, poll_s: f64, work: impl FnOnce() -> T) -> T {
    with_beside_as(common, &|k: &str| l7r_base::env::opt(k), poll_s, work)
}

// The runner's environment as its sweeps' threads read it.
pub type Env<'a> = &'a (dyn Fn(&str) -> Option<String> + Sync);

// [`with_beside`] with its environment `env` given (a test's knobs and stand-in programs). THE ENDS HAVE A THREAD OF THEIR OWN
// (494 T90): one sweep read the ends, then briefed the list's next tasks, so an end during a brief waited for it and every brief
// after it - of 457 ends from 2026-12-15 to 12-19, 81 stood unread over a minute, a launch standing 49 s into its sweep at the median
// and 131 s at the ninetieth percentile.
pub fn with_beside_as<T>(common: &Path, env: Env<'_>, poll_s: f64, work: impl FnOnce() -> T) -> T {
    // 477 T732: the runner's arenas capped before its sweeps' threads are started (`lane_base/src/arena.rs`)
    crate::arena::cap();
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            beside(poll_s, &stop, &|now| {
                let _ = ends(common, env, now, Path::new("/proc"));
            });
        });
        s.spawn(|| {
            beside(poll_s, &stop, &|now| {
                let _ = handouts(common, env, now);
            });
        });
        // 494 T91: the coordinating session's restart onto an update, looked for beside the step as the ends are
        s.spawn(|| {
            beside(super::respawn::CHECK_S, &stop, &|_| {
                let _ = super::respawn::sweep(common, env);
            });
        });
        let done = work();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        done
    })
}

// A SWEEP BESIDE THE BATCH STEP (477 T453, the module's doc): `sweep` given the time every `poll_s` until `stop` is set, read in
// tenths of a second between sweeps; a thread of the runner's own (`crate::runner::work_cli`), so a gate's minutes in the step
// hold no free tree idle and no end unread.
fn beside(poll_s: f64, stop: &std::sync::atomic::AtomicBool, sweep: &dyn Fn(&str)) {
    use std::sync::atomic::Ordering;
    let poll = std::time::Duration::from_secs_f64(poll_s.max(0.1));
    while !stop.load(Ordering::Relaxed) {
        sweep(&l7r_gate_core::record::repo::utc_now());
        // 477 T732: the sweep's parsed logs freed, their pages given back (`lane_base/src/arena.rs`)
        crate::arena::trim();
        let until = std::time::Instant::now() + poll;
        while std::time::Instant::now() < until && !stop.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
}

// 489 T73: the list running dry, said once
pub mod dry;
// 499 T73: a builder that stopped before building, its task held off
pub mod early;
// 477 T613: a launch that started no builder - its step, its one retry, its tree released
pub mod launch;
// 489 T60: one repair dispatched by one path, its turn
pub mod one_path;
// 497 T16: a brief refused, and for how long
pub mod refused;
// 497 T22: whether a builder is finished, or its report a draft
pub mod report;
// 489 T98: the restarts past the runner's own, each a fresh reviewer's to decide
pub mod restart;
// 494 T49: `make run-stop`, the session's stop of a run-list builder
pub mod stop;
// 477 T522: a run-list task briefed again in the tree its stopped builder left it
pub mod resume;
// 499 T10: the pool paused by the runner at the weekly soft cap
pub mod soft_cap;

#[cfg(test)]
mod tests;
