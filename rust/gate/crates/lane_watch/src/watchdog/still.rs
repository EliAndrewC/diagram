// A COMMAND THAT STANDS STILL (489 T78): a command a session's Bash tool started - the coordinator's, one of its agents', or a
// headless `claude -p` builder's - whose whole process tree has spent no CPU, written no output and started or ended no process
// for [`STILL_S`] is a finding of the watchdog's, said once and then hourly: its pid, its command, its owner and the kill to run.
// The watchdog kills nothing: only the session knows whether a command is meant to wait. WHY: on 2026-12-18 an agent's first
// command, a `find` over paths opening with `-` piped into `head -c 1500`, hung from about 15:12Z with `head` blocked on an open
// pipe; the agent reported at 15:26Z and still showed "waiting on a shell command" until the GM noticed at about 17:00Z. Every
// liveness check before this one watched builders' transcripts and the lane, none a command; the stall watchdog's `leaked.rs`
// (477 T753) names a process six hours old, in a log no session reads.
//
// A COMMAND is a process whose command line names the harness's shell snapshot ([`SNAPSHOT`]) and whose parent's does not (a
// subshell keeps its parent's command line), of the clone's checkout: its session or itself standing under it, or its output file one of its project's ([`of_project`]). A hook, an MCP server and
// the runner's own processes are none. Its MARK is its tree's CPU ticks, the bytes of the files its outputs go to, and its pids;
// each check compares the mark with the one kept in [`FILE`], so a watchdog started again after a wake loses no time already stood.
//
// Passed over: a tree holding a waiter that runs long by design ([`WAITERS`]), the watchdog itself among them.
//
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::stall::{period, said, AGAIN_S};
use super::Finding;

// GUESS knob (`LANE_WATCHDOG_STILL_S`, 489 T78): how long a command must have stood still. Twenty minutes: past a compile's wait
// for its turn and a 170 s foreground wait, short against the hour and a half the hung `find` stood unseen. A GUESS, unmeasured.
// PROCESS: GUESS
pub const STILL_S: f64 = 1200.0;
// The knob's variable.
pub const STILL_KNOB: &str = "LANE_WATCHDOG_STILL_S";
// The finding's kind, in the watchdog's log.
pub const KIND: &str = "still";
// The marks of the last check, in the lane's directory.
pub const FILE: &str = "still.json";
// What the command line of every shell the harness's Bash tool starts holds.
const SNAPSHOT: &str = "/shell-snapshots/";
// The make targets that wait by design.
const WAITERS: [&str; 5] = ["lane-wait", "watchdog", "wait-for", "owe", "wait-reply"];
// The characters of a command said: a GUESS, two lines of a terminal.
// PROCESS: GUESS
const SHOWN: usize = 160;

// One process as read here.
struct Proc {
    parent: u32,
    comm: String,
    argv: Vec<String>,
    // Its CPU and its ended children's, in ticks.
    cpu: u64,
    // Its start, in ticks since boot.
    start: u64,
}

// The process at `dir`; none where it ended or is a zombie.
fn read_proc(dir: &Path) -> Option<Proc> {
    let stat = std::fs::read_to_string(dir.join("stat")).ok()?;
    let (head, rest) = stat.rsplit_once(')')?;
    let f: Vec<&str> = rest.split_whitespace().collect();
    if *f.first()? == "Z" {
        return None;
    }
    let num = |i: usize| f.get(i).and_then(|x| x.parse::<u64>().ok());
    Some(Proc {
        parent: f.get(1)?.parse().ok()?,
        comm: head.split_once('(')?.1.to_owned(),
        argv: std::fs::read(dir.join("cmdline"))
            .unwrap_or_default()
            .split(|c| *c == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect(),
        cpu: (11..=14).filter_map(num).sum(),
        start: num(19)?,
    })
}

// A command of a session's Bash tool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub pid: u32,
    // Its pid and start: a pid used again is another command.
    pub key: String,
    // Its whole tree, children before parents: the pids to kill.
    pub tree: Vec<u32>,
    // What runs in it, by name, the shells left out.
    pub names: Vec<String>,
    pub text: String,
    pub mark: String,
    // Its output's task id, where the harness keeps one (`.../tasks/<id>.output`).
    pub task: Option<String>,
    pub session: String,
}

// `pid` and everything under it in `all`, children before parents.
fn tree(all: &BTreeMap<u32, Proc>, pid: u32) -> Vec<u32> {
    let mut out = vec![pid];
    let mut i = 0;
    while let Some(&at) = out.get(i) {
        out.extend(
            all.iter()
                .filter(|(p, x)| x.parent == at && **p != pid)
                .map(|(p, _)| *p),
        );
        i += 1;
    }
    out.reverse();
    out
}

// Whether `argv` is a make of a target that waits by design.
fn waits(argv: &[String]) -> bool {
    argv.split_first().is_some_and(|(exe, rest)| {
        exe.rsplit('/').next() == Some("make") && rest.iter().any(|a| WAITERS.contains(&a.as_str()))
    })
}

// The command the harness's shell was given, out of its wrapper (`... && eval '<command>' < /dev/null && pwd ...`) and past the
// `export ... L7R_LAST_RUN=<id>; ` the last-run guard puts ahead of it, on one line and cut to [`SHOWN`] characters.
fn given(line: &str) -> String {
    let inner = line.split_once("&& eval ").map_or(line, |(_, r)| r);
    let inner = inner
        .rsplit_once(" < /dev/null")
        .map_or(inner, |(c, _)| c)
        .replace("'\"'\"'", "'");
    let inner = inner.trim_matches('\'');
    let inner = inner
        .split_once(" L7R_LAST_RUN=")
        .filter(|(head, _)| head.starts_with("export "))
        .and_then(|(_, r)| r.split_once("; "))
        .map_or(inner, |(_, r)| r);
    let words = inner.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= SHOWN {
        return words;
    }
    words.chars().take(SHOWN).collect::<String>() + "..."
}

// The value of `name` in the environment of the process at `dir`.
fn env_of(dir: &Path, name: &str) -> Option<String> {
    let head = format!("{name}=");
    std::fs::read(dir.join("environ"))
        .ok()?
        .split(|c| *c == 0)
        .find_map(|e| {
            String::from_utf8_lossy(e)
                .strip_prefix(&head)
                .map(str::to_owned)
        })
}

// Every command under `proc` of `checkout`'s sessions, none of a waiter's.
#[must_use]
pub fn commands(proc: &Path, checkout: &Path) -> Vec<Command> {
    let dir = |pid: u32| proc.join(pid.to_string());
    let all: BTreeMap<u32, Proc> = std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pid = e.file_name().to_str()?.parse().ok()?;
            Some((pid, read_proc(&e.path())?))
        })
        .collect();
    let shell = |p: &Proc| p.argv.iter().any(|a| a.contains(SNAPSHOT));
    let stands =
        |pid: u32| std::fs::read_link(dir(pid).join("cwd")).is_ok_and(|c| c.starts_with(checkout));
    all.iter()
        .filter(|(_, p)| shell(p) && !all.get(&p.parent).is_some_and(shell))
        .filter_map(|(pid, p)| {
            let tree = tree(&all, *pid);
            let each: Vec<&Proc> = tree.iter().filter_map(|t| all.get(t)).collect();
            if each.iter().any(|x| waits(&x.argv)) {
                return None;
            }
            let outputs: BTreeSet<PathBuf> = tree
                .iter()
                .flat_map(|t| ["fd/1", "fd/2"].map(|fd| dir(*t).join(fd)))
                .filter_map(|fd| std::fs::read_link(fd).ok())
                .collect();
            let ours =
                stands(*pid) || stands(p.parent) || outputs.iter().any(|o| of_project(o, checkout));
            if !ours {
                return None;
            }
            let bytes: u64 = outputs
                .iter()
                .filter_map(|o| std::fs::metadata(o).ok())
                .filter(std::fs::Metadata::is_file)
                .map(|m| m.len())
                .sum();
            let cpu: u64 = each.iter().map(|x| x.cpu).sum();
            let mut names: Vec<String> = each
                .iter()
                .filter(|x| !shell(x))
                .map(|x| x.comm.clone())
                .collect();
            names.sort();
            names.dedup();
            Some(Command {
                pid: *pid,
                key: format!("{pid}:{}", p.start),
                mark: format!("{cpu}/{bytes}/{tree:?}"),
                tree,
                names,
                text: given(&p.argv.join(" ")),
                task: outputs.iter().find_map(|o| task_id(o)),
                session: env_of(&dir(*pid), "CLAUDE_CODE_SESSION_ID").unwrap_or_default(),
            })
        })
        .collect()
}

// Whether `output` is the harness's output file of a session of `checkout` or of a tree under its hidden directories
// (`<...>/<project>/<session>/tasks/<id>.output`, the project its session's directory with each `/` and `.` a `-`): what still tells
// whose a command is once its `claude` is gone and it has changed directory away.
fn of_project(output: &Path, checkout: &Path) -> bool {
    let own = checkout.to_string_lossy().replace(['/', '.'], "-");
    let project = output
        .ancestors()
        .nth(3)
        .and_then(Path::file_name)
        .map(|n| n.to_string_lossy());
    task_id(output).is_some()
        && project.is_some_and(|p| p == own || p.starts_with(&format!("{own}--")))
}

// The task id of the harness's output file `<...>/tasks/<id>.output`.
fn task_id(output: &Path) -> Option<String> {
    let dir = output.parent()?.file_name()?;
    (dir == "tasks" && output.extension()? == "output")
        .then(|| output.file_stem().map(|s| s.to_string_lossy().into_owned()))?
}

// Since when each of `commands` has borne its mark at `now`, by the marks `kept` at the last check; and the marks to keep.
#[must_use]
pub fn since(commands: &[Command], kept: &Value, now: f64) -> (Vec<f64>, Value) {
    let mut keep = Map::new();
    let at = commands
        .iter()
        .map(|c| {
            let was = &kept[&c.key];
            let since = (was["mark"] == c.mark.as_str())
                .then(|| was["since"].as_f64())
                .flatten()
                .unwrap_or(now);
            keep.insert(c.key.clone(), json!({"mark": c.mark, "since": since}));
            since
        })
        .collect();
    (at, Value::Object(keep))
}

// Whose the command is: the agent of its session whose transcript names its task, else its session. The session's `transcript`
// where found, its agents' beside it (`<sid>/subagents/agent-<id>.jsonl`, their meta files' descriptions).
#[must_use]
pub fn owner(c: &Command, transcript: Option<&Path>) -> String {
    let session = match c.session.as_str() {
        "" => "a session it does not name".to_owned(),
        s => format!("session {s}"),
    };
    let agent = || {
        let name = format!("/tasks/{}.output", c.task.as_ref()?);
        let dir = transcript?.with_extension("").join("subagents");
        std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .find(|p| std::fs::read_to_string(p).is_ok_and(|t| t.contains(&name)))
    };
    let Some(own) = agent() else { return session };
    let meta: Value = std::fs::read_to_string(own.with_extension("meta.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let id = own
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    match meta["description"].as_str() {
        Some(d) => format!("{id} (\"{d}\") of {session}"),
        None => format!("{id} of {session}"),
    }
}

// The finding for `c`, still since `since`, its `n`th hour of being said.
fn finding(c: &Command, since: f64, now: f64, key: &str, whose: &str) -> Finding {
    let kill: Vec<String> = c.tree.iter().map(u32::to_string).collect();
    let kill = format!("kill {}", kill.join(" "));
    let running = if c.names.is_empty() {
        String::new()
    } else {
        format!(" ({})", c.names.join(", "))
    };
    Finding {
        kind: KIND,
        line: format!(
            "watchdog: a command has stood still {:.0} minutes, no CPU spent and no output - pid {}{running} of {whose}: `{}` - end \
             it with `{kill}`, or leave it where it is meant to wait",
            ((now - since) / 60.0).floor(),
            c.pid,
            c.text
        ),
        evidence: json!({"key": key, "since": super::stamp(since), "pid": c.pid, "owner": whose, "kill": kill}),
    }
}

// Each command under `proc` still past `bound` at `now` and not said this hour by `log` (the watchdog's log), under the git common
// directory `common`; the marks kept for the next check. `transcript` finds a session's by its id.
#[must_use]
pub fn still(
    common: &Path,
    proc: &Path,
    (now, bound): (f64, f64),
    log: &[Value],
    transcript: &dyn Fn(&str) -> Option<PathBuf>,
) -> Vec<Finding> {
    let found = commands(proc, common.parent().unwrap_or(common));
    let file = l7r_base::names::lane_dir(common).join(FILE);
    let kept = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let (at, keep) = since(&found, &kept, now);
    // a mark not kept only starts its command's clock again
    let _ = std::fs::write(&file, keep.to_string());
    found
        .iter()
        .zip(at)
        .filter_map(|(c, since)| {
            let n = period(since, now, bound, AGAIN_S)?;
            let key = format!("{}@{}#{n}", c.key, super::stamp(since));
            if said(log, KIND, &key) {
                return None;
            }
            let whose = owner(c, transcript(&c.session).as_deref());
            Some(finding(c, since, now, &key, &whose))
        })
        .collect()
}

#[cfg(test)]
mod tests;
