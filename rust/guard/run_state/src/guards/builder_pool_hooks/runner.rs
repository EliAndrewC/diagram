// PROCESS: LANE_STOPPED_BY_COMMAND
//
// The lane's runner is stopped by its own command. A TERM to it ends its process group
// (`rust/gate/crates/lane_runner/src/runner/term.rs`), but nothing catches a `kill -9`, after which the runner's `make land` gate
// runs on in the lane's tree while the next runner resets it. A `pkill` names no pid to check, and no kill by hand writes the
// runner's `stop` line. So a `kill`, `pkill` or `killall` whose target is a live `karo-gate lane --work` process, the lane's runner
// or the correctness tier's (`--work --tier check`), is refused naming `make lane-stop NOW=1` with the runner's `TIER=`, which ends
// that runner's whole process group and writes its `stop` line.
//
// A `kill` operand is a pid (or `-<pgid>`) read against `/proc`. The options and the pattern of a `pkill` or `killall` are read as
// each program reads them and matched over the live processes (`whole/search.rs`), so one held to a parent, group or session reaches
// only what it is held to; a `killall -g` reaches the whole group of each process it names. Signal 0 only asks and passes. A pid
// that the text does not hold (`$pid`, `$(...)`) is not guessed at. `LANE_KILL_OK` with a reason of two words or more is the
// escape, checked first.
//
// A pattern may not reach the runner's gate either: a short one meant for a job of the session's own can match a word in a gate
// recipe's text (`fee` in `feed`) and end its shell. So a `pkill` or `killall` pattern reaching a process under a live runner is
// refused, naming that process. A kill by pid means the process it names and passes. A headless agent the runner started
// (`claude`) and what it runs are no part of the gate.

use std::path::Path;

use karo_base::escape::{escape_or_refuse, Escape};
use karo_hooks::protocol::{Answer, Event};
use karo_os::log;
use karo_os::session::Session;
use karo_text::names::is_gate;
use karo_text::shape::shlex;
use karo_text::spelled;
use karo_tree_walk::tree::{commands, shown};

use super::whole::search::{unredirected, Asked, Word};
use super::whole::targets;

pub(super) const KILL: &str = "BLOCKED (builder-pool): don't kill the lane's runner by hand. A plain kill can leave its make land gate running in the lane's tree.

Run: make lane-stop NOW=1 TIER=lane (validation's runner) or TIER=check (promotion's); without NOW=1 it stops after its batch or check in flight.
Otherwise append `# LANE_KILL_OK: <reason: 2+ words, 8+ characters>`.";

// PROCESS: LANE_STOPPED_BY_COMMAND.gate_pattern
// The refusal of a pattern reaching the gate process `(pid, line, _)`, its command line cut to [`SHOWN`] characters.
fn gate_refusal((pid, line, _): &Live) -> String {
    let line: String = line.chars().take(SHOWN).collect();
    format!(
        "BLOCKED (builder-pool): this pattern also matches the lane's running gate (pid {pid}: {}), which the kill would end.

Kill your own process by its pid: `pgrep -af <pattern>` lists the matches.
Otherwise append `# LANE_KILL_OK: <reason: 2+ words, 8+ characters>`.",
        line.trim_end()
    )
}
// PROCESS: GUESS - a knob: enough of a command line to know the process by, the refusal still short.
const SHOWN: usize = 60;

// The rules the guard log records the two refusals under.
const RUNNER_KILLED: &str = "lane-runner-killed";
const GATE_PATTERN: &str = "lane-gate-pattern";

// A live process, a runner or one of its gate: its pid, its command line (spaces for NULs) and its name (`comm`).
pub(super) type Live = (String, String, String);

// Is `argv` (a `/proc/<pid>/cmdline` split at its NULs) a lane runner: `<dir>/karo-gate lane --work ...`?
pub(crate) fn is_runner(argv: &[&str]) -> bool {
    matches!(argv, [exe, "lane", "--work", ..] if is_gate(exe))
}

// The live lane runners under `proc`, the processes of their gates (every one under a runner, but a headless agent and what it
// runs), and every other process.
struct Lane {
    runners: Vec<Seen>,
    gate: Vec<Seen>,
    others: Vec<Seen>,
}

impl Lane {
    fn all(&self) -> impl Iterator<Item = &Seen> {
        self.runners.iter().chain(&self.gate).chain(&self.others)
    }
}

// Process `pid` under `proc`, whether it is a lane runner or an agent, its parent, its process group and session (its own
// pid where `/proc` does not say), and its terminal.
pub(super) struct Seen {
    pub(super) live: Live,
    runner: bool,
    agent: bool,
    pub(super) parent: String,
    pub(super) group: String,
    pub(super) session: String,
    pub(super) terminal: String,
}

// The terminal of the device number `stat` gives, as `pkill -t` names it: none for 0, `?` for a kind not named here.
fn terminal(number: &str) -> String {
    let number: u32 = number.parse().unwrap_or_default();
    let (major, minor) = ((number >> 8) & 0xfff, number & 0xff);
    match major {
        _ if number == 0 => String::new(),
        4 if minor < 64 => format!("tty{minor}"),
        136..=143 => format!("pts/{}", (major - 136) * 256 + minor),
        _ => "?".to_owned(),
    }
}

pub(super) fn seen(proc: &Path, pid: String) -> Option<Seen> {
    let at = proc.join(&pid);
    let line = std::fs::read(at.join("cmdline")).ok()?;
    let line = String::from_utf8_lossy(&line);
    let argv: Vec<&str> = line.split('\0').filter(|w| !w.is_empty()).collect();
    let read = |name: &str| std::fs::read_to_string(at.join(name)).unwrap_or_default();
    let comm = read("comm").trim_end().to_owned();
    // `<pid> (<comm>) <state> <ppid> <pgrp> <session> <tty> ...`, the comm's own parentheses passed by
    let stat = read("stat");
    let field = |n: usize| {
        let (_, rest) = stat.rsplit_once(')')?;
        rest.split_whitespace().nth(n).map(str::to_owned)
    };
    Some(Seen {
        runner: is_runner(&argv),
        agent: comm == "claude",
        parent: field(1).unwrap_or_default(),
        group: field(2).unwrap_or_else(|| pid.clone()),
        session: field(3).unwrap_or_else(|| pid.clone()),
        terminal: field(4).map(|n| terminal(&n)).unwrap_or_default(),
        live: (pid, argv.join(" "), comm),
    })
}

// Every live process under `proc`.
pub(super) fn processes(proc: &Path) -> impl Iterator<Item = Seen> + '_ {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|pid| pid.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|pid| seen(proc, pid))
}

fn lane(proc: &Path) -> Lane {
    let (runners, mut left): (Vec<Seen>, Vec<Seen>) = processes(proc).partition(|s| s.runner);
    let mut above: Vec<String> = runners.iter().map(|s| s.live.0.clone()).collect();
    let mut gate = Vec::new();
    while !above.is_empty() {
        let (under, rest) = left
            .into_iter()
            .partition::<Vec<Seen>, _>(|s| above.contains(&s.parent) && !s.agent);
        left = rest;
        above = under.iter().map(|s| s.live.0.clone()).collect();
        gate.extend(under);
    }
    Lane {
        runners,
        gate,
        others: left,
    }
}

// Whether a `kill` of `targets` reaches one of `some`: by its pid, or by its group as `-<pgid>`.
fn killed(targets: &[Word], some: &[Seen]) -> bool {
    targets.iter().any(|w| {
        let group = w.raw.strip_prefix('-');
        some.iter()
            .any(|p| group.map_or(w.raw == p.live.0, |g| g == p.group))
    })
}

// The first of `some` that a `pkill` or `killall` asked `asked` reaches, a `killall -g` through any process of its group.
fn searched<'a>(asked: &Asked, some: &'a [Seen], lane: &Lane) -> Option<&'a Seen> {
    if asked.probe() {
        return None;
    }
    some.iter().find(|p| {
        let mut mates = lane.all().filter(|q| q.group == p.group);
        asked.reaches(p) || (asked.by_group() && mates.any(|q| asked.reaches(q)))
    })
}

// PROCESS: LANE_STOPPED_BY_COMMAND.kill_refused
// PROCESS: LANE_STOPPED_BY_COMMAND.gate_pattern
// The refusal `cmd` earns where one of its commands kills a live lane runner under `proc`, or by a pattern its gate, after the rule
// the guard log records it under.
pub(super) fn refusal(cmd: &str, proc: &Path) -> Option<(&'static str, String)> {
    let mut live: Option<Lane> = None;
    for piece in commands(cmd) {
        let piece = shown(&piece);
        let toks =
            shlex(&piece).unwrap_or_else(|| piece.split_whitespace().map(str::to_owned).collect());
        let toks = &toks[spelled::command_at(&toks)..];
        let Some((first, rest)) = toks.split_first() else {
            continue;
        };
        let name = spelled::name_of(first);
        if !matches!(name, "kill" | "pkill" | "killall") {
            continue;
        }
        let live = live.get_or_insert_with(|| lane(proc));
        let rest = unredirected(rest.iter().map(|w| Word {
            raw: w.clone(),
            can: vec![w.clone()],
        }));
        if name == "kill" {
            if killed(targets(&rest), &live.runners) {
                return Some((RUNNER_KILLED, KILL.to_owned()));
            }
            continue;
        }
        let asked = Asked::of(name, &rest);
        if searched(&asked, &live.runners, live).is_some() {
            return Some((RUNNER_KILLED, KILL.to_owned()));
        }
        if let Some(p) = searched(&asked, &live.gate, live) {
            return Some((GATE_PATTERN, gate_refusal(&p.live)));
        }
    }
    None
}

// The guard's answer to `cmd` where it names a kill: escaped, refused for an escape with no reason, or refused for a kill of a live
// runner or a pattern reaching its gate (`BUILDER_POOL_PROC`, a test's `/proc`); None where it reaches neither.
pub(super) fn decide(cmd: &str, event: &Event, session: &Session) -> Option<Vec<Answer>> {
    if !cmd.contains("kill") {
        return None;
    }
    let shown: String = cmd.chars().take(200).collect();
    let fire = |verdict: &str, said: &str, rule: &str| {
        log::fire("builder-pool", verdict, said, rule, &event.input, session);
    };
    match escape_or_refuse(cmd, "LANE_KILL_OK") {
        Escape::Escaped(why) => {
            fire("escaped", &why, "lane-kill-ok");
            return Some(Vec::new());
        }
        Escape::Refused(text) => {
            fire("blocked", &shown, "LANE_KILL_OK-no-reason");
            return Some(vec![Answer::Refuse(text)]);
        }
        Escape::None => {}
    }
    let proc = karo_text::env::opt("BUILDER_POOL_PROC");
    // PROCESS: LANE_STOPPED_BY_COMMAND.kill_refused, LANE_STOPPED_BY_COMMAND.gate_pattern
    // PROCESS: GUARD_FIRINGS_LOGGED.rule_named
    let (rule, text) = refusal(cmd, Path::new(proc.as_deref().unwrap_or("/proc")))?;
    fire("blocked", &shown, rule);
    Some(vec![Answer::Refuse(text)])
}

#[cfg(test)]
mod tests;
