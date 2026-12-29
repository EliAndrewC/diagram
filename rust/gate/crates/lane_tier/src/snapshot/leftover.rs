// The check that a killed runner left running, and the check another live run refuses.
//
// Memguard, or any KILL, ends the runner's pid alone, and the `make` it had started runs on in the tier's tree. The next runner would
// move that tree under it, and its own check would be refused by the leftover's lock (`karo_gate_rustc`'s `runlock.rs`). So each check
// the runner starts is recorded in [`RECORD`] while it runs ([`recorded`]), and the record is gone when the check has ended. A record
// that stands before the tree is brought is a dead runner's: what is left of that check is ended first ([`ended`]).
//
// A check refused all the same, by a run nothing here started, has judged nothing. It is asked again once that run is gone ([`asked`]),
// its refusal taken out of the attempt's file, so no change is charged for it and no search is begun. `make develop-fix` reads its checks
// the same way.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use karo_gate_rustc_base::refused_by;
use karo_os::signal::{send, Target, SIGKILL, SIGTERM};
use serde_json::{json, Value};

use super::{line, run_make, untested};
use crate::dispatch::builder::descendants;
use crate::log;

// The running check's record in the lane's directory.
const RECORD: &str = "check-running.json";
// How long a leftover has to end after a TERM, and again after a KILL.
// PROCESS: GUESS - ten seconds; a make and its cargo end within one of a TERM
const GRACE: Duration = Duration::from_secs(10);
// How often a process is looked at again.
// PROCESS: GUESS - a quarter of a second against runs of minutes; a look reads one file of `/proc` a process
const POLL: Duration = Duration::from_millis(250);
// How many refusals naming no live run make the check's own result. A run that ended between its refusal and the look is one; three in a
// row are a failing test's words, not a run's refusal.
// PROCESS: GUESS
const UNHELD: usize = 3;

// A live process: its pid, its process group and its start in clock ticks since boot, by which a reused pid is another process.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Proc {
    pid: u32,
    group: u32,
    start: u64,
}

fn proc() -> &'static Path {
    Path::new("/proc")
}

// The process `pid`; none where it is gone, or a zombie, which runs nothing.
fn seen(pid: u32) -> Option<Proc> {
    let stat = std::fs::read_to_string(proc().join(pid.to_string()).join("stat")).ok()?;
    let fields: Vec<&str> = stat[stat.rfind(')')? + 1..].split_whitespace().collect();
    (*fields.first()? != "Z").then_some(Proc {
        pid,
        group: fields.get(2)?.parse().ok()?,
        start: fields.get(19)?.parse().ok()?,
    })
}

fn record(common: &Path) -> PathBuf {
    common.join(log::DIR).join(RECORD)
}

// The production check run ([`super::make`]), recorded while it runs.
pub fn recorded(common: &Path, tree: &Path, target: &str, attempt: &Path) -> i32 {
    let path = record(common);
    let code = run_make(tree, target, attempt, &|pid| {
        if let Some(p) = seen(pid) {
            let said = json!({"pid": pid, "start": p.start, "group": p.group, "tree": tree, "target": target});
            let _ = std::fs::write(&path, said.to_string());
        }
    });
    let _ = std::fs::remove_file(&path);
    code
}

// What still runs of the check `said` records: its `make` with all under it, and, where the runner that led its group is gone, what of
// that group stands in the check's tree, so a child whose `make` died is found too. This process's own group is never read so.
fn left(said: &Value) -> Vec<Proc> {
    let number = |k: &str| said[k].as_u64().and_then(|n| u32::try_from(n).ok());
    let make = number("pid").and_then(seen);
    let make = make.filter(|p| said["start"] == p.start);
    let mut found: Vec<Proc> = make.into_iter().collect();
    let under = make.map_or_else(Vec::new, |p| descendants(proc(), p.pid));
    found.extend(under.into_iter().filter_map(seen));
    let own = seen(std::process::id()).map(|p| p.group);
    let group = number("group").filter(|g| Some(*g) != own && seen(*g).is_none());
    let tree = said["tree"].as_str().unwrap_or("/");
    let stands = |p: &Proc| {
        std::fs::read_link(proc().join(p.pid.to_string()).join("cwd"))
            .is_ok_and(|at| at.starts_with(tree))
    };
    let pids = std::fs::read_dir(proc()).into_iter().flatten().flatten();
    let all = pids.filter_map(|e| seen(e.file_name().to_str()?.parse().ok()?));
    let strays = all.filter(|p| Some(p.group) == group && !found.contains(p) && stands(p));
    let strays: Vec<Proc> = strays.collect();
    found.extend(strays);
    found
}

// PROCESS: RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red
// Ends what a killed runner's check left running, before the tier's tree is moved: a TERM, then a KILL to what outlives it. One
// `leftover` line names the check and its pids.
//
// # Errors
//
// A process that outlived them, or the line that could not be written. The record then stands, and the next start tries again.
pub(super) fn ended(common: &Path) -> Result<(), String> {
    ended_by(common, &[SIGTERM, SIGKILL], GRACE)
}

// [`ended`] by `signals` in turn, each given `grace`.
pub(super) fn ended_by(common: &Path, signals: &[i32], grace: Duration) -> Result<(), String> {
    let path = record(common);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    let said: Value = serde_json::from_str(&text).unwrap_or_default();
    let mut living = left(&said);
    if !living.is_empty() {
        let pids: Vec<u32> = living.iter().map(|p| p.pid).collect();
        line(
            common,
            "leftover",
            &json!({"target": said["target"], "tree": said["tree"], "pids": pids}),
        )?;
        for sig in signals {
            living = signaled(&said, living, (*sig, grace));
        }
        if let Some(p) = living.first() {
            return Err(format!(
                "the check a killed runner left running ({}, pid {}) did not end - the tier's tree is not moved under it",
                said["target"], p.pid
            ));
        }
    }
    let _ = std::fs::remove_file(&path);
    Ok(())
}

// `sig` sent to each of `living`, waited on for `grace`; what still lives, with what the check started meanwhile.
fn signaled(said: &Value, mut living: Vec<Proc>, (sig, grace): (i32, Duration)) -> Vec<Proc> {
    for p in &living {
        send(Target::Process(p.pid), sig);
    }
    let began = Instant::now();
    loop {
        living.retain(|p| seen(p.pid).is_some_and(|now| now.start == p.start));
        let new = left(said).into_iter().filter(|p| !living.contains(p));
        let new: Vec<Proc> = new.collect();
        living.extend(new);
        if living.is_empty() || began.elapsed() >= grace {
            return living;
        }
        std::thread::sleep(POLL);
    }
}

// PROCESS: RED_CHARGED_TO_ITS_CAUSE.unrun_check_is_no_red
// The exit of the check `target` as `make` runs it into `attempt`, run again each time another live run's lock refused it, once that
// run has ended. One `check-refused` line names each refusal and its holder.
pub(crate) fn asked(common: &Path, target: &str, attempt: &Path, make: &dyn Fn() -> i32) -> i32 {
    let before = std::fs::metadata(attempt).map_or(0, |m| m.len());
    let mut unheld = 0;
    loop {
        let code = make();
        if code == 0 {
            return code;
        }
        let output = untested::output(attempt, usize::try_from(before).unwrap_or(0));
        let Some(pid) = refused_by(&output) else {
            return code;
        };
        let holder = seen(pid);
        unheld = if holder.is_some() { 0 } else { unheld + 1 };
        if unheld == UNHELD {
            return code;
        }
        let _ = line(
            common,
            "check-refused",
            &json!({"target": target, "pid": pid, "attempt": attempt.to_string_lossy()}),
        );
        while holder.is_some() && seen(pid) == holder {
            std::thread::sleep(POLL);
        }
        let file = std::fs::OpenOptions::new().write(true).open(attempt);
        let _ = file.and_then(|f| f.set_len(before));
    }
}
