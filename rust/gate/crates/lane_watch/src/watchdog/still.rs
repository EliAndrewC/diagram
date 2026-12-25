// A command that stands still. A command that hangs - a pipeline whose reader is blocked on an open pipe, say - keeps the agent
// that started it waiting with nothing to say so: the other checks watch builders' transcripts and the lane, and the stall
// watchdog's `leaked.rs` names a process only once it is hours old, in a log no session reads.
//
// So a command started by a session's Bash tool, whether the coordinator's, an agent's or a headless builder's, is a finding
// where its whole process tree has for [`STILL_S`] spent no CPU, written no output and started or ended no process. It is said
// once and then hourly, with its pid, its command, its owner and the kill to run. The watchdog itself kills nothing, because only
// the session knows whether a command is meant to wait.
//
// - A command is a process whose command line names the harness's shell snapshot ([`SNAPSHOT`]) and whose parent's does not,
//   since a subshell keeps its parent's command line. Hooks, MCP servers and the runner's own processes do not name it, so they
//   are none.
// - It must belong to the clone's checkout: it or its session stands under the checkout, or its output file is one of the
//   project's ([`of_project`]).
// - Its mark is its tree's CPU ticks, the bytes of the files its outputs go to, and its pids. Each check compares the mark with
//   the one kept in [`FILE`], so a watchdog started again after a wake does not start the command's clock again.
// - A tree that holds a waiter meant to run long ([`WAITERS`]), the watchdog itself among them, is passed over.
//
// PROCESS: `COORDINATOR_KEPT_AWAKE.still_command_said`

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::stall::{period, said, AGAIN_S};
use super::Finding;

// GUESS knob (`LANE_WATCHDOG_STILL_S`): how long a command must have stood still. Twenty minutes is meant to outlast a compile's
// wait for its turn, and is far past a foreground wait's 170 s; it is unmeasured.
// PROCESS: `COORDINATOR_KEPT_AWAKE.still_command_said`
pub const STILL_S: f64 = 1200.0;
pub const STILL_KNOB: &str = "LANE_WATCHDOG_STILL_S";
// The finding's kind in the watchdog's log.
pub const KIND: &str = "still";
// The marks of the last check, in the lane's directory.
pub const FILE: &str = "still.json";
// What marks the command line of every shell that the harness's Bash tool starts.
const SNAPSHOT: &str = "/shell-snapshots/";
// The make targets that wait by design.
const WAITERS: [&str; 5] = ["lane-wait", "watchdog", "wait-for", "owe", "wait-reply"];
// GUESS: the most characters of a command that are said, two lines of a terminal.
// PROCESS: GUESS
const SHOWN: usize = 160;

struct Proc {
    parent: u32,
    comm: String,
    argv: Vec<String>,
    // Its own CPU and that of its ended children, in ticks.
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

// The command that the harness's shell was given, taken out of its wrapper (`... && eval '<command>' < /dev/null && pwd ...`) and
// freed of the `export ... L7R_LAST_RUN=<id>; ` that the last-run guard puts ahead of it, on one line and cut to [`SHOWN`]
// characters.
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

// Every command under `proc` that belongs to `checkout`'s sessions, those of a waiter left out.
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

// Whether `output` is the harness's output file for a session of `checkout`, or of a tree under one of its hidden directories.
// Such a file is `<...>/<project>/<session>/tasks/<id>.output`, where the project is its session's directory with each `/` and
// `.` turned into a `-`. It still tells whose a command is once its `claude` is gone and it has changed directory away.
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

// Since when each of `commands` has borne the mark it has at `now`, by the marks `kept` at the last check; and the marks to keep.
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

// Whose the command is: the agent of its session whose transcript names its task, or else its session. The agents' transcripts
// stand beside the session's `transcript` (`<sid>/subagents/agent-<id>.jsonl`), each with its description in a meta file.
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

// The finding for `c`, still since `since`, under the `key` that says which hour of its standing this is.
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

// Each command under `proc` that has been still past `bound` at `now` and that `log`, the watchdog's log, has not said this hour.
// The marks are kept under the git common directory `common` for the next check. `transcript` finds a session's by its id.
#[must_use]
pub fn still(
    common: &Path,
    proc: &Path,
    (now, bound): (f64, f64),
    log: &[Value],
    transcript: &dyn Fn(&str) -> Option<PathBuf>,
) -> Vec<Finding> {
    let found = commands(proc, common.parent().unwrap_or(common));
    let file = l7r_text::names::lane_dir(common).join(FILE);
    let kept = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let (at, keep) = since(&found, &kept, now);
    // a failed write loses only this check's new marks: a command first seen now is timed from a later check whose write succeeds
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
