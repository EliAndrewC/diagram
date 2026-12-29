// PROCESS: SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers
// THE COMPILER CACHE'S SERVERS HOLD FEW PROCESS SLOTS (S2265): each thread is one of the container's, and at a count of them a builder is
// taken away. A server reads and writes files and compiles nothing, so its threads mostly stand idle.
//
// STARTED ON FOUR CORES ([`FEW_CORES`]), then given all: as it starts it makes two threads a core and never under 20, so it has 22 in place of
// 46 on this machine's 22 cores. Left on the four, builds that store what they compile were slower in 5 of 6 pairs: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-28/s2265-cache-servers/results.md`.
//
// ONE WHOSE RUN WAS STOPPED IS ENDED. A run stops its server as it ends (`shared.rs`), but one ended by a
// signal removes the directory of the server's socket and stops nothing. No build can ask such a server for anything, and it held its
// threads, each a process slot of the container's, until it had been idle for half an hour: 7 of the 10 servers standing on
// 2026-12-28T04:22Z were such. So each run that starts a server ends those first.
//
// THE RULE OF THAT: a process named `sccache`, started as a server, whose socket's directory is gone. The directory is made before the server
// starts and is removed after it is stopped, so no server a build can still ask is one. A run ended by SIGKILL leaves the directory, and
// so does a launcher's (`shared.rs`'s `TOOL`), whose server outlives the program that started it: those end when they have been idle.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use karo_os::signal::{send, Target, SIGTERM};

use super::run::{run, Ran};
use super::{alive, own};

const FEW_CORES: [&str; 3] = ["taskset", "-c", "0-3"];
// More cores than any machine has: the system gives those there are.
const ALL_CORES: [&str; 4] = ["-a", "-c", "-p", "0-1023"];
const NAME: &str = "sccache";
// What the cache itself puts in the environment of its server alone.
const SERVES: &[u8] = b"SCCACHE_START_SERVER=1";

// Each server in `proc`, with its socket, which the variable `socket` names.
fn servers(proc: &Path, socket: &str) -> Vec<(u32, PathBuf)> {
    let named = format!("{socket}=");
    let of = |pid: u32| {
        let at = proc.join(pid.to_string());
        let read = |file: &str| std::fs::read(at.join(file)).unwrap_or_default();
        if read("comm").trim_ascii() != NAME.as_bytes() {
            return None;
        }
        let told = read("environ");
        let mut told = told.split(|b| *b == 0);
        let serves = told.clone().any(|v| v == SERVES);
        let at = told.find_map(|v| v.strip_prefix(named.as_bytes()))?;
        serves.then(|| (pid, String::from_utf8_lossy(at).into_owned().into()))
    };
    alive::entries(proc).into_iter().filter_map(of).collect()
}

// Those on the socket `at`.
pub(super) fn serving(proc: &Path, socket: &str, at: &Path) -> Vec<u32> {
    let all = servers(proc, socket).into_iter();
    all.filter_map(|(pid, its)| (its == at).then_some(pid))
        .collect()
}

// Those whose socket has no directory.
pub(super) fn stranded(proc: &Path, socket: &str) -> Vec<u32> {
    let left = |(pid, at): (u32, PathBuf)| {
        let there = at.parent().is_none_or(Path::exists);
        (!there).then_some(pid)
    };
    let all = servers(proc, socket).into_iter();
    all.filter_map(left).collect()
}

// Those servers ended.
pub(super) fn end_stranded(proc: &Path, socket: &str) {
    for pid in stranded(proc, socket) {
        send(Target::Process(pid), SIGTERM);
    }
}

// The cache program `exe` told to start its server, with `settings`, whose `socket` names it; the server is looked for in `proc`.
pub(super) fn started(
    proc: &Path,
    exe: &Path,
    settings: &BTreeMap<String, String>,
    socket: &str,
) -> Ran {
    let [taskset, on, cores] = FEW_CORES;
    let exe = exe.display().to_string();
    let words = own(&[on, cores, &exe, "--start-server"]);
    let ran = run(taskset, &words, settings);
    let at = settings.get(socket).map(PathBuf::from).unwrap_or_default();
    for pid in serving(proc, socket, &at) {
        let mut words = own(&ALL_CORES);
        words.push(pid.to_string());
        run(taskset, &words, &BTreeMap::new());
    }
    ran
}
