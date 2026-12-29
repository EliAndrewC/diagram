// `make run-stop T= F= REASON=`: THE SESSION'S STOP OF A RUN-LIST BUILDER. A builder that is simply killed reads to the runner as
// one that stopped with no report, and it briefs the task again in its tree.
//
// The steps are taken under the task's briefing lock (`run_held::turn`), so that no resume or release of it runs meanwhile:
//
// - The task is held with the reason until what `ON=` or `UNTIL=` names (`make pool-hold`'s hold), so that no pick or resume offers it.
// - One [`STOPPED`] move is written, before the process ends, so that whoever reads the end reads it as the session's.
// - The builder, every process under it and every process of its in its tree are sent TERM, and KILL past [`TERM_S`].
// - Once all of them are gone, the tree is freed by `make builder-tree-release` where it holds no change, and kept where it does.
//
// The runner's sweep then writes the builder's end ([`end`]), which wakes no one, is not resumed and counts as no attempt
// (`super::restart::attempts`).
//
// Refused, with nothing written:
//
// - With exit 2: no task, no feature, no reason of two words, or no `ON=` or `UNTIL=` that ends the hold.
// - With exit 1: a session the runner started, no run-list builder of the task whose end is unread, a tree no longer its task's
//   (it was handed in, and its end is the runner's to read), a hand-in under way (cut short, it could leave `staging` half
//   written), or a briefing lock that another command still holds past the wait for it.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_task_base::run_held;
use karo_gate_task_brief::pool_hold;
use karo_gate_task_tree::builder_tree::occupied;
use karo_lane::lane_wake::INFO;
use karo_lane_facts::agent;
use serde_json::{json, Value};

use super::{launch, open, repair_of, resume, ENDED, WHY};
use crate::dispatch::builder::{descendants, handing_in, signal, Target, FIELD, SIGKILL, SIGTERM};
use crate::dispatch::outputs;
use crate::{log, moves};

// The move a stop logs, keyed by the builder's output file.
pub const STOPPED: &str = "run-stopped";
// GUESS knob (`LANE_RUN_STOP_TERM_S`): the seconds from the TERM to the KILL of a builder that ignores it; `claude -p` ends at
// once on TERM.
// PROCESS: GUESS
pub const TERM_S: f64 = 10.0;

const USAGE: &str = "lane: make run-stop T=<task, or its repair's r<n>> F=<feature> REASON=\"<why it is stopped, two words or more>\" ON=\"<conditions>\" | UNTIL=<UTC time>\n";

// What ends the hold: a time, or conditions (`pool_hold::ends`).
type Ends = (Option<u64>, Vec<String>);

fn text<'a>(l: &'a Value, key: &str) -> &'a str {
    l[key].as_str().unwrap_or_default()
}

// The session's stop of the builder of dispatch `d` in `lines`, where it was stopped.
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

// `make run-stop` in the clone of `common` at `now`, its `T=`, `F=` and `REASON=` read from `env`; `proc` is the `/proc` read.
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str, proc: &Path) -> Reply {
    let var = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    let (task, feature, reason) = (var("T"), var("F"), var("REASON"));
    let reply = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    if task.is_empty() || feature.is_empty() || !karo_base::escape::enough(&reason) {
        return reply(String::new(), USAGE.to_owned(), 2);
    }
    // PROCESS: `POOL_TREES_KEPT_BUSY.decision_clears`
    let clone = karo_lane_facts::knobs::clone_of(common);
    let ends = match pool_hold::ends((&clone, common), (&var("ON"), &var("UNTIL")), now) {
        Ok(e) => e,
        Err(why) => return reply(String::new(), format!("lane: {why}\n{USAGE}"), 2),
    };
    match stopped(common, env, (now, proc), (&feature, &task, &reason, ends)) {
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

// Carries out the stop; the line saying what became of the builder and its tree.
//
// # Errors
//
// Why nothing was stopped (the module's refusals), or that its processes outlived the KILL, its tree then kept held.
fn stopped(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (now, proc): (&str, &Path),
    (feature, task, reason, (until, on)): (&str, &str, &str, Ends),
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
    // read again under the lock: a resume may have ended the dispatch read before it and started the next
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
    let held = resume::hold_names(&name);
    karo_lane::pool_hold::set_as(common, &held, (reason, now), (until, &on))?;
    let mv = json!({"move": STOPPED, "task": name, "run": d["run"], "agent_log": d["agent_log"], "pid": d["pid"], "builder": d[FIELD], "reason": reason});
    log::append(common, now, moves::MOVE, &mv)?;
    let wait = crate::locks::knob(env, "LANE_RUN_STOP_TERM_S", TERM_S).unwrap_or(TERM_S);
    let left = ended(proc, pid, (&tree, marker), wait);
    if !left.is_empty() {
        return Err(format!("the stop is recorded and its task held, but its process(es) {left:?} outlived a KILL: its tree {} stays held", tree.display()));
    }
    let became = let_go(common, env, &tree, (feature, &ids.join(",")));
    let lift = held.join(" ");
    Ok(format!("lane: the runner's builder of {name} stopped, its task held ({reason}); its tree {} {became}. To offer it again: make pool-hold CLEAR=1 TASKS=\"{lift}\"\n", tree.display()))
}

// Frees the held tree `tree` of the tasks `ids` of `feature`, no builder left in it, where it is [`clean`]; what became of it.
// The caller holds the task's briefing lock, so no brief takes the tree between the look and the release.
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

// Whether git lists no change, tracked or new, in `tree`. One that git cannot read is not clean, so its work is never freed
// unseen.
fn clean(tree: &Path) -> bool {
    let mut c = std::process::Command::new("git");
    c.arg("-C").arg(tree).args(["status", "--porcelain"]);
    karo_gate_core::spawn::output(&mut c).is_ok_and(|o| o.status.success() && o.stdout.is_empty())
}

// The builder's processes under `proc`: `pid` and every process under it, and each that stands in its tree with its marker in its
// environment, since a check it started can go on without it and is then no longer under it.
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

// Sends the builder's processes ([`ours`]) TERM, then KILL where one still runs after `wait` seconds, and waits as long again;
// those still running, none where all ended.
fn ended(proc: &Path, pid: Option<u32>, at: (&Path, &str), wait: f64) -> Vec<u32> {
    let mut all = ours(proc, pid, at);
    for sig in [SIGTERM, SIGKILL] {
        let group = pid.filter(|p| runs(proc, *p)).map(Target::Group);
        let each = all.iter().map(|p| Target::Process(*p));
        let targets: Vec<Target> = group.into_iter().chain(each).collect();
        signal(&targets, sig);
        let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(wait);
        loop {
            // one it started while it was ending is its too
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
