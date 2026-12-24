// A TEST RUN LEAVES NO PROCESS BEHIND. One that outlives its test, such as a stand-in session's `sleep`, goes unseen: `drain.rs` names
// only a process that holds the run's output pipe. The leak pin (`leak_checked`) runs a crate's tests with a `TMPDIR` of the run's own,
// and every process the tests start inherits it, wherever it is reparented once its parent exits. So once the run is over, every
// process still alive whose environment holds exactly that `TMPDIR` is one the tests left: named, ended (SIGKILL), and the crate
// failed, as a file left in the directory fails it.
//
// It reads the environment and does not use a process group, because `land`'s stop sends TERM to the process groups it holds
// (`rust/gate/crates/land_run/src/stop.rs`), and a test run in a group of its own would escape that. A test process that clears its
// environment escapes this check; none is known to. A zombie has ended already and is not named. The environment is read from
// `/proc/<pid>/environ`, which holds it as it was at the process's exec.

use std::path::Path;
use std::time::Duration;

use super::alive::stat;

// How long a process found left gets to end on its own before it is looked for once more and named: a GUESS knob. It is slack for a
// child a test has signalled and not yet seen end on a loaded machine, where 100 ms is thin. A second is cheap: it is waited only where
// something was found, never on a clean run, while a falsely red batch gate costs about ten minutes and an arbiter round.
// PROCESS: `COMPILER_RUNS_SUPERVISED.leaks_named`
pub(super) const GRACE: Duration = Duration::from_secs(1);

// SIGKILL: a process a test left is ended outright, since nothing of it is wanted.
const SIGKILL: i32 = 9;

// Each process of `proc` but `me`, alive and not a zombie, whose environment holds `TMPDIR=<tmp>` exactly, as its pid and
// `pid N (its command line)`, in pid order.
pub(super) fn marked(proc: &Path, tmp: &Path, me: u32) -> Vec<(u32, String)> {
    let want = format!("TMPDIR={}", tmp.display());
    let mut found = Vec::new();
    for entry in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let at = entry.path();
        let environ = std::fs::read(at.join("environ")).unwrap_or_default();
        // its state is asked of a run's own alone: the machine has hundreds of others
        if pid == me
            || !String::from_utf8_lossy(&environ)
                .split('\0')
                .any(|w| w == want)
        {
            continue;
        }
        let state = std::fs::read_to_string(at.join("stat"))
            .ok()
            .and_then(|s| stat(&s))
            .map(|s| s.0);
        if state.is_some_and(|s| s != "Z") {
            let line = std::fs::read(at.join("cmdline")).unwrap_or_default();
            let words: Vec<String> = line
                .split(|b| *b == 0)
                .filter(|w| !w.is_empty())
                .map(|w| String::from_utf8_lossy(w).into_owned())
                .collect();
            found.push((pid, format!("pid {pid} ({})", words.join(" "))));
        }
    }
    found.sort();
    found
}

// The processes the run with `TMPDIR` `tmp` left, named and ended: those found, and found again after
// `grace` ([`GRACE`], or a test's own).
// PROCESS: `COMPILER_RUNS_SUPERVISED.leaks_named`
pub(super) fn ended(tmp: &Path, grace: Duration) -> Vec<String> {
    // where a test's run started no process, none is left; no other build asks
    #[cfg(test)]
    if !super::tests::fakes::started_in(tmp) {
        return Vec::new();
    }
    let proc = Path::new("/proc");
    let me = std::process::id();
    let first = marked(proc, tmp, me);
    if first.is_empty() {
        return Vec::new();
    }
    std::thread::sleep(grace);
    let left: Vec<(u32, String)> = marked(proc, tmp, me)
        .into_iter()
        .filter(|p| first.contains(p))
        .collect();
    for (pid, _) in &left {
        // one process the run's own tests started, sent through `l7r_base::signal`, which never signals pid 0 or 1
        l7r_base::signal::send(l7r_base::signal::Target::Process(*pid), SIGKILL);
    }
    left.into_iter().map(|p| p.1).collect()
}
