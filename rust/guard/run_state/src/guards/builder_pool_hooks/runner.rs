// PROCESS: LANE_STOPPED_BY_COMMAND
//
// The lane's runner is stopped by its own command. A TERM to it ends its process group
// (`rust/gate/crates/lane_runner/src/runner/term.rs`), but nothing catches a `kill -9`, after which the runner's `make land` gate
// runs on in the lane's tree while the next runner resets it. A `pkill` names no pid to check, and no kill by hand writes the
// runner's `stop` line. So a `kill`, `pkill` or `killall` whose target is a live `l7r-gate lane --work` process, the lane's runner
// or the correctness tier's (`--work --tier check`), is refused naming `make lane-stop NOW=1` with the runner's `TIER=`, which ends
// that runner's whole process group and writes its `stop` line.
//
// A `kill` operand is a pid (or `-<pgid>`) read against `/proc`. The pattern of a `pkill` or `killall` is matched as each would
// match it over the live processes: a `pkill -f` against the whole command line, any other against the process's name. A pid that
// the text does not hold (`$pid`, `$(...)`) is not guessed at. `LANE_KILL_OK` with a reason of two words or more is the escape,
// checked first.
//
// A pattern may not reach the runner's gate either: a short one meant for a job of the session's own can match a word in a gate
// recipe's text (`fee` in `feed`) and end its shell. So a `pkill` or `killall` pattern reaching a process under a live runner is
// refused, naming that process. A kill by pid means the process it names and passes, as does a `pkill` held to a parent, group or
// session. A headless agent the runner started (`claude`) and what it runs are no part of the gate.

use std::path::Path;

use l7r_base::escape::{escape_or_refuse, Escape};
use l7r_base::log;
use l7r_base::names::is_gate;
use l7r_base::session::Session;
use l7r_base::shape::shlex;
use l7r_base::spelled;
use l7r_hooks::protocol::{Answer, Event};
use l7r_tree_walk::tree::{commands, shown};

pub(super) const KILL: &str = "BLOCKED (builder-pool): don't kill the lane's runner by hand. A plain kill can leave its make land gate running in the lane's tree.

Run: make lane-stop NOW=1 TIER=lane (validation's runner) or TIER=check (promotion's); without NOW=1 it stops after its batch or check in flight.
Otherwise append `# LANE_KILL_OK: <reason, two words or more>`.";

// PROCESS: LANE_STOPPED_BY_COMMAND.gate_pattern
// The refusal of a pattern reaching the gate process `(pid, line, _)`, its command line cut to [`SHOWN`] characters.
fn gate_refusal((pid, line, _): &Live) -> String {
    let line: String = line.chars().take(SHOWN).collect();
    format!(
        "BLOCKED (builder-pool): this pattern also matches the lane's running gate (pid {pid}: {}), which the kill would end.

Kill your own process by its pid: `pgrep -af <pattern>` lists the matches.
Otherwise append `# LANE_KILL_OK: <reason, two words or more>`.",
        line.trim_end()
    )
}
// PROCESS: GUESS - a knob: enough of a command line to know the process by, the refusal still short.
const SHOWN: usize = 60;

// A live process, a runner or one of its gate: its pid, its command line (spaces for NULs) and its name (`comm`).
pub(super) type Live = (String, String, String);

// Is `argv` (a `/proc/<pid>/cmdline` split at its NULs) a lane runner: `<dir>/l7r-gate lane --work ...`?
pub(crate) fn is_runner(argv: &[&str]) -> bool {
    matches!(argv, [exe, "lane", "--work", ..] if is_gate(exe))
}

// The live lane runners under `proc`, and the processes of their gates: every one under a runner, but a headless agent and what
// it runs.
struct Lane {
    runners: Vec<Live>,
    gate: Vec<Live>,
}

// Process `pid` under `proc`, whether it is a lane runner or an agent, and its parent.
pub(super) struct Seen {
    pub(super) live: Live,
    runner: bool,
    agent: bool,
    pub(super) parent: String,
}

pub(super) fn seen(proc: &Path, pid: String) -> Option<Seen> {
    let at = proc.join(&pid);
    let line = std::fs::read(at.join("cmdline")).ok()?;
    let line = String::from_utf8_lossy(&line);
    let argv: Vec<&str> = line.split('\0').filter(|w| !w.is_empty()).collect();
    let read = |name: &str| std::fs::read_to_string(at.join(name)).unwrap_or_default();
    let comm = read("comm").trim_end().to_owned();
    // `<pid> (<comm>) <state> <ppid> ...`, the comm's own parentheses passed by
    let parent = read("stat")
        .rsplit_once(')')
        .and_then(|(_, rest)| rest.split_whitespace().nth(1).map(str::to_owned))
        .unwrap_or_default();
    Some(Seen {
        runner: is_runner(&argv),
        agent: comm == "claude",
        parent,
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
    let mut out = Lane {
        runners: runners.into_iter().map(|s| s.live).collect(),
        gate: Vec::new(),
    };
    let mut above: Vec<String> = out.runners.iter().map(|r| r.0.clone()).collect();
    while !above.is_empty() {
        let (under, rest) = left
            .into_iter()
            .partition::<Vec<Seen>, _>(|s| above.contains(&s.parent) && !s.agent);
        left = rest;
        above = under.iter().map(|s| s.live.0.clone()).collect();
        out.gate.extend(under.into_iter().map(|s| s.live));
    }
    out
}

// A `kill`'s pid operands: each word past its options (a signal, `-s <sig>`, `-n <num>`), a group's `-<pgid>` past `--` as its
// pgid.
fn pids(words: &[String]) -> Vec<String> {
    let (mut out, mut past, mut skip) = (Vec::new(), false, false);
    for w in words {
        if skip {
            skip = false;
        } else if past || !w.starts_with('-') {
            out.push(w.trim_start_matches('-').to_owned());
        } else if w == "--" {
            past = true;
        } else {
            skip = w == "-s" || w == "-n";
        }
    }
    out.retain(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    out
}

// Does a `pkill` (`full`: its `-f`) or `killall` (`exact`) pattern `pat` reach the process `r`?
fn reaches(pat: &str, full: bool, exact: bool, r: &Live) -> bool {
    let (_, line, comm) = r;
    if exact {
        return pat.rsplit('/').next() == Some(comm.as_str());
    }
    let hay = if full { line } else { comm };
    l7r_base::regex::build(pat).map_or_else(
        |_| hay.contains(pat),
        |re| re.is_match(hay).unwrap_or(false),
    )
}

// The first process of `live` the pattern of `pkill` or `killall` (`name`) with words `rest` reaches.
fn matched<'a>(name: &str, rest: &[String], live: &'a [Live]) -> Option<&'a Live> {
    let full = rest
        .iter()
        .any(|w| w == "--full" || (w.starts_with('-') && !w.starts_with("--") && w.contains('f')));
    let pat = rest.iter().rev().find(|w| !w.starts_with('-'))?;
    live.iter()
        .find(|r| reaches(pat, full, name == "killall", r))
}

// Whether a `pkill`'s words `rest` hold it to a parent, a process group or a session, or send no signal.
fn held(rest: &[String]) -> bool {
    let to = ["-P", "-g", "-s", "--parent", "--pgroup", "--session"];
    rest.iter()
        .any(|w| w == "-0" || to.iter().any(|t| w.starts_with(t)))
}

// Does the command `name` with words `rest` reach a runner of `live`?
fn hits(name: &str, rest: &[String], live: &[Live]) -> bool {
    if name == "kill" {
        // `kill -0 <pid>` only asks whether it lives (the no-poll guard's own wait names it): no signal is sent
        let probe = rest
            .iter()
            .zip(rest.iter().skip(1).chain([&String::new()]))
            .any(|(w, next)| w == "-0" || (w == "-s" && next == "0"));
        let targets = if probe { Vec::new() } else { pids(rest) };
        return live.iter().any(|(pid, _, _)| targets.contains(pid));
    }
    matched(name, rest, live).is_some()
}

// PROCESS: LANE_STOPPED_BY_COMMAND.kill_refused
// PROCESS: LANE_STOPPED_BY_COMMAND.gate_pattern
// The refusal `cmd` earns where one of its commands kills a live lane runner under `proc`, or by a pattern its gate.
pub(super) fn refusal(cmd: &str, proc: &Path) -> Option<String> {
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
        if hits(name, rest, &live.runners) {
            return Some(KILL.to_owned());
        }
        if name != "kill" && !held(rest) {
            if let Some(p) = matched(name, rest, &live.gate) {
                return Some(gate_refusal(p));
            }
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
    let proc = l7r_base::env::opt("BUILDER_POOL_PROC");
    let text = refusal(cmd, Path::new(proc.as_deref().unwrap_or("/proc")))?;
    fire("blocked", &shown, "lane-runner-killed");
    Some(vec![Answer::Refuse(text)])
}

#[cfg(test)]
mod tests;
