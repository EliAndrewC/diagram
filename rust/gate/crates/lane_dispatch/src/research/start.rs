// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// THE RESEARCH PLACES KEPT FULL BY THE RUNNER. Beside its handouts of the pool's builders, where the `run-dispatch` knob is `runner`,
// the runner gives a free research place what [`super::look`] names first: one start a sweep, so the next look sees the last one's tree.
//
// - The start is `make page-session` in the coordinator's tree, on the general brief ([`super::BRIEF`]) with a last line that names the
//   work, `YOUR WORK: ...`. A task's claim is written before its session starts, so that no session choosing for itself takes it too; a
//   start that fails leaves a claim on an idle tree, which counts for nothing.
// - It runs on the logged-in account alone: an API key in the runner's environment is taken off (the GM, 2026-12-22: "we should never run
//   research tasks on API keys").
// - None starts without room in memory (`dispatch::run::room`), as no builder does, nor under a wind-down. It takes no builder tree and
//   no compile place.
// - The same work is started [`TRIES`] times, an unfiled tree's counted whatever commit it stands at, since each session makes one; past that
//   the session is told once and the next work is taken.
// - The end is read from the tree: once nobody is in it, its report is. The session is woken only where the report holds a reply for GitHub,
//   says that something was left, or is missing.

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_base::layout::Layout;
use l7r_gate_core::page_queue::occupied;
use l7r_lane::lane_wake::INFO;
use serde_json::{json, Value};

use super::{look, name, Work, BRIEF, TAKEN};
use crate::dispatch::account::{HEADERS_VAR, KEY_VAR};
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::room;
use crate::{log, moves};

// The moves of the lane's log: a session started, a start refused, a session's end read, work given up after its tries.
pub const STARTED: &str = "research-started";
pub const REFUSED: &str = "research-refused";
pub const ENDED: &str = "research-ended";
pub const LEFT: &str = "research-left";
// The `owed` line's reason.
pub const WHY: &str = "research";
// How many sessions one piece of work is given. A second takes up what a first was stopped in; a third would do as the second did.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const TRIES: usize = 2;
// The seconds no start is made after one was refused: what refuses one (no tree, a brief not found) seldom clears sooner.
// PROCESS: GUESS
pub const RETRY_S: f64 = 600.0;

// The lock of the record of claims, which the general brief has a session take too.
const LOCK: &str = "research-taken.lock";
// The seconds it is waited for: it is held for one line's writing.
// PROCESS: GUESS
const LOCK_S: f64 = 10.0;

type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// The sweep at `now`: the ends read, then at most one start; the lines written.
#[must_use]
pub fn sweep(common: &Path, env: Env<'_>, now: &str, stopping: &dyn Fn() -> bool) -> Vec<Value> {
    swept(common, env, now, stopping, &crate::dispatch::proc())
}

// [`sweep`] by the processes under `proc`.
fn swept(
    common: &Path,
    env: Env<'_>,
    now: &str,
    stopping: &dyn Fn() -> bool,
    proc: &Path,
) -> Vec<Value> {
    let mut made = ended(common, now, proc);
    // a test that names no shell starts nothing
    let shell = env(SHELL).or_else(|| crate::gate::exe().map(|_| "sh".to_owned()));
    let held = || {
        l7r_lane::lane_hold::winding(common).is_some()
            || stopping()
            || refused_lately(&log::read(common), now)
            || !room(common, env)
    };
    if let Some(shell) = shell.filter(|_| !held()) {
        made.extend(start(common, &shell, now, proc));
    }
    made
}

// Whether a start was refused within [`RETRY_S`] of `now`.
fn refused_lately(lines: &[Value], now: &str) -> bool {
    let time = |t: &str| l7r_base::iso::parse(t).unwrap_or(0.0);
    of(lines, REFUSED)
        .next_back()
        .and_then(|l| l["utc"].as_str())
        .is_some_and(|at| time(now) - time(at) < RETRY_S)
}

// The moves `kind` of `lines`.
fn of<'a>(lines: &'a [Value], kind: &'a str) -> impl DoubleEndedIterator<Item = &'a Value> {
    lines
        .iter()
        .filter(move |l| l["event"] == moves::MOVE && l["move"] == kind)
}

// `event` with `fields` written at `now`; the line.
fn write(common: &Path, now: &str, event: &str, fields: &Value) -> Option<Value> {
    log::append(common, now, event, fields).ok()?;
    log::read(common).last().cloned()
}

// The session for the first work that has tries left.
fn start(common: &Path, shell: &str, now: &str, proc: &Path) -> Vec<Value> {
    let lines = log::read(common);
    let mut made = Vec::new();
    let Some(found) = look(common, proc) else {
        return made;
    };
    for work in &found.work {
        let key = key(work);
        let same = |l: &&Value| l["work"] == key.as_str();
        if tries(&lines, work, &key) < TRIES {
            made.extend(started(
                common,
                shell,
                now,
                (work, &key),
                (found.count, proc),
            ));
            break;
        }
        if of(&lines, LEFT).any(|l| same(&l)) {
            continue;
        }
        let line = format!("lane: research on {key} was given to {TRIES} sessions and still stands open - read /diagram/.git/l7r-reports/ and finish it, or hold the task (make pool-hold)");
        made.extend(write(
            common,
            now,
            "owed",
            &json!({"why": WHY, "line": line}),
        ));
        made.extend(write(
            common,
            now,
            moves::MOVE,
            &json!({"move": LEFT, "work": key}),
        ));
    }
    made
}

// How many sessions `work`, known by `key`, was given: a task's by its name; an unfiled tree's by the tree, back to the last task it was given,
// for which it stood filed.
fn tries(lines: &[Value], work: &Work, key: &str) -> usize {
    let Work::Unfiled(tree) = work else {
        return of(lines, STARTED).filter(|l| l["work"] == key).count();
    };
    let at = tree.to_string_lossy();
    let finishing = format!("{} at ", name(tree));
    of(lines, STARTED)
        .rev()
        .filter(|l| l["tree"] == at.as_ref())
        .take_while(|l| {
            l["work"]
                .as_str()
                .is_some_and(|w| w.starts_with(&finishing))
        })
        .count()
}

// What one piece of work is known by in the log: the task's name, or the unfiled tree's and the commit it stands at.
fn key(work: &Work) -> String {
    match work {
        Work::Task(t) => t.clone(),
        Work::Unfiled(tree) => {
            let head = crate::git::git(tree, &["rev-parse", "--short", "HEAD"]);
            format!("{} at {}", name(tree), head.unwrap_or_default().trim())
        }
    }
}

// The start of `work`, known by `key`, and its line.
fn started(
    common: &Path,
    shell: &str,
    now: &str,
    (work, key): (&Work, &str),
    (count, proc): (usize, &Path),
) -> Vec<Value> {
    let layout = Layout::from_common(common);
    let tree = match work {
        Work::Unfiled(tree) => Some(tree.clone()),
        Work::Task(_) => l7r_gate_pages::trees::next(&layout, count, proc),
    };
    // every tree is at work or holds work given up, which the session was told of
    let Some(tree) = tree else {
        return Vec::new();
    };
    let ran = brief(common, now, work, &tree).and_then(|b| run(&layout, shell, &b, &tree));
    let mv = match ran {
        Ok(()) => json!({"move": STARTED, "work": key, "tree": tree.to_string_lossy()}),
        Err(why) => json!({"move": REFUSED, "work": key, "why": why}),
    };
    write(common, now, moves::MOVE, &mv).into_iter().collect()
}

// The brief written for `work` in `tree`, a task's claim with it.
fn brief(common: &Path, now: &str, work: &Work, tree: &Path) -> Result<PathBuf, String> {
    let said = |e: std::io::Error| e.to_string();
    let lane = l7r_base::names::lane_dir(common);
    let general = Layout::from_common(common).coordinator().join(BRIEF);
    let text = std::fs::read_to_string(&general)
        .map_err(|e| format!("no brief at {}: {e}", general.display()))?;
    let at = name(tree);
    let own = match work {
        Work::Unfiled(_) => format!("item 1, the finished work in {at} that staging lacks. Read first why its last filing stopped: the `filed` line of the newest log in /diagram/.git/page-sessions/ whose first line names {at}.md; mend that"),
        Work::Task(t) => {
            claim(&lane, t, &at, now).map_err(said)?;
            format!("item 2, the task {t}, in {at}")
        }
    };
    let dir = lane.join("research");
    std::fs::create_dir_all(&dir).map_err(said)?;
    let file = dir.join(format!("{at}.md"));
    std::fs::write(&file, format!("{}\n\nYOUR WORK: {own}\n", text.trim_end())).map_err(said)?;
    Ok(file)
}

// The claim of `task` for the tree named `tree`, written into the record in `lane` under the lock its other writers take. The tree is idle and
// its work filed, so the claims of its sessions before are dropped: kept, they would hide a task left open for as long as the tree is used.
fn claim(lane: &Path, task: &str, tree: &str, now: &str) -> std::io::Result<()> {
    // a lock that cannot be had in time is passed: a claim of another's lost to it is a task offered twice, which its session sees
    let _turn = l7r_base::tool::flock_within(&lane.join(LOCK), LOCK_S);
    let file = lane.join(TAKEN);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let claim = format!("{task} {tree} {now}");
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| super::claimed(l).is_none_or(|(_, t)| t != tree))
        .chain([claim.as_str()])
        .collect();
    std::fs::write(file, kept.join("\n") + "\n")
}

// `make page-session` of the brief `file` in `tree`; its last line where it started nothing.
fn run(layout: &Layout, shell: &str, file: &Path, tree: &Path) -> Result<(), String> {
    let hand = format!(
        "make page-session BRIEF={} TREE={}",
        file.display(),
        name(tree)
    );
    let mut c = Command::new(shell);
    c.arg("-c")
        .arg(hand)
        .current_dir(layout.coordinator())
        .stdin(Stdio::null())
        .env_remove(l7r_lane_facts::agent::ENV)
        .process_group(0);
    crate::ask::no_caller_words(&mut c);
    c.env_remove(KEY_VAR)
        .env_remove(HEADERS_VAR)
        // the start runs the tools as last built and waits on no build of them
        .env("L7R_GATE_STALE_OK", "1");
    let out = l7r_gate_core::spawn::output(&mut c).map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let all = [out.stdout, out.stderr].concat();
    let all = String::from_utf8_lossy(&all);
    let last = all.lines().rfind(|l| !l.trim().is_empty());
    Err(last.unwrap_or("no output").trim().to_owned())
}

// The started sessions whose tree nobody is in any more, each read once.
fn ended(common: &Path, now: &str, proc: &Path) -> Vec<Value> {
    let lines = log::read(common);
    let read: Vec<(&Value, &Value)> = of(&lines, ENDED)
        .map(|l| (&l["started"], &l["work"]))
        .collect();
    let mut made = Vec::new();
    for s in of(&lines, STARTED).filter(|s| !read.contains(&(&s["utc"], &s["work"]))) {
        let tree = PathBuf::from(s["tree"].as_str().unwrap_or_default());
        if occupied(&tree, proc) {
            continue;
        }
        let file = format!("l7r-reports/research-{}.md", name(&tree));
        let report = common.join(file);
        let began = s["utc"].as_str().and_then(l7r_base::iso::parse);
        let (info, said) = owes(&report, began.unwrap_or(0.0));
        let work = s["work"].as_str().unwrap_or_default();
        let line = format!("lane: the research session on {work} ended: {said}");
        let owed = json!({"why": WHY, "line": line, INFO: info});
        made.extend(write(common, now, "owed", &owed));
        let mv = json!({"move": ENDED, "work": work, "started": s["utc"]});
        made.extend(write(common, now, moves::MOVE, &mv));
    }
    made
}

// Whether the report of a session begun at `began` asks nothing of the coordinating session, and what to say of it.
fn owes(report: &Path, began: f64) -> (bool, String) {
    let written = std::fs::metadata(report)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    let own = written.is_some_and(|t| t.as_secs_f64() >= began.floor());
    let text = std::fs::read_to_string(report).unwrap_or_default();
    let at = report.display();
    if !own || text.trim().is_empty() {
        return (false, format!("it wrote no report at {at}"));
    }
    let asks: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("GITHUB:") || l.starts_with("LEFT"))
        .collect();
    if asks.is_empty() {
        return (true, format!("nothing owed ({at})"));
    }
    (false, format!("{} - read {at}", asks.join("; ")))
}

#[cfg(test)]
mod tests;
