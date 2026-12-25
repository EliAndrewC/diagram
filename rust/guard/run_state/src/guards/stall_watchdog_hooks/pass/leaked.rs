// A PROCESS NOBODY REAPS IS NAMED. A session shell's pipeline can outlive the agent that started it, and until it ends the finished
// agent still shows as waiting on a shell; a test's stand-in process can outlive its test by days. Each pass names, once each, every
// process older than [`LEAK_AGE`] that is either under a live session through a shell the session started (its Bash tool's; the
// session's own long-lived children, its MCP servers, are not under a shell), or runs from or in the tests' scratch directory
// (`l7r_base::tempdir::SUBDIR`). It names and kills nothing: only the session knows whether a shell's run is meant to be long.
//
// Passed over: the coordinator's `make watchdog`, and the hook entries that run it and its guard, which by design run until they have
// something to tell the session, however long that is - with every process under it and every parent of it below its session (the shell it runs in). Every other wait is named past the
// bound: a wait whose condition can never come is what a leak looks like, and naming a healthy one past six hours costs one log line.

use std::collections::HashSet;
use std::path::Path;

use serde_json::Value;

use super::{human, listed, text, watchdog_make, whole, Paths};
use l7r_base::log::civil;

// GUESS, a knob (`STALL_LEAK_AGE`): six hours. A Bash tool's background run is ended by the harness at 2 h (its cap, 7,200,000
// ms), a test within minutes, a gate run by 1,300 s in all but one of 1,052 runs (`LONG_RUN`'s figures); six hours is past
// them all with room, and the leaks met before it was set were 20 hours old and more.
// PROCESS: `STALLED_SESSION_MARKED.leak_named`
pub(crate) const LEAK_AGE: f64 = 21_600.0;

// The shells a session's tool calls run in, by their `comm`.
const SHELLS: [&str; 3] = ["bash", "sh", "zsh"];

// A process's `stat` as read here: its name, its parent and its start, in ticks since boot.
struct Stat {
    comm: String,
    parent: u64,
    ticks: u64,
}

fn stat(dir: &Path) -> Option<Stat> {
    let all = std::fs::read_to_string(dir.join("stat")).ok()?;
    let (head, rest) = all.rsplit_once(')')?;
    let comm = head.split_once('(')?.1.to_owned();
    let fields: Vec<&str> = rest.split_whitespace().collect();
    Some(Stat {
        comm,
        parent: fields.get(1)?.parse().ok()?,
        ticks: fields.get(19)?.parse().ok()?,
    })
}

fn argv(dir: &Path) -> Vec<String> {
    std::fs::read(dir.join("cmdline"))
        .unwrap_or_default()
        .split(|c| *c == 0)
        .filter(|a| !a.is_empty())
        .map(|a| String::from_utf8_lossy(a).into_owned())
        .collect()
}

// Long by design: the coordinator's `make watchdog`, and the two hook entries that run it and its guard.
// PROCESS: `STALLED_SESSION_MARKED.leak_named`
fn by_design(argv: &[String]) -> bool {
    watchdog_make(argv)
        || argv
            .iter()
            .any(|a| a == "--watchdog-start" || a == "--watchdog-guard")
}

// A process left behind: its pid, its key (pid and start), its age, its command line and where it was found.
pub(crate) struct Leak {
    pub pid: String,
    pub key: String,
    pub seconds: u64,
    pub command: String,
    pub place: String,
}

// The process at `dir` and its parents in turn, up to and not past a session's process or init: each pid with its `stat`, and
// the session reached, if one was. Bounded at 64 steps as `descends` is, so a cycle in a fake or racing `/proc` ends.
fn chain<'s>(
    p: &Paths,
    dir: &Path,
    sessions: &'s [(u64, String)],
) -> (Vec<(u64, Stat)>, Option<&'s str>) {
    let mut out = Vec::new();
    let mut at = dir.to_path_buf();
    for _ in 0..64 {
        let pid = at
            .file_name()
            .and_then(|n| n.to_string_lossy().parse().ok())
            .unwrap_or_default();
        let Some(s) = stat(&at) else { break };
        let parent = s.parent;
        out.push((pid, s));
        if let Some((_, words)) = sessions.iter().find(|(pid, _)| *pid == parent) {
            return (out, Some(words));
        }
        if parent <= 1 {
            break;
        }
        at = p.proc.join(parent.to_string());
    }
    (out, None)
}

// Every pid long by design ([`by_design`]) or a parent of one below its session - the shell a `make watchdog` runs in is as long
// as its make.
fn by_design_pids(p: &Paths, sessions: &[(u64, String)]) -> HashSet<u64> {
    listed(&p.proc)
        .iter()
        .filter(|d| by_design(&argv(d)))
        .flat_map(|d| chain(p, d, sessions).0.into_iter().map(|(pid, _)| pid))
        .collect()
}

// Where the process at `dir` stands: under a live session's shell (the session in words), or in the tests' scratch directory;
// None for any other, or one long by design, a parent of one, or under one.
fn place(
    p: &Paths,
    dir: &Path,
    sessions: &[(u64, String)],
    exempt: &HashSet<u64>,
) -> Option<String> {
    let scratch = format!("/{}/", l7r_base::tempdir::SUBDIR);
    let (up, session) = chain(p, dir, sessions);
    if up.iter().any(|(pid, _)| exempt.contains(pid)) {
        return None;
    }
    let shell = up
        .last()
        .is_some_and(|(_, s)| SHELLS.contains(&s.comm.as_str()));
    if let (Some(words), true) = (session, shell) {
        return Some(format!("under {words}"));
    }
    let cwd = std::fs::read_link(dir.join("cwd")).unwrap_or_default();
    (argv(dir).iter().any(|a| a.contains(&scratch)) || cwd.to_string_lossy().contains(&scratch))
        .then(|| format!("under /{}", l7r_base::tempdir::SUBDIR))
}

// The sessions' pids, each with its words.
fn session_pids(regs: &[Value]) -> Vec<(u64, String)> {
    regs.iter()
        .filter_map(|e| {
            let pid = e.get("pid")?;
            let pid = pid.as_u64().or_else(|| pid.as_str()?.parse().ok())?;
            Some((
                pid,
                format!("session {} ({})", text(e, "name"), text(e, "sessionId")),
            ))
        })
        .collect()
}

// Every process older than the bound under a live session's shell or the tests' scratch directory, oldest first.
// PROCESS: `STALLED_SESSION_MARKED.leak_named`
pub(crate) fn leaks(p: &Paths, regs: &[Value], now: f64) -> Vec<Leak> {
    let Some(boot) = std::fs::read_to_string(p.proc.join("stat"))
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("btime ")?.trim().parse::<u64>().ok())
        })
    else {
        return Vec::new();
    };
    let sessions = session_pids(regs);
    let exempt = by_design_pids(p, &sessions);
    let mut out: Vec<Leak> = listed(&p.proc)
        .iter()
        .filter(|d| {
            d.file_name()
                .is_some_and(|n| n.to_string_lossy().bytes().all(|c| c.is_ascii_digit()))
        })
        .filter_map(|d| {
            let s = stat(d)?;
            let seconds = whole(now).saturating_sub(boot + s.ticks / 100);
            if seconds < whole(p.leak_age) {
                return None;
            }
            let pid = d.file_name()?.to_string_lossy().into_owned();
            Some(Leak {
                key: format!("{pid}:{}", s.ticks),
                place: place(p, d, &sessions, &exempt)?,
                command: argv(d).join(" "),
                pid,
                seconds,
            })
        })
        .collect();
    out.sort_by_key(|l| std::cmp::Reverse(l.seconds));
    out
}

// The pass's lines for the leaks not named before, each once (its pid and start its key, so a reused pid is named afresh); the
// state file `leaked` keeps the keys of those still standing. A dry run names every one and writes nothing.
// PROCESS: `STALLED_SESSION_MARKED.leak_named`
pub(crate) fn leak_lines(p: &Paths, regs: &[Value], now: f64) -> Vec<String> {
    let found = leaks(p, regs, now);
    let path = p.state.join("leaked");
    let told = std::fs::read_to_string(&path).unwrap_or_default();
    let (year, month, day, hour, minute, second) = civil(whole(now));
    let verb = if p.dry { "would name leaked" } else { "leaked" };
    let said = found
        .iter()
        .filter(|l| p.dry || !told.lines().any(|k| k == l.key))
        .map(|l| {
            format!(
                "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z {verb} process {} alive {} {}: {}",
                l.pid,
                human(l.seconds),
                l.place,
                l.command
            )
        })
        .collect();
    if !p.dry {
        let keys: String = found.iter().map(|l| l.key.clone() + "\n").collect();
        let _ = std::fs::write(&path, keys);
    }
    said
}

#[cfg(test)]
mod tests;
