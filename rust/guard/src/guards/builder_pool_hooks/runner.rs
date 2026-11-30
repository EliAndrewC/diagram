//! THE LANE'S RUNNER IS STOPPED BY ITS OWN COMMAND (464 T89): at 01:27Z on 2026-11-30 the session ran `kill 1387051`, the lane's
//! runner, and its `make land` gate ran on in the lane's tree, which the next runner reset under. A TERM to the runner now ends its
//! group (the lane crate's `runner/term.rs`), but a `kill -9` is caught by nothing, a `pkill` names no pid to check, and no hand
//! kill writes the runner's `stop` line. So a `kill`, `pkill` or `killall` whose target is a live `l7r-gate lane --work` process -
//! the lane's runner or the correctness tier's (`--work --tier check`) - is refused naming `make lane-stop NOW=1`, which ends each
//! runner's whole process group, the lane's then the correctness tier's (`lane.rs`'s `stop --now` arm), and writes their `stop`
//! lines. A `kill` operand is a pid (or `-<pgid>`) read against `/proc`; a `pkill`'s or `killall`'s pattern is matched as each
//! would match it - `-f` against the whole command line, else the process's name - over the live processes. A pid the walk cannot
//! read (`$pid`, `$(...)`) is not guessed at. `LANE_KILL_OK` with a reason of two words or more is the escape, checked first.

use std::path::Path;

use crate::protocol::{Answer, Event};
use crate::shared::escape::{escape_or_refuse, Escape};
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::shape::shlex;
use crate::shared::spelled;
use crate::shared::tree::{commands, shown};

pub(super) const KILL: &str = "BLOCKED (builder-pool): don't kill the lane's runner by hand. A plain kill can leave its make land gate running in the lane's tree, and no stop line is written.

Run: make lane-stop NOW=1 (ends the lane's and the correctness tier's runners, each whole process group, and writes their stop lines; without NOW=1 it stops after the batch in flight).
Otherwise append `# LANE_KILL_OK: <reason, two words or more>`.";

/// A live runner: its pid, its command line (spaces for NULs) and its name (`comm`).
type Live = (String, String, String);

/// Is `argv` (a `/proc/<pid>/cmdline` split at its NULs) a lane runner: `<dir>/l7r-gate lane --work ...`?
fn is_runner(argv: &[&str]) -> bool {
    matches!(argv, [exe, "lane", "--work", ..] if exe.rsplit('/').next() == Some("l7r-gate"))
}

/// Process `pid` under `proc`, where it is a lane runner.
fn runner(proc: &Path, pid: String) -> Option<Live> {
    let line = std::fs::read(proc.join(&pid).join("cmdline")).ok()?;
    let line = String::from_utf8_lossy(&line);
    let argv: Vec<&str> = line.split('\0').filter(|w| !w.is_empty()).collect();
    if !is_runner(&argv) {
        return None;
    }
    let comm = std::fs::read_to_string(proc.join(&pid).join("comm")).unwrap_or_default();
    Some((pid, argv.join(" "), comm.trim_end().to_owned()))
}

/// The live lane runners under `proc`.
fn runners(proc: &Path) -> Vec<Live> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|pid| pid.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|pid| runner(proc, pid))
        .collect()
}

/// A `kill`'s pid operands: each word past its options (a signal, `-s <sig>`, `-n <num>`), a group's `-<pgid>` past `--` as its
/// pgid.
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

/// Does a `pkill` (`full`: its `-f`) or `killall` (`exact`) pattern `pat` reach the runner `r`?
fn reaches(pat: &str, full: bool, exact: bool, r: &Live) -> bool {
    let (_, line, comm) = r;
    if exact {
        return pat.rsplit('/').next() == Some(comm.as_str());
    }
    let hay = if full { line } else { comm };
    crate::shared::regex::build(pat).map_or_else(
        |_| hay.contains(pat),
        |re| re.is_match(hay).unwrap_or(false),
    )
}

/// Does the command `name` with words `rest` reach a runner of `live`?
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
    let full = rest
        .iter()
        .any(|w| w == "--full" || (w.starts_with('-') && !w.starts_with("--") && w.contains('f')));
    rest.iter()
        .rev()
        .find(|w| !w.starts_with('-'))
        .is_some_and(|p| live.iter().any(|r| reaches(p, full, name == "killall", r)))
}

/// The refusal `cmd` earns where one of its commands kills a live lane runner under `proc`.
pub(super) fn refusal(cmd: &str, proc: &Path) -> Option<&'static str> {
    let mut live: Option<Vec<Live>> = None;
    for piece in commands(cmd) {
        let piece = shown(&piece);
        let toks =
            shlex(&piece).unwrap_or_else(|| piece.split_whitespace().map(str::to_owned).collect());
        let toks = &toks[spelled::command_at(&toks)..];
        let Some((first, rest)) = toks.split_first() else {
            continue;
        };
        let name = spelled::name_of(first);
        if matches!(name, "kill" | "pkill" | "killall")
            && hits(name, rest, live.get_or_insert_with(|| runners(proc)))
        {
            return Some(KILL);
        }
    }
    None
}

/// The guard's answer to `cmd` where it names a kill: escaped, refused for an escape with no reason, or refused for a kill of a
/// live runner (`BUILDER_POOL_PROC`, a test's `/proc`); None where it kills no runner.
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
    let proc = crate::shared::env::opt("BUILDER_POOL_PROC").unwrap_or_else(|| "/proc".to_owned());
    let text = refusal(cmd, Path::new(&proc))?;
    fire("blocked", &shown, "lane-runner-killed");
    Some(vec![Answer::Refuse(text.to_owned())])
}

#[cfg(test)]
mod tests;
// GUARD_EDIT_OK: feature 464 T89 - adding an operation, a kill of the lane runner refused naming make lane-stop NOW=1
