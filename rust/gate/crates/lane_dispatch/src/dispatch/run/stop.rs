// `make run-stop T= F= REASON=` (494 T49): THE SESSION'S STOP OF A RUN-LIST BUILDER. WHY: on 2026-12-19 496 T21 was held and the
// session, with no command to stop its builder, killed it; the runner read the end as a builder that stopped with no report, and
// briefed it again in its tree.
//
// THE STEPS, under the task's briefing lock (`run_held::turn`), so no resume or release of it runs meanwhile: the task held with the
// reason (`make pool-hold`'s hold, so no pick or resume offers it); one [`STOPPED`] move, written before the process ends so whoever
// reads the end reads it as the session's; the builder, every process under it and every process of its in its tree sent TERM, then
// KILL past [`TERM_S`]; and, all of them gone, the tree freed by `make builder-tree-release` where it holds no change, else kept.
// The runner's sweep then writes its end, [`end`]: no wake, no resume, and no attempt counted (`super::restart::attempts`).
//
// REFUSED, nothing written: no task, no feature or no reason of two words (exit 2); and (exit 1) a session the runner started, no
// run-list builder of the task whose end is unread, a tree no longer its task's (handed in: its end is the runner's to read), a
// hand-in under way (cut short, it could leave `staging` half written), or the briefing lock another command's past its wait.

use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_gate_task::builder_brief::run_held;
use l7r_gate_task::builder_tree::occupied;
use l7r_lane::lane_wake::{agent, INFO};
use serde_json::{json, Value};

use super::{launch, open, repair_of, resume, ENDED, WHY};
use crate::dispatch::builder::{descendants, handing_in, signal, Target, FIELD, SIGKILL, SIGTERM};
use crate::dispatch::outputs;
use crate::{log, moves};

// The move a stop logs, keyed by the builder's output file.
pub const STOPPED: &str = "run-stopped";
// GUESS knob (`LANE_RUN_STOP_TERM_S`): the seconds from the TERM to the KILL of a builder that ignores it; `claude -p` ends at once on TERM.
// PROCESS: GUESS
pub const TERM_S: f64 = 10.0;

const USAGE: &str = "lane: make run-stop T=<task, or its repair's r<n>> F=<feature> REASON=\"<why it is stopped, two words or more>\"\n";

fn text<'a>(l: &'a Value, key: &str) -> &'a str {
    l[key].as_str().unwrap_or_default()
}

// The session's stop of the builder of dispatch `d` in `lines`, if it was stopped.
#[must_use]
pub fn of<'a>(lines: &'a [Value], d: &Value) -> Option<&'a Value> {
    lines.iter().find(|l| {
        l["event"] == moves::MOVE && l["move"] == STOPPED && l["agent_log"] == d["agent_log"]
    })
}

// The end of dispatch `d`, stopped by `s`: its `owed` line, waking no one, and its [`ENDED`] move.
#[must_use]
pub fn end(d: &Value, s: &Value) -> (Value, Value) {
    let (name, reason) = (text(d, "task"), text(s, "reason"));
    let out = text(d, "agent_log");
    let line = format!(
        "lane: the runner's run-list builder for {name} was stopped by the session - {reason} ({})",
        outputs(out)
    );
    (
        json!({"why": WHY, "task": name, "line": line, INFO: true}),
        json!({"move": ENDED, "task": name, "agent_log": out, "owes": false, "stopped": reason}),
    )
}

// `make run-stop` in the clone of `common` at `now`, its `T=`, `F=` and `REASON=` read from `env`, `proc` the `/proc` read (the
// module's doc).
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str, proc: &Path) -> Reply {
    let var = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    let (task, feature, reason) = (var("T"), var("F"), var("REASON"));
    let reply = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    if task.is_empty() || feature.is_empty() || !l7r_base::escape::enough(&reason) {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    match stopped(common, env, (now, proc), (&feature, &task, &reason)) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => {
            let line = format!("lane: {feature} {task} not stopped - {why}\n");
            reply(String::new(), line, 1)
        }
    }
}

// The last dispatch of `task` (an id, or its repair's) of `feature` in `lines` whose end is unread.
fn dispatch<'a>(lines: &'a [Value], feature: &str, task: &str) -> Option<&'a Value> {
    open(lines).into_iter().rfind(|d| {
        let name = text(d, "task");
        let mut words = name.split_whitespace();
        let ours = words.next() == Some(feature);
        ours && match repair_of(name) {
            Some(r) => r == task,
            None => words.any(|ids| ids.split(',').any(|i| i == task)),
        }
    })
}

// The stop carried out, and the line saying what became of the builder and its tree.
//
// # Errors
//
// Why nothing was stopped (the module's doc), or that its processes outlived the KILL, its tree then held.
fn stopped(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (now, proc): (&str, &Path),
    (feature, task, reason): (&str, &str, &str),
) -> Result<String, String> {
    if agent::started_by(env(agent::ENV).as_deref()) {
        return Err("the coordinating session alone stops a run-list builder".to_owned());
    }
    let none = || {
        "no run-list builder of it is at work (make pool-hold holds a task no builder has)"
            .to_owned()
    };
    let lines = log::read(common);
    let name = text(dispatch(&lines, feature, task).ok_or_else(none)?, "task").to_owned();
    let ids: Vec<String> = name
        .split_whitespace()
        .nth(1)
        .into_iter()
        .flat_map(|i| i.split(',').map(str::to_owned))
        .collect();
    let by = (run_held::STOPS, run_held::TURN_WAIT_S);
    let _turn = run_held::turn(common, proc, (feature, &ids), by)?;
    // read again under the lock: a resume may have ended the one read before it and started the next
    let lines = log::read(common);
    let d = dispatch(&lines, feature, task).ok_or_else(none)?;
    let tree = PathBuf::from(text(d, FIELD));
    if !resume::holds(common, d) {
        return Err(format!(
            "its tree {} is no longer its task's: it handed in, and the runner reads its end",
            tree.display()
        ));
    }
    let marker = text(d, "marker");
    let pid = d["pid"].as_u64().and_then(|p| u32::try_from(p).ok());
    let pid = pid.filter(|p| agent::lives(proc, u64::from(*p), marker));
    if pid.is_some_and(|p| handing_in(proc, &descendants(proc, p))) {
        return Err("its hand-in is under way: wait for its end".to_owned());
    }
    l7r_lane::pool_hold::set(common, &resume::hold_names(&name), reason, now)?;
    let mv = json!({"move": STOPPED, "task": name, "run": d["run"], "agent_log": d["agent_log"], "pid": d["pid"], "builder": d[FIELD], "reason": reason});
    log::append(common, now, moves::MOVE, &mv)?;
    let wait = crate::locks::knob(env, "LANE_RUN_STOP_TERM_S", TERM_S).unwrap_or(TERM_S);
    let left = ended(proc, pid, (&tree, marker), wait);
    if !left.is_empty() {
        return Err(format!("the stop is recorded and its task held, but its process(es) {left:?} outlived a KILL: its tree {} stays held", tree.display()));
    }
    let became = let_go(common, env, &tree, (feature, &ids.join(",")));
    let lift = resume::hold_names(&name).join(" ");
    Ok(format!("lane: the runner's builder of {name} stopped, its task held ({reason}); its tree {} {became}. To offer it again: make pool-hold CLEAR=1 TASKS=\"{lift}\"\n", tree.display()))
}

// The held tree `tree` of the tasks `ids` of `feature`, no builder left in it, freed where [`clean`]; what became of it. The task's
// briefing lock is the caller's, so no brief takes the tree between the look and the release.
pub(super) fn let_go(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    tree: &Path,
    (feature, ids): (&str, &str),
) -> String {
    let hand = format!("make builder-tree-release T={ids} F={feature}");
    if !clean(tree) {
        return format!(
            "still held: it has changes git status lists; once they are kept or dropped: {hand}"
        );
    }
    match launch::release(common, env, &hand) {
        Ok(()) => "freed".to_owned(),
        Err(no) => format!("still held - its release refused: {no}"),
    }
}

// Whether git lists no change, tracked or new, in `tree`; one git cannot read is never clean.
fn clean(tree: &Path) -> bool {
    let mut c = std::process::Command::new("git");
    c.arg("-C").arg(tree).args(["status", "--porcelain"]);
    l7r_gate_core::spawn::output(&mut c).is_ok_and(|o| o.status.success() && o.stdout.is_empty())
}

// The builder's processes under `proc`: `pid` and every process under it, and each standing in its tree with its marker in its
// environment - a check it started that went on without it (489 T68) is under it no more.
pub(super) fn ours(proc: &Path, pid: Option<u32>, (tree, marker): (&Path, &str)) -> Vec<u32> {
    let mut all: Vec<u32> = pid.into_iter().collect();
    all.extend(pid.iter().flat_map(|p| descendants(proc, *p)));
    for (p, _) in occupied::standing(proc, tree) {
        if !all.contains(&p) && agent::lives(proc, u64::from(p), marker) {
            all.push(p);
        }
    }
    all
}

// Whether process `pid` runs under `proc`: a zombie, whose parent has yet to read its end, does not.
fn runs(proc: &Path, pid: u32) -> bool {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).unwrap_or_default();
    stat.rsplit_once(')')
        .is_some_and(|(_, rest)| !rest.trim_start().starts_with(['Z', 'X']))
}

// The builder's processes ([`ours`]) sent TERM, then KILL where one still runs `wait` seconds on, and waited for as long again:
// those that run still, none where all ended.
fn ended(proc: &Path, pid: Option<u32>, at: (&Path, &str), wait: f64) -> Vec<u32> {
    let mut all = ours(proc, pid, at);
    for sig in [SIGTERM, SIGKILL] {
        let group = pid.filter(|p| runs(proc, *p)).map(Target::Group);
        let each = all.iter().map(|p| Target::Process(*p));
        let targets: Vec<Target> = group.into_iter().chain(each).collect();
        signal(&targets, sig);
        let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(wait);
        loop {
            // one it started as it ended is its too
            for p in ours(proc, None, at) {
                if !all.contains(&p) {
                    all.push(p);
                }
            }
            all.retain(|p| runs(proc, *p));
            if all.is_empty() || std::time::Instant::now() >= until {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if all.is_empty() {
            break;
        }
    }
    all
}
