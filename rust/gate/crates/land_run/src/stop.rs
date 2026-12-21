// A STOPPED LANDING STOPS ITS RUNS (405 T79): a landing stopped by hand left its gate and the cohort beside it running as orphans
// (batch 6). On TERM the landing ignores a second TERM, ends the process group of every gate and cohort it started ([`hold`]), then its
// own group - `make done` and the other runs it waits on run there - and exits 143, as `land.py`'s `_stopped` did. `make land-stop`
// ([`stop`]) sends that TERM to this tree's landing.
//
// The catch is the guard's one INT and TERM handler (`l7r_base::tempdir::before_exit`), which runs [`stopped`] first and then
// removes the process's scratch directories and exits as the signal would: a handler of the land's own was replaced the moment an
// in-process call made its first `TempDir` (the differential's stopped landing, 2026-11-12: exit 143 with its gate left running). An INT
// (a Ctrl-C) stops nothing more than the guard's handler does: `land.py`'s `KeyboardInterrupt` ran no `_stopped` either.
//
// Every TERM is sent through `l7r_base::signal` (468 T190): a group by its id - this process's own by `getpgrp(2)`, never kill(0)
// - and never to pid 0, 1 or one past `i32`.
//
// The crate's one use of `unsafe`: `signal(2)` and `getpgrp(2)` from the C library std already links, there being no safe form of
// them in std.

use std::path::Path;
use std::sync::Mutex;

// The process groups this landing started and still runs: its gates and its cohort.
static RUNNING: Mutex<Vec<u32>> = Mutex::new(Vec::new());

use l7r_base::signal::{Target, SIGTERM};

// `SIG_IGN`.
const IGNORE: usize = 1;

extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
    fn getpgrp() -> i32;
}

// The process group `pgid` (a child started in its own) sent TERM; false where none is left to signal.
pub(super) fn kill_group(pgid: u32) -> bool {
    l7r_base::signal::send(Target::Group(pgid), SIGTERM)
}

// A process group the landing started, stopped with it.
pub fn hold(pgid: u32) {
    if let Ok(mut running) = RUNNING.lock() {
        running.push(pgid);
    }
}

// A process group that has ended, or been stopped.
pub fn release(pgid: u32) {
    if let Ok(mut running) = RUNNING.lock() {
        running.retain(|p| *p != pgid);
    }
}

// TERM caught for the rest of the process.
pub(super) fn catch_term() {
    l7r_base::tempdir::before_exit(stopped);
}

// `_stopped`, on TERM: TERM ignored from here, every held group stopped, then the landing's own group (the gate's `make` and every run
// it waits on); the guard's handler then exits 143.
fn stopped(signum: i32) {
    if signum != SIGTERM {
        return;
    }
    // SAFETY: ignoring a signal installs no handler
    unsafe {
        signal(SIGTERM, IGNORE);
    }
    stop_groups();
}

// Every held group, then this process's own, sent TERM; then each held group sent TERM until no member is left, then KILL (477
// T266, `long_runs.rs`'s `end_group`, as `stop_cohort` ends its cohort since 477 T241): one TERM could land on a member between its
// fork and its exec, the shell's trap still its handler, and be swallowed, the member outliving the stop. The landing's own group
// has its one TERM alone: the landing is a member of it, so it is never empty, and a KILL there would end the handler before its
// exit 143 and its scratch directories' removal.
fn stop_groups() {
    let held = RUNNING.lock().map(|r| r.clone()).unwrap_or_default();
    for pgid in &held {
        kill_group(*pgid);
    }
    // SAFETY: getpgrp(2) only reads the caller's process group id
    let own = unsafe { getpgrp() };
    l7r_base::signal::send(Target::Group(own.unsigned_abs()), SIGTERM);
    for pgid in held {
        super::long_runs::end_group(pgid);
    }
}

// This tree's running landings: the `l7r-gate land` processes ([`is_landing`]) whose working directory is `root`, never this one - nor the `sh -c`
// recipe shell or `make` above it, whose command lines name the command too (405 T90: a SIGTERM aimed at the first process match hit
// the recipe shell, so the landing's cleanup never ran and its gate ran on). `land.py` matched a python process running
// `scripts/land.py`; the Rust land is the binary itself (`l7r-gate.sh` execs it), so it matches that (feature 449 T121).
pub(super) fn landing_pids(root: &Path, proc: &Path) -> Vec<i32> {
    let me = std::process::id();
    let root = root.canonicalize().unwrap_or(root.to_path_buf());
    let mut out: Vec<i32> = Vec::new();
    for entry in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        if pid == me || !name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(cmdline) = std::fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        let cwd = entry.path().join("cwd");
        let cwd = cwd.canonicalize().unwrap_or(cwd);
        let args: Vec<&[u8]> = cmdline.split(|b| *b == 0).collect();
        if is_landing(&args) && cwd == root {
            out.extend(i32::try_from(pid));
        }
    }
    out.sort_unstable();
    out
}

// Whether the command line `args` runs a landing: `l7r-gate land ...`, or the lane program's step that runs one under the lane's hold
// (499 T38: `l7r-gate-lane lane-step land-held <reply file>`, the land program's `make land` asking it, its own words on stdin).
fn is_landing(args: &[&[u8]]) -> bool {
    let name = |a: &[u8]| {
        String::from_utf8_lossy(a)
            .rsplit('/')
            .next()
            .map(str::to_owned)
    };
    match args {
        [exe, verb, ..] if *verb == b"land" => name(exe).as_deref() == Some("l7r-gate"),
        [exe, verb, step, ..] if *verb == b"lane-step" && *step == b"land-held" => {
            matches!(name(exe).as_deref(), Some("l7r-gate" | "l7r-gate-lane"))
        }
        _ => false,
    }
}

// How long `make land-stop` waits for the landings it sent TERM to end before it lifts their hold: the handler stops its groups and
// exits in milliseconds (`a_running_landing_is_sent_term`), so 10 s is a GUESS cap with room for a loaded machine.
const STOP_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

// `make land-stop`: TERM to this tree's landing, whose handler stops its gate and cohort ([`stopped`]); then, once every landing it
// stopped has ended, `hold`'s [`super::HandHold::lift_stopped`] - the hold a hand landing placed (461 T186: the handler exits 143 past `main_held`'s lift, so the hold
// stood until the pool-idle Stop rule named it at `LANE_HOLD_STALE_S`). Lifting is the stop's, outside the handler: a release writes
// the lane's log and may start its runner, no work for a signal handler.
// PROCESS: `LANE_HOLD_RELEASED.hand_landing_holds`
//
// # Errors
// A landing that ended between the look and the signal, as `os.kill` raised `ProcessLookupError`.
pub fn stop(
    root: &Path,
    proc: &Path,
    say: &mut dyn FnMut(&str),
    hold: &dyn super::HandHold,
) -> Result<i32, String> {
    stop_within(root, proc, say, &|| hold.lift_stopped(), STOP_WAIT)
}

// [`stop`], its wait for the stopped landings `wait`.
pub(super) fn stop_within(
    root: &Path,
    proc: &Path,
    say: &mut dyn FnMut(&str),
    lift: &dyn Fn(),
    wait: std::time::Duration,
) -> Result<i32, String> {
    let pids = landing_pids(root, proc);
    for pid in &pids {
        if !l7r_base::signal::send(Target::Process(pid.unsigned_abs()), SIGTERM) {
            return Err(format!(
                "ProcessLookupError: [Errno 3] No such process: {pid}"
            ));
        }
    }
    let shown: Vec<String> = pids.iter().map(ToString::to_string).collect();
    say(&if pids.is_empty() {
        format!("land-stop: no landing running in {}", root.display())
    } else {
        format!("land-stop: stopped {}", shown.join(", "))
    });
    // a hold is lifted only for a landing stopped here and ended: with none running, a standing hold is no stopped landing's to lift
    if let Some(pid) = pids.iter().find(|p| !ended(proc, **p, wait)) {
        say(&format!("land-stop: {pid} has not ended yet - the hold it placed stands; make lane-release lifts it"));
    } else if !pids.is_empty() {
        lift();
    }
    Ok(0)
}

// Whether the process `pid` under `proc` has ended within `wait`: its `stat` gone or unreadable, or its state a zombie's.
pub fn ended(proc: &Path, pid: i32, wait: std::time::Duration) -> bool {
    let stat = proc.join(pid.to_string()).join("stat");
    let gone = || {
        std::fs::read_to_string(&stat).map_or(true, |s| {
            s.rsplit_once(')')
                .is_some_and(|(_, rest)| rest.trim_start().starts_with('Z'))
        })
    };
    let until = std::time::Instant::now() + wait;
    loop {
        if gone() {
            return true;
        }
        if std::time::Instant::now() >= until {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

#[cfg(test)]
pub mod tests;
