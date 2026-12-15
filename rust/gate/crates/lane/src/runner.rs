//! THE LANE'S RUNNER (feature 461 T12, plan D2, data-model.md "Recovery"): ONE detached `l7r-gate lane --work <common>` a clone, as
//! `make page-session`'s runner starts `page-session --work` (`pages`' `runner.rs`). `make lane-start` - and, from phase 2's base, every
//! hand-in ([`on_hand_in`]) - starts it through `setsid`, so it has a session and a process group of its own, its standard streams
//! `/dev/null` and none of the caller's descriptors (a caller reading the start through a pipe would otherwise wait for the RUNNER to
//! end, as the page-session launch's first run did). It holds `l7r-lane/lane.lock` of the git common directory by `flock`; the lock is
//! the truth of whether a runner lives, and the pid written into the file is named only while the lock is held AND by a process that
//! holds the lock itself ([`holder`], 461 T62: a new runner takes the lock before it writes its pid, so for an instant the file still
//! names the last, killed runner). A second start finds the lock held and is a no-op naming the first's pid.
//!
//! ITS LOOP ([`work`]), each [`POLL_S`]: a stop request naming this runner ends it; a hand-in the runner has not seen moves the idle
//! clock; the batch step runs (T14's [`run::step`]: forms D5's batch where none is open and runs it); and [`LANE_IDLE_S`] with no
//! new hand-in, no batch run and no open batch awaiting the session (its tier review, its fix-up or the fix-up's check, 464 T59)
//! ends it. The clock runs from the newest hand-in, not from "nothing waiting", so a runner over a hand-in it cannot yet batch
//! still idles out. Every start and stop is a line of the lane's log, with `pid` and `why` and never a
//! `batch` field: `log::state_of` reads a `stop` naming a batch as that batch `stopped`, which Recovery skips.
//!
//! RECOVERY: at start the log's last batch, where open (neither `landed` nor `stopped`), is handed to the resume step with the
//! changes its own lines leave ([`remaining`]: not ejected); the production step asks `origin/main` too and runs them as a new attempt
//! on the tree brought to `origin/main` again ([`run::resume`], T14). Its `start` line says `resume <batch>`.
//!
//! THE STOP ([`stop`], `make lane-stop`): a request file naming the runner's pid, which the runner reads between batches, so the batch
//! in flight finishes first; the stop waits [`STOP_WAIT_S`] for it and otherwise says it is asked. `NOW=1` ends the runner's process
//! group at once (TERM, then KILL past the wait), as `make land-stop` stops a landing, and the STOPPER writes the `stop` line, which
//! the killed runner cannot; its open batch is resumed at the next start. A request no runner read (it was killed) names a pid that is
//! not the next runner's, which drops it at its start.
//!
//! THE HOLD (461 T152, `crate::hold`, `l7r_shared::lane_hold`): while `l7r-lane/hold.json` stands, [`start`] starts no runner and is
//! refused naming it, a hand-in ([`on_hand_in`]) is told it is queued, a runner coming up leaves before its lock ([`work_cli`]) and
//! the loop ends between batches, its `stop` line `why` [`HELD`] - the hold asks that stop itself, with no stop request.
//!
//! THE RUNNER IS THE BUILD OF THE TREE IT SERVES (461 T153): the lane's tree moves under a live runner - a start that could not
//! bring it (a hand landing held it), every batch's reset to `origin/main`, a landed batch that changed the lane's own code - and
//! the launcher then rebuilds the tree's `l7r-gate` while the runner goes on as the binary before it. So before a batch is formed,
//! and before an open one is resumed, the runner brings the tree, waits on its tool's build and compares that build's id with its
//! own ([`built::tool_moved`]); where they differ it writes its `stop` line saying so and REPLACES ITSELF, `exec(3)`, with the tree's
//! launcher ([`work_cli`], [`exec_live`]), the batch not yet formed or left open for the new image's Recovery. The pid, the process
//! group and the lock are kept - the lock's descriptor is handed down ([`LOCK_FD`], [`adopt`]), never let go - so there is no
//! instant with no runner: a `make lane-stop` asked at any time names the pid the new image has, and `NOW=1` ends the group it is
//! in. Its `start` line carries `built`, the commit its tool was built from, which `make lane` shows beside `origin/main`'s
//! ([`built_line`]).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use l7r_gate_core::Reply;
use l7r_shared::tool::flock_within;
use serde_json::json;

use crate::log::{self, Batch};

mod built;
mod left;
pub use left::remaining;
use left::same;
pub mod check;
pub(crate) mod clone_of;
mod probe;
pub mod run;
mod settle;
pub mod supervise;
mod term;

pub(crate) use built::tool_moved_said;
use built::{build, keep};
pub use built::{built_from, built_line, tools_ref, Moved};
use probe::{free, release};

/// The `why` of the `stop` line of a runner a hold ended (461 T152), and of one that left at its start under a hold.
pub const HELD: &str = "make lane-hold";
/// The runner's lock, in the lane's directory.
pub const LOCK: &str = "lane.lock";
/// The stop request `make lane-stop` leaves for the runner, in the lane's directory.
pub const STOP: &str = "stop-request";
/// GUESS knob (`LANE_IDLE_S`, plan D2; `docs/process/audits/lane-runner.md`): the seconds with no hand-in after which the runner ends. A stopped
/// runner costs one restart at the next hand-in (which starts it again), a running idle one a sleeping process; an hour keeps it up
/// across a builder's usual stretch between hand-ins without leaving it overnight.
pub const LANE_IDLE_S: f64 = 3600.0;
/// GUESS knob (`LANE_POLL_S`): the loop's period. A hand-in waits at most this long to be seen, against a gate of minutes; each tick
/// reads the pool's log, the done refs and the lane's log.
pub const POLL_S: f64 = 5.0;
/// GUESS: how long a start waits for the runner it spawned to hold the lock before it says it failed - from the spawn to the lock
/// only: the launcher's rebuild of a stale `l7r-gate` runs before the spawn and is waited for whole ([`prebuild`], 461 T51).
pub const START_WAIT_S: f64 = 5.0;
/// The launcher's file name (`scripts/gates/l7r-gate.sh`): a runner program so named is built before the spawn ([`prebuild`]).
pub const LAUNCHER: &str = "l7r-gate.sh";
/// Where a failed build of the lane tree's tool leaves its words, in the lane's directory ([`keep`]): the runner's own streams are
/// `/dev/null`, so its refusal names this file.
pub const BUILD_LOG: &str = "tool-build.log";
/// How long the runner tries for its lock before it leaves to the runner holding it: a probe of [`held`] (a start's, a stop's)
/// takes the lock for an instant when it is free, so a single try could lose to it and leave no runner (a GUESS bound, past any
/// probe's few milliseconds).
pub const TAKE_S: f64 = 1.0;
/// GUESS: how long a stop waits for the runner to end - after the batch in flight, or after TERM before KILL with `NOW=1`.
pub const STOP_WAIT_S: f64 = 10.0;

/// THE LAUNCHER TOLD TO BUILD NOTHING (461 T115): a start while another holds the lane's tree (`crate::tree_lock`: the correctness
/// tier's compare of its build, or another start; lane-22's review, f33) builds nothing before its spawn, and the spawned launcher,
/// which builds a stale `l7r-gate` before it `exec`s, would build it all the same, outside the lock, in the tree its holder works in -
/// and a build longer than [`START_WAIT_S`] read as "holds no lock" of a
/// runner that came up after it. So it is spawned with both set: the tool there is runs, stale or not, and none is built where there
/// is none. The runner drops both at once ([`work_cli`]) - nothing it runs inherits them - and rebuilds its tool once it holds the
/// lock, replacing itself where the build moved (461 T153's [`built::tool_moved`]).
pub const UNBUILT: [&str; 2] = ["L7R_GATE_STALE_OK", "L7R_GATE_NO_BUILD"];

/// THE TOOLS FROM DEVELOP (464 T62; `scripts/hooks/lib/tool-source.sh`): set on the runner's spawn, its `exec` and its build's query
/// ([`built::build`]), so the launcher of the lane's tree runs - and, querying, waits for and names - develop's tools build where the
/// clone's record reads `hand-in-base` `staged`, and the tree's own build where it does not. Taken out of the runner's own environment
/// at once ([`work_cli`], `check::work_cli`): the batch's `make`s judge the batch by its tree's own build.
pub const TOOLS: &str = "L7R_GATE_TOOLS";

/// The variable a runner replacing itself hands its lock's descriptor down in ([`work_cli`], [`adopt`]; 461 T153). Among
/// [`run::STRIPPED`]: no start's spawn and no `make` of a batch inherits it.
pub const LOCK_FD: &str = "L7R_LANE_LOCK_FD";

/// A test's child run that may exec (486 T18, `exec_tests`): an exec in the many-threaded test process frees the environment under
/// another thread's spawn.
#[cfg(test)]
pub(crate) const EXEC_CHILD: &str = "L7R_LANE_EXEC_CHILD";

/// The lock's path under the git common directory `common`.
#[must_use]
pub fn lock_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(LOCK)
}

/// The stop request's path under `common`.
#[must_use]
pub fn stop_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(STOP)
}

/// Whether a runner holds the lock: the file opened (never made) and [`free`] asked of it.
#[must_use]
pub fn held(common: &Path) -> bool {
    held_at(&lock_path(common))
}

/// Whether a runner holds the lock file `lock` (the lane's, or the correctness tier's: `check::LOCK`, 461 T135).
pub(crate) fn held_at(lock: &Path) -> bool {
    std::fs::File::open(lock).is_ok_and(|f| !free(&f))
}

/// The live runner's pid: the lock held, and the pid written there only where that process holds the lock itself ([`holds`]).
/// Why the second test (461 T62): a runner takes the lock BEFORE it writes its pid - it cannot write first without overwriting a live
/// runner's pid on losing the race - so for that instant the file still names the last runner, killed; read alone, a stop then
/// signalled that dead, possibly reused, pid's group (red 1 of 60 at load 31-86, 2026-11-27). In the window this is `None`.
#[must_use]
pub fn holder(common: &Path) -> Option<u32> {
    holder_at(&lock_path(common))
}

/// [`holder`] of the lock file `path` (the lane's, or the correctness tier's, 461 T135).
pub(crate) fn holder_at(path: &Path) -> Option<u32> {
    if !held_at(path) {
        return None;
    }
    std::fs::read_to_string(path)
        .ok()?
        .trim()
        .parse()
        .ok()
        .filter(|pid| holds(*pid, path))
}

/// Whether process `pid` holds the `flock` on `lock`: one of its descriptors is that file (by device and inode) and the kernel's
/// `/proc/<pid>/fdinfo/<fd>` lists a `FLOCK` lock on it - which the kernel shows only on the open file holding the lock, never on
/// another open of the same file. A dead pid, a zombie (its descriptors closed) or a pid reused by another process holds none.
fn holds(pid: u32, lock: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let proc = PathBuf::from(format!("/proc/{pid}"));
    std::fs::metadata(lock).is_ok_and(|want| {
        std::fs::read_dir(proc.join("fd"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|fd| {
                std::fs::metadata(fd.path())
                    .is_ok_and(|m| (m.dev(), m.ino()) == (want.dev(), want.ino()))
            })
            .any(|fd| {
                std::fs::read_to_string(proc.join("fdinfo").join(fd.file_name()))
                    .is_ok_and(|info| flocked(&info))
            })
    })
}

/// A descriptor's `fdinfo` lists a `FLOCK` lock held on its open file.
fn flocked(info: &str) -> bool {
    info.lines()
        .any(|l| l.starts_with("lock:") && l.contains("FLOCK"))
}

/// The runner's command line, which the stall watchdog matches exactly (`stall_watchdog_hooks/pass.rs`, `runs_lane`).
#[must_use]
pub fn argv(exe: &Path, common: &Path) -> Vec<String> {
    vec![
        exe.to_string_lossy().into_owned(),
        "lane".to_owned(),
        "--work".to_owned(),
        common.to_string_lossy().into_owned(),
    ]
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

/// Wait up to `secs` for `done`, asking it every 20 ms and at least once.
pub(crate) fn within(secs: f64, done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs_f64(secs.max(0.0));
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Every descriptor past the standard three marked close-on-exec, so the detached runner holds none of the caller's (`pages`'
/// `runner::close_inherited`, the same measured reason).
fn close_inherited() {
    let fds: Vec<i32> = std::fs::read_dir("/proc/self/fd")
        .map(|d| {
            d.filter_map(Result::ok)
                .filter_map(|e| e.file_name().to_str()?.parse().ok())
                .collect()
        })
        .unwrap_or_default();
    for fd in fds.into_iter().filter(|fd| *fd > 2) {
        cloexec(fd, true);
    }
}

/// Descriptor `fd`'s close-on-exec flag set (`on`) or cleared.
fn cloexec(fd: i32, on: bool) {
    extern "C" {
        fn fcntl(fd: i32, cmd: i32, arg: i32) -> i32;
    }
    // SAFETY: F_SETFD (2) sets only the descriptor's close-on-exec flag (FD_CLOEXEC, 1); a descriptor gone already is an EBADF
    unsafe {
        fcntl(fd, 2, i32::from(on));
    }
}

/// THE LOCK HANDED DOWN (461 T153): the descriptor [`LOCK_FD`] names, where it is this process's, is the lock's own file and holds
/// the `flock` ([`holds`]) - the lock of the image this one replaced, kept across the `exec`, so the runner's lock was never free.
/// Its close-on-exec flag is set again: no child holds the lock. `None` for any other value: the runner takes the lock itself.
fn adopt(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<std::fs::File> {
    adopt_at(&lock_path(common), env)
}

/// [`adopt`] of the lock file `path` (the lane's, or the correctness tier's: `check::LOCK`, 461 T184).
fn adopt_at(path: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<std::fs::File> {
    use std::os::fd::FromRawFd as _;
    use std::os::unix::fs::MetadataExt as _;
    let fd: i32 = env(LOCK_FD)?.trim().parse().ok().filter(|fd| *fd > 2)?;
    let want = std::fs::metadata(path).ok()?;
    let got = std::fs::metadata(format!("/proc/self/fd/{fd}")).ok()?;
    if (want.dev(), want.ino()) != (got.dev(), got.ino()) || !holds(std::process::id(), path) {
        return None;
    }
    cloexec(fd, true);
    // SAFETY: `fd` is open in this process (its metadata was just read) and is the lock's file, handed down for this by the image
    // before the exec, which owned it alone; nothing else here owns it
    Some(unsafe { std::fs::File::from_raw_fd(fd) })
}

/// This process replaced by the runner of `launcher` (`<launcher> lane --work <common>`, [`argv`]'s words), `exec(3)`, the lock's
/// descriptor `fd` named in [`LOCK_FD`]: it returns only where that failed.
fn exec_live(launcher: &Path, common: &Path, fd: i32) -> std::io::Error {
    exec_words(&argv(launcher, common), fd)
}

/// This process replaced by `words` (the program first), `exec(3)`, the lock's descriptor `fd` named in [`LOCK_FD`] (461 T153;
/// the correctness tier's runner's words too, 461 T184): it returns only where that failed.
fn exec_words(words: &[String], fd: i32) -> std::io::Error {
    use std::os::unix::process::CommandExt as _;
    #[cfg(test)]
    let child = std::env::var_os(EXEC_CHILD).is_some();
    #[cfg(test)]
    assert!(child, "486 T18: a test's exec runs in a child (exec_tests)");
    std::process::Command::new(&words[0])
        .args(&words[1..])
        .env(LOCK_FD, fd.to_string())
        .env(TOOLS, "1")
        .env_remove(UNBUILT[0])
        .env_remove(UNBUILT[1])
        .exec()
}

/// The seam of [`exec_live`]: the launcher, the common directory, the lock's descriptor.
pub type Exec = fn(&Path, &Path, i32) -> std::io::Error;

/// The runner's spawn: `launcher` over `words`, from the common directory `words` ends in, its standard streams `/dev/null`, and
/// none of [`run::STRIPPED`] inherited (461 T14, T12's "For T14": a runner a hand-in started kept `make builder-done`'s `MSG`,
/// `GUARD`, `T`, `F` and `L7R_GATE_TREE` for its life, and `T` and `F` would reach the `make land` it runs).
fn spawn_command(launcher: &str, words: &[String]) -> std::process::Command {
    let mut c = std::process::Command::new(launcher);
    c.args(words)
        .current_dir(words.last().map_or(".", String::as_str))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    for k in run::STRIPPED {
        c.env_remove(k);
    }
    // the tools' build runs the runner (464 T62, [`TOOLS`]), set after the strip
    c.env(TOOLS, "1");
    c
}

/// [`spawn_command`], told to build nothing where `unbuilt` ([`UNBUILT`], 461 T115): the lane's start and the correctness tier's
/// (461 T192) where another holds the lane's tree.
fn spawn_unbuilt(launcher: &str, words: &[String], unbuilt: bool) -> std::process::Command {
    let mut c = spawn_command(launcher, words);
    if unbuilt {
        c.envs(UNBUILT.map(|k| (k, "1")));
    }
    c
}

/// The line a start that took no lock adds where the lane's tree was held by `by` ([`spawn_unbuilt`]); empty where it was not.
fn unbuilt_why(by: Option<&str>) -> String {
    by.map_or_else(String::new, |by| {
        format!("lane: the lane's tree was held by {by}, so its tool was not built before the spawn (461 T115): a tree with no tool built starts no runner - run make lane-start again once its holder lets it go\n")
    })
}

/// THE PROGRAM THE RUNNER RUNS (461 T14, T12's "For T14"): the lane's tree's own `scripts/gates/l7r-gate.sh` - which builds that
/// tree's `l7r-gate` where stale and `exec`s it, so the runner's argv is still `<target>/tool/l7r-gate lane --work <common>`, the
/// stall watchdog's - where the pool's registry holds a lane's tree with the script; else `fallback`, the caller's binary (no lane's
/// tree adopted yet: phase 1, or a scratch repository). The caller's own was the pool tree's build, rebuilt or recycled under it.
#[must_use]
pub fn runner_exe(common: &Path, fallback: &Path) -> PathBuf {
    l7r_shared::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_shared::builder_pool::Tree::lane)
        .map(|t| t.tree.join("scripts/gates/l7r-gate.sh"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| fallback.to_path_buf())
}

/// THE BUILD BEFORE THE SPAWN (461 T51): where `exe` is the launcher ([`LAUNCHER`], [`runner_exe`]'s choice), it is run first as
/// `L7R_GATE_PRINT_FRESH=1 <exe>`, in the foreground, with the spawn's environment ([`run::STRIPPED`] removed) and neither
/// `L7R_GATE_STALE_OK` nor `L7R_GATE_NO_BUILD` (each would make it build nothing), so it builds the lane tree's `l7r-gate` where
/// stale and the spawned launcher finds it fresh and `exec`s at once. Why: the launcher rebuilds that binary after every reset of
/// the lane's tree that moved its sources - measured 2026-11-27 on a scratch clone with a copy of the lane tree's build cache, under a
/// load of 27 to 46 on 22 cores: 2.2 s and 15.0 s across single landed commits, 112 s across a day's commits, 102 s for a tree
/// whose every source was new (as a tree made again is) - while the start waited [`START_WAIT_S`] (5 s) from the spawn and then said
/// "holds no lock" of a runner that came up after its build. Waiting on the detached child instead would hide a failed build, its
/// standard streams `/dev/null`; here cargo's words reach the caller. Any other `exe` (the caller's binary) builds nothing. `Err` is
/// the reply's stderr.
fn prebuild(exe: &Path) -> Result<(), String> {
    if exe.file_name().and_then(|n| n.to_str()) != Some(LAUNCHER) {
        return Ok(());
    }
    let out = build(exe).map_err(|e| format!("lane: {}: {e}\n", exe.display()))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "lane: the runner's program could not be built (exit {}), so no runner started - fix what it says and run make lane-start again (`L7R_GATE_PRINT_FRESH=1 {}` builds it alone):\n{}",
        out.status.code().unwrap_or(-1),
        exe.display(),
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// The open batch whose carry stopped in the lane's tree, with that tree, where the tree still holds the stopped pick (461 T55): the
/// registry's lane tree has `CHERRY_PICK_HEAD` (asked of the linked tree by `rev-parse`, never a path), and the lane's log's last
/// batch is open with its last `carry` line's code not 0 (`state_of` reads any `carry` as gating, so the code is asked here). Both
/// halves: a pick in that tree with no such batch is no stopped carry's (a hand's, in a tree the retired `land-alone.sh`
/// shared until 461 T30) and is left alone.
fn stopped_carry(common: &Path) -> Option<(String, PathBuf)> {
    let tree = l7r_shared::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_shared::builder_pool::Tree::lane)?
        .tree;
    crate::lane::git(&tree, &["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"])?;
    let b = log::batches(&log::read(common)).pop().filter(Batch::open)?;
    let carry = b.lines.iter().rev().find(|l| l["event"] == "carry")?;
    (carry["code"] != 0).then_some((b.id, tree))
}

/// THE STOPPED CARRY'S TREE RESET BEFORE THE BUILD (461 T55): a carry that stopped leaves its pick in progress in the lane's tree
/// (`land`'s `carry.rs`), and where its conflict is in a file the gate builds from, [`prebuild`] - and the spawned launcher, which
/// builds where stale in either mode - fails on the markers, so no runner starts; yet only the runner's resume brings that tree to
/// `origin/main` again (`builder-tree lane`), so every later start failed the same way. With no runner (the lock asked first), the
/// start makes that same call itself; the resume makes it again. Its stdout line says so; a reset that fails is its stderr, and
/// the start goes on, so the build's own words follow it.
///
/// AND THE STALE TREE (461 T72): a lane's tree [`behind`] origin/main is brought there the same way, so the launcher spawned is
/// origin/main's - a tree left at diagram-backlog-land's efc35ccc4f (2026-11-26), whose launcher had no `lane` subcommand, ran and
/// ended at the first phase-2 start, "holds no lock after 5 s" (2026-11-28T02:1xZ), and only the batch step, after the runner is
/// up, brought it to origin/main. The lane tree's own launcher kept (T14's Decision 6), not the clone's: the clone's sources may
/// hold the coordinator's uncommitted work, origin/main's are what the lane lands on.
fn reset_stopped(common: &Path) -> (String, String) {
    let said = match (stopped_carry(common), behind(common)) {
        (Some((id, tree)), _) => format!("lane: the lane's tree {} held batch {id}'s stopped carry (a cherry-pick in progress): brought to origin/main before the build, as the runner's resume brings it\n", tree.display()),
        (None, Some((tree, at, None))) => format!("lane: the lane's tree {} was at {at}, behind origin/main (its launcher may predate the runner): brought to origin/main before the build\n", tree.display()),
        (None, Some((tree, at, Some(id)))) => format!("lane: the lane's tree {} was at {at}, open batch {id}'s carry, off origin/main: brought to origin/main before the build, as the runner's resume brings it, so the runner starts on that tree's tool (461 T153)\n", tree.display()),
        (None, None) => return (String::new(), String::new()),
    };
    let brought = l7r_gate_task::builder_tree::cli(&["lane".to_owned()], &home(common));
    if brought.code != 0 {
        return (String::new(), brought.stderr);
    }
    (said, String::new())
}

/// The tree `builder-tree lane` runs from: the coordinator's, never the main checkout holding `common` (463 T049, the resolver).
fn home(common: &Path) -> PathBuf {
    l7r_shared::layout::Layout::from_common(common).coordinator()
}

/// The registry's lane tree with its HEAD's short sha, where that HEAD is a strict ancestor of `origin/main` (fetched first) and
/// no tracked file is changed or unmerged there: a tree nothing lives in, only left behind. A tree at origin/main, off it (commits
/// of a hand's there) or holding changes is left as it is, and so is one whose fetch fails.
///
/// AND AN OPEN BATCH'S FINISHED CARRY (461 T153): a clean tree off origin/main - not behind it - while the log's last batch is
/// open is that batch's carry, left by a runner killed after it (`make lane-stop NOW=1`); the resume brings it to origin/main in
/// any case, so the start does first, and builds and spawns that tree's tool. The third value is that batch's id; with no batch
/// open such a tree is a hand's, left.
fn behind(common: &Path) -> Option<(PathBuf, String, Option<String>)> {
    let tree = l7r_shared::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_shared::builder_pool::Tree::lane)?
        .tree;
    let git = |args: &[&str]| crate::lane::git(&tree, args);
    git(&["fetch", "-q", "origin", "main"])?;
    let head = git(&["rev-parse", "HEAD"])?.trim().to_owned();
    let main = git(&["rev-parse", "refs/remotes/origin/main"])?
        .trim()
        .to_owned();
    let clean = git(&["status", "--porcelain", "--untracked-files=no"])?.is_empty();
    let off = clean && head != main;
    let ancestor = off && git(&["merge-base", "--is-ancestor", &head, &main]).is_some();
    let carried = log::batches(&log::read(common))
        .pop()
        .filter(|b| off && !ancestor && b.open())
        .map(|b| b.id);
    let short = head.chars().take(10).collect();
    (ancestor || carried.is_some()).then_some((tree, short, carried))
}

/// `make lane-start`: the runner of `common` started detached through `launcher`, or the one running named. Exit 0 either way; 1
/// where the runner's program could not be built ([`prebuild`]), the spawn failed or the runner took no lock within `wait_s`. A
/// stopped carry's tree is reset first ([`reset_stopped`]).
#[must_use]
pub fn start(common: &Path, exe: &Path, launcher: &str, wait_s: f64) -> Reply {
    // THE HOLD (461 T152, `crate::hold`): asked first, before the runner already running is named - under a hold that one is ending -
    // and before the reset and the build, which write the lane's tree
    if let Some(refused) = held_back(common) {
        return refused;
    }
    if let Some(pid) = holder(common) {
        return reply(
            format!("lane: the runner already runs (pid {pid})\n"),
            String::new(),
            0,
        );
    }
    // THE LANE'S TREE'S LOCK (461 T113, `crate::tree_lock`): the reset and the build write the lane's tree, so they run only under
    // it, tried; where another holds the tree both are left to the runner, whose batch step and resume bring the tree
    // themselves once they hold the lock, and the spawn goes on
    let who = format!(
        "the lane's start (pid {}), resetting and building the lane's tree",
        std::process::id()
    );
    let held = match crate::tree_lock::take(common, &who) {
        Ok(held) => held,
        Err(e) => return reply(String::new(), e + "\n", 1),
    };
    // the lock's holder, as its file names it, where another holds the tree
    let held_by = held.is_none().then(|| crate::tree_lock::holder(common));
    let (reset, reset_err) = match &held_by {
        None => reset_stopped(common),
        Some(by) => (
            format!(
                "lane: the lane's tree is held by {by}: its reset and build are left to the runner, which waits for it (461 T113)\n"
            ),
            String::new(),
        ),
    };
    let built = if held.is_some() {
        prebuild(exe).map_err(|e| {
            let log = keep(common, &e);
            format!("{e}lane: the build's words are kept in {}\n", log.display())
        })
    } else {
        Ok(())
    };
    drop(held);
    // asked again: the build may have run for minutes (461 T51), and a hold placed meanwhile gets no runner
    if let Some(refused) = held_back(common) {
        return refused;
    }
    let started = start_built(common, exe, launcher, wait_s, built, held_by.as_deref());
    reply(
        reset + &started.stdout,
        reset_err + &started.stderr,
        started.code,
    )
}

/// A start's refusal under a standing hold (461 T152): exit 1, naming the hold and `make lane-release`; none with no hold.
fn held_back(common: &Path) -> Option<Reply> {
    let h = crate::hold::standing(common)?;
    Some(reply(
        String::new(),
        crate::hold::refusal(&h, crate::hold::now()),
        1,
    ))
}

/// [`start`] past its lock, its reset and its build (`built`): the spawn and the wait for the lock. `unbuilt`: the lane's tree was
/// held, by the holder its lock file names, so the build was not run, and the spawned launcher is told to build nothing either
/// ([`UNBUILT`], 461 T115).
fn start_built(
    common: &Path,
    exe: &Path,
    launcher: &str,
    wait_s: f64,
    built: Result<(), String>,
    unbuilt: Option<&str>,
) -> Reply {
    if let Err(e) = built {
        return reply(String::new(), e, 1);
    }
    let _ = std::fs::create_dir_all(common.join(log::DIR));
    close_inherited();
    let words = argv(exe, common);
    // 486 T12: spawned under its supervisor, which starts it again where it dies with work waiting
    let sup = supervise::supervised(supervise::Which::Lane, &words, exe, common);
    let spawned = spawn_unbuilt(launcher, &sup, unbuilt.is_some()).spawn();
    if let Err(e) = spawned {
        return reply(String::new(), format!("lane: {launcher}: {e}\n"), 1);
    }
    if within(wait_s, || holder(common).is_some()) {
        let pid = holder(common).unwrap_or_default();
        return reply(
            format!("lane: the runner started (pid {pid})\n"),
            String::new(),
            0,
        );
    }
    let why = unbuilt_why(unbuilt);
    reply(
        String::new(),
        format!(
            "lane: started `{}`, but it holds no lock after {wait_s} s - run make lane-start again; a second failure is the runner's own (run `{}` by hand to see why)\n{why}",
            words.join(" "),
            words.join(" ")
        ),
        1,
    )
}

/// The runner's whole process group, its gate's children with it, sent `sig` by kill(2) itself (468 T188: a `kill` program cannot
/// start at the container's process limit; 462 T639 found one not started left the runner alive with nothing said) - never group 0
/// (this process's own) or 1, nor a pid past `i32` (468 T190, `l7r_shared::signal`).
fn kill_group(sig: i32, pid: u32) {
    crate::dispatch::builder::signal(&[group_target(pid)], sig);
}

/// What [`kill_group`] signals: the group `pid` leads.
fn group_target(pid: u32) -> crate::dispatch::builder::Target {
    crate::dispatch::builder::Target::Group(pid)
}

/// GUESS: how long a `NOW=1` stop waits after its KILL for the lock to be let go, at the least. A KILL cannot be caught, so the wait
/// ends at the release, and its bound is met only by a process the kernel cannot end at once; under load a killed runner took longer
/// than a short `wait_s` to be gone (462 T639), and the stop said "stopped" of a runner still holding the lock.
pub const KILL_WAIT_S: f64 = 10.0;

/// `NOW=1`'s end of the runner `pid` holding the lock file `lock` (the lane's or the correctness tier's): its group sent TERM, then
/// KILL where the lock is still held after `wait_s`, and the lock waited for again, at least [`KILL_WAIT_S`].
fn end_now(pid: u32, lock: &Path, wait_s: f64) {
    kill_group(crate::dispatch::builder::SIGTERM, pid);
    if !within(wait_s, || !held_at(lock)) {
        kill_group(crate::dispatch::builder::SIGKILL, pid);
        within(wait_s.max(KILL_WAIT_S), || !held_at(lock));
    }
}

/// `make lane-stop` (`now` false): the runner asked to end after its batch in flight, waited for `wait_s`; `NOW=1` (`now`): its
/// process group ended at once and its `stop` line written here. Exit 0; with no runner, says so.
#[must_use]
pub fn stop(common: &Path, now: bool, wait_s: f64) -> Reply {
    let Some(pid) = settle::settled_holder_at(&lock_path(common), settle::SETTLE_S) else {
        let said = if held(common) {
            "lane: the lock is held, but the lock file names no live holder of it (a runner taking it, not yet written) - nothing signalled; run make lane-stop again\n"
        } else {
            "lane: no runner\n"
        };
        return reply(said.to_owned(), String::new(), 0);
    };
    if now {
        supervise::end(common, supervise::Which::Lane); // 486 T12: first, so it restarts nothing
        end_now(pid, &lock_path(common), wait_s);
        let fields = json!({"pid": pid, "why": "make lane-stop NOW=1"});
        let wrote = log::append(
            common,
            &l7r_gate_core::record::repo::utc_now(),
            "stop",
            &fields,
        );
        return reply(
            format!("lane: the runner (pid {pid}) stopped at once (NOW=1)\n"),
            wrote.err().unwrap_or_default(),
            0,
        );
    }
    if let Err(e) = std::fs::write(stop_path(common), pid.to_string()) {
        return reply(
            String::new(),
            format!("lane: {}: {e}\n", stop_path(common).display()),
            1,
        );
    }
    let mut out = String::new();
    if within(wait_s, || !held(common)) {
        let _ = writeln!(
            out,
            "lane: the runner (pid {pid}) stopped after its batch in flight"
        );
    } else {
        let _ = writeln!(
            out,
            "lane: the runner (pid {pid}) is asked to stop; it ends after the batch in flight (make lane shows it; make lane-stop NOW=1 ends it at once)"
        );
    }
    reply(out, String::new(), 0)
}

/// The resume seam: an open batch and the changes its lines leave.
pub type Resume<'a> = dyn FnMut(&Batch, &[String]) -> Result<(), String> + 'a;

/// What one runner's loop reads and calls, handed in so a test drives it on a clock of its own.
pub struct Run<'a> {
    pub common: &'a Path,
    pub pid: u32,
    pub idle_s: f64,
    pub poll_s: f64,
    /// Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    /// The commits of every hand-in on the lane now.
    pub hand_ins: &'a dyn Fn() -> BTreeSet<String>,
    /// Recovery: the open batch of a killed runner and the changes its lines leave.
    pub resume: &'a mut Resume<'a>,
    /// One batch step (T14): true when it ran a batch.
    pub step: &'a mut dyn FnMut() -> Result<bool, String>,
    /// The commit this runner's tool was built from (461 T153), its `start` line's `built`; empty where the launcher handed none.
    pub built: &'a str,
    /// Asked after the resume and after each step: the why, where either found the tree's tool no longer this runner's build
    /// ([`built::tool_moved`]) and left its batch unformed or open - the loop ends with that `stop` line.
    pub moved: &'a dyn Fn() -> Option<String>,
}

/// The stop request's pid, where one is left.
fn requested(common: &Path) -> Option<String> {
    std::fs::read_to_string(stop_path(common))
        .ok()
        .map(|t| t.trim().to_owned())
}

/// The loop's end where the resume or a step found the tree's tool moved ([`Run::moved`], 461 T153): the `stop` line written and
/// its why - the move's, on which the runner replaces itself with the tree's build, or `make lane-stop` where a stop request
/// names this runner: the loop reads a request only between steps and a step's build may take minutes, so a stop asked meanwhile
/// ends the runner here, before the tree's build is started for nothing. One asked after this reading names the same pid, the new
/// image's, whose loop reads it.
fn moved_stop(
    run: &Run,
    end: &dyn Fn(&str) -> Result<(), String>,
) -> Result<Option<String>, String> {
    let Some(mut why) = (run.moved)() else {
        return Ok(None);
    };
    if requested(run.common).is_some_and(|p| p == run.pid.to_string()) {
        let _ = std::fs::remove_file(stop_path(run.common));
        "make lane-stop".clone_into(&mut why);
    }
    end(&why)?;
    Ok(Some(why))
}

/// The runner's loop, from its `start` line to its `stop` line: the why it stopped (`idle`, `make lane-stop`).
///
/// # Errors
///
/// A step or the resume that failed, or a log line that could not be written; the `stop` line names it where it can be written.
pub fn work(run: &mut Run) -> Result<String, String> {
    let (common, pid) = (run.common, run.pid);
    let stamp = || l7r_gate_core::record::repo::utc_now();
    let end = |why: &str| log::append(common, &stamp(), "stop", &json!({"pid": pid, "why": why}));
    let fail = |e: String| {
        let _ = end(&format!("error: {e}"));
        e
    };
    if requested(common).is_some_and(|p| p != pid.to_string()) {
        let _ = std::fs::remove_file(stop_path(common));
    }
    let open = log::batches(&log::read(common)).pop().filter(Batch::open);
    let why = open.as_ref().map_or_else(
        || "make lane-start".to_owned(),
        |b| format!("resume {}", b.id),
    );
    let mut started = json!({"pid": pid, "why": why});
    if !run.built.is_empty() {
        started["built"] = json!(run.built);
    }
    log::append(common, &stamp(), "start", &started)?;
    if let Some(b) = open {
        (run.resume)(&b, &remaining(&b, &BTreeSet::new())).map_err(fail)?;
    }
    if let Some(why) = moved_stop(run, &end)? {
        return Ok(why);
    }
    let mut seen = BTreeSet::new();
    let mut last = (run.now)();
    loop {
        // THE HOLD (461 T152): read between batches, as the stop request is, so the batch in flight finished first
        if crate::hold::standing(common).is_some() {
            end(HELD)?;
            return Ok(HELD.to_owned());
        }
        if requested(common).is_some_and(|p| p == pid.to_string()) {
            let _ = std::fs::remove_file(stop_path(common));
            end("make lane-stop")?;
            return Ok("make lane-stop".to_owned());
        }
        let now_on = (run.hand_ins)();
        if !now_on.is_subset(&seen) {
            last = (run.now)();
            seen.extend(now_on);
        }
        // 464 T59: a batch held for the session (its tier review, its fix-up or the fix-up's check) holds the clock, so the reply
        // recorded after LANE_IDLE_S is still taken at the next poll (lane-23 idled out 3600 s after its check was owed, 2026-11-29)
        // 477 T416: a run-list builder the runner started holds the clock too, so its end is read and said
        let run_builder = crate::dispatch::run::in_flight(common, Path::new("/proc"));
        if (run.step)().map_err(fail)? || awaits_session(common) || run_builder {
            last = (run.now)();
        }
        if let Some(why) = moved_stop(run, &end)? {
            return Ok(why);
        }
        if (run.now)() - last >= run.idle_s {
            end("idle")?;
            return Ok("idle".to_owned());
        }
        (run.sleep)(run.poll_s);
    }
}

/// Whether the lane's open batch waits on the session ([`log::BatchState::Fixing`], [`log::BatchState::Reviewing`]): read from the log as
/// `make lane` reads it, the reply's arrival left to the step that takes it.
fn awaits_session(common: &Path) -> bool {
    log::batches(&log::read(common)).iter().any(|b| {
        b.open()
            && matches!(
                b.state,
                log::BatchState::Fixing | log::BatchState::Reviewing
            )
    })
}

/// A knob's seconds from `env`, else its default; a value that is no number is refused naming it.
pub(crate) fn knob(
    env: &dyn Fn(&str) -> Option<String>,
    name: &str,
    default: f64,
) -> Result<f64, String> {
    env(name).map_or(Ok(default), |v| {
        v.trim()
            .parse()
            .map_err(|_| format!("lane: {name}={v} is no number of seconds\n"))
    })
}

/// The commits of every hand-in on the lane of `common`, read as `make lane` reads them: kept by a done ref or a task branch
/// (`task_refs`, 463 T155), a read that failed none.
fn on_lane(common: &Path) -> BTreeSet<String> {
    let pool = log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let refs = l7r_shared::builder_queue::task_refs::commits(common).unwrap_or_default();
    log::on_lane(log::hand_ins(&pool), &refs, &log::read(common))
        .into_iter()
        .map(|h| h.commit)
        .collect()
}

/// `l7r-gate lane --work <common>`: the detached runner itself. It takes the lock or leaves at once (another runner won the race),
/// writes its pid into the lock file and runs [`work`] with the standing seams: the batch step and the resume of [`run`] (T14).
#[must_use]
pub fn work_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    // 461 T115: a start under a held tree's spawn (`UNBUILT`) reaches no make, build or launcher this runner runs
    for k in UNBUILT.iter().chain(&[TOOLS]) {
        std::env::remove_var(k);
    }
    // 464 T89: a plain `kill <pid>` of the runner ends its whole group, its `make land` gate with it
    term::catch();
    work_cli_with(common, env, exec_live)
}

/// [`work_cli`] with its `exec` ([`Exec`]).
fn work_cli_with(common: &Path, env: &dyn Fn(&str) -> Option<String>, exec: Exec) -> Reply {
    let knobs = knob(env, "LANE_IDLE_S", LANE_IDLE_S)
        .and_then(|idle| Ok((idle, knob(env, "LANE_POLL_S", POLL_S)?)));
    let (idle_s, poll_s) = match knobs {
        Ok(k) => k,
        Err(e) => return reply(String::new(), e, 2),
    };
    if !common.is_dir() {
        return reply(
            String::new(),
            format!("lane: {} is no git directory\n", common.display()),
            1,
        );
    }
    // THE HOLD (461 T152): a runner spawned as a hold was placed leaves before its lock, its `start` line and any resume
    if crate::hold::standing(common).is_some() {
        return reply(
            format!("lane: the runner stopped ({HELD})\n"),
            String::new(),
            0,
        );
    }
    let taken = match adopt(common, env) {
        Some(f) => Ok(Some(f)),
        None => flock_within(&lock_path(common), TAKE_S),
    };
    let mut lock = match taken {
        Ok(Some(f)) => f,
        Ok(None) => return reply(String::new(), String::new(), 0),
        Err(e) => {
            return reply(
                String::new(),
                format!("lane: {}: {e}\n", lock_path(common).display()),
                1,
            )
        }
    };
    let pid = std::process::id();
    let _ = lock
        .set_len(0)
        .and_then(|()| lock.rewind())
        .and_then(|()| lock.write_all(pid.to_string().as_bytes()));
    let now = || {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64()
    };
    let sleep = |s: f64| std::thread::sleep(Duration::from_secs_f64(s.max(0.0)));
    let hand_ins = || on_lane(common);
    let moved = std::cell::RefCell::new(None);
    let lane = run::Lane {
        common,
        now: &now,
        env,
        moved: &moved,
    };
    let built = built_from(&env(l7r_gate_core::build::ENV).unwrap_or_default());
    let asked = || moved.borrow().as_ref().map(|m: &Moved| m.why.clone());
    let mut resume = |b: &Batch, r: &[String]| run::resume(&lane, b, r);
    let mut step = check::revive::with(common, || crate::moves::after(common, run::step(&lane)));
    let mut run = Run {
        common,
        pid,
        idle_s,
        poll_s,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: &built,
        moved: &asked,
    };
    let done = crate::dispatch::run::with_beside(common, poll_s, || work(&mut run));
    // THE RUNNER GOES ON AS ITS TREE'S TOOL (461 T153; the module's doc): where the loop ended on the move - not on a stop request
    // read with it (`moved_stop`) - this process is replaced by the tree's launcher, the lock never let go: its descriptor is
    // left open across the `exec` and named to the new image. An `exec` that fails is a second `stop` line saying so, which
    // `make lane-wait`'s dead-runner line quotes, and the runner's end.
    let on = moved
        .take()
        .filter(|m| done.as_ref().is_ok_and(|why| *why == m.why));
    if let Some(m) = on {
        use std::os::fd::AsRawFd as _;
        let fd = lock.as_raw_fd();
        cloexec(fd, false);
        let e = exec(&m.launcher, common, fd);
        let said = format!("lane: {}: {e}", m.launcher.display());
        let _ = log::append(
            common,
            &l7r_gate_core::record::repo::utc_now(),
            "stop",
            &json!({"pid": pid, "why": format!("error: {said}")}),
        );
        release(lock);
        return reply(String::new(), said + "\n", 1);
    }
    release(lock);
    match done {
        Ok(why) => reply(
            format!("lane: the runner stopped ({why})\n"),
            String::new(),
            0,
        ),
        Err(e) => reply(String::new(), format!("lane: the runner failed: {e}\n"), 1),
    }
}

/// Every hand-in starts the runner, idempotently (plan D2) - where the lane serves hand-ins (`serves`, the caller's reading:
/// `l7r_shared::lane_wake::serves_hand_ins` over the clone's `hand-in-base`, 461 T22, T130): at `origin` and at `staged`. In phase
/// 1 (`clone`) the coordinator still lands by hand, and a runner batching the same hand-ins would race it. At `staged` plan D17
/// has a hand-in start BOTH tiers' runners: this is the lane's, and [`on_hand_in_check_tier`] the correctness tier's. A refused hand-in starts nothing; the start's line is added after the hand-in's, and its
/// failure never changes the hand-in's exit. `land` is `l7r-gate land`'s arguments: any verb but `--hand-in` passes through
/// untouched.
#[must_use]
pub fn on_hand_in(land: &[String], mut done: Reply, serves: bool, cwd: &Path, exe: &Path) -> Reply {
    if land.first().map(String::as_str) != Some("--hand-in") || done.code != 0 || !serves {
        return done;
    }
    let Some(common) = clone_of::for_hand_in(cwd, &mut done, "the lane's runner", true) else {
        return done;
    };
    // THE HOLD (461 T152): the hand-in is committed and queued already; it starts no runner and is told so in one line
    if let Some(h) = crate::hold::standing(&common) {
        done.stdout += &crate::hold::queued(&h, crate::hold::now());
        return done;
    }
    let started = start(&common, &runner_exe(&common, exe), "setsid", START_WAIT_S);
    done.stdout += &started.stdout;
    done.stderr += &started.stderr;
    done
}

/// THE CORRECTNESS TIER'S RUNNER START AT HAND-IN (461 T133, plan D17 step 5, D20): at `staged` (`staged`, the caller's reading of
/// the clone's `hand-in-base`) a hand-in that succeeded starts both tiers' runners - the lane's by [`on_hand_in`], the correctness
/// tier's here ([`check::start`], 461 T135), through the same program as the lane's, its line after the hand-in's and the lane's.
/// A hold does not stop it (the tier writes neither main nor the lane's tree: [`check`]'s doc). `make file-staged`
/// (`--file-staged`) that succeeded starts it too (468 T184): on 2026-12-05 the session's filings onto `staging` from 10:31Z
/// stood unpromoted at 12:40Z, no tier running, and `make builder-next` offered tasks whose lines no tree started at `develop`
/// held. The page-session queue's filing of the pages tree (`--file-pages`, 477 T88) starts it the same way. Any other verb, a
/// refused hand-in or filing, or another base passes the reply through unchanged; the start's failure
/// never changes the hand-in's exit.
#[must_use]
pub fn on_hand_in_check_tier(
    land: &[String],
    mut done: Reply,
    staged: bool,
    cwd: &Path,
    exe: &Path,
) -> Reply {
    let verb = land.first().map(String::as_str);
    if !matches!(
        verb,
        Some("--hand-in" | "--file-staged" | "--file-pages" | "--tick")
    ) || done.code != 0
        || !staged
    {
        return done;
    }
    let Some(common) =
        clone_of::for_hand_in(cwd, &mut done, "the correctness tier's runner", false)
    else {
        return done;
    };
    let started = check::start(&common, &runner_exe(&common, exe), "setsid", START_WAIT_S);
    done.stdout += &started.stdout;
    done.stderr += &started.stderr;
    done
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod start_tests;

#[cfg(test)]
mod on_lane_tests;

#[cfg(test)]
mod held_tests;

#[cfg(test)]
pub(crate) mod exec_tests;
