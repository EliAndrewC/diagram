// The lane's runner: one detached `l7r-gate lane --work <common>` for each clone, which runs the hand-ins in batches and lands
// them. `make lane-start` starts it, and so does a hand-in where the lane serves hand-ins ([`on_hand_in`]). It is spawned through
// `setsid`, so it has a session and a process group of its own; its standard streams are `/dev/null`, and it inherits none of the
// caller's descriptors, since a caller that reads the start through a pipe would otherwise wait for the runner to end.
//
// Whether a runner lives is told by its lock alone: `l7r-lane/lane.lock` in the git common directory, held by `flock`. The pid
// written in that file is believed only while the lock is held, and held by that very process ([`holder`]), because a new runner
// takes the lock before it writes its pid, and for that instant the file still names the last runner. A second start finds the lock
// held, names the running pid and starts nothing.
//
// The loop ([`work`]) turns every [`POLL_S`]. A stop request that names this runner ends it, and [`LANE_IDLE_S`] with nothing to do
// ends it. The idle clock runs from the newest hand-in, not from "nothing waiting", so a runner that sees a hand-in it cannot batch
// yet still ends in time; what else holds the clock is said in the loop. Each start and stop is a line of the lane's log with the
// `pid` and a `why`, and never a `batch` field: `log::state_of` would read a `stop` that names a batch as that batch stopped, and
// the next runner would not resume it.
//
// A failed step ends the runner, unless the runner also starts the run list's builders (`run-dispatch` at `runner`). Then only the
// batch is set aside ([`parked`]) and the runner lives on.
//
// At its start the runner takes up the batch a killed runner left open: the log's last batch, where it has neither landed nor
// stopped, goes to the resume step with the changes its own lines leave ([`remaining`]). The `start` line then says `resume
// <batch>`.
//
// A stop ([`stop`], `make lane-stop`) leaves a file that names the runner's pid. The runner reads it between batches, so the batch
// in flight finishes first. `NOW=1` ends the runner's process group at once, and the stopper writes the `stop` line, which the
// killed runner cannot; its open batch is resumed at the next start. A request left for a runner that was killed names a pid that
// is not the next runner's, which removes it at its start.
//
// While a hold stands (`l7r-lane/hold.json`, `crate::hold`), [`start`] refuses and names it, a hand-in is told that it is queued, a
// runner on its way up leaves before it takes its lock, and the loop ends between batches with [`HELD`] as its `why`. The hold
// needs no stop request beside it.
// PROCESS: `LANE_HOLD_RELEASED.runner_held`
//
// The runner has to be the build that the lane's tree now gives. That build can move while the runner lives, for one when a landing
// changes the lane's own code, and the old binary would then judge new batches by old rules. So before a batch is formed or resumed
// the runner compares its build with the tree's ([`crate::built::tool_moved`]). Where they differ it writes a `stop` line that says
// so and replaces itself by `exec(3)` with the tree's launcher ([`exec_live`]), the batch not yet formed or left open for the new
// image to resume. The pid, the process group and the lock stay the same, since the lock's descriptor is handed down ([`LOCK_FD`],
// [`adopt`]). There is thus no moment without a runner, and a `make lane-stop` asked at any time reaches the runner there is. The
// `start` line carries `built`, the commit its tool was built from, for `make lane` to show.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_gate_core::Reply;
use l7r_os::tool::flock_within;
use serde_json::json;

use crate::built::{built_from, keep, launcher_tree, prebuild, Moved, TOOLS};
use crate::left::remaining;
use crate::locks::{
    argv, held, held_at, holder, knob, lock_path, stop_path, within, HELD, LANE_IDLE_S, LOCK_FD,
    POLL_S, START_WAIT_S,
};
use crate::log::{self, Batch};
use crate::probe::release;
use crate::{ask, clone_of, run};

mod work_loop;

pub mod parked;
pub use work_loop::work;
pub mod check;
mod settle;
pub mod supervise;
mod term;

// GUESS: how long the runner tries for its lock before it leaves to the runner that holds it. A start or a stop that asks whether
// the lock is held ([`held`]) takes a free lock for an instant, so a single try could lose to such a probe and leave no runner. A
// probe lasts a few milliseconds.
pub const TAKE_S: f64 = 1.0;

// The two variables that tell the launcher to build nothing. They are set on a start's spawn while another process holds the lane's
// tree (`crate::tree_lock`), and on every runner that a supervisor spawns. The launcher otherwise builds a stale `l7r-gate` before
// it `exec`s, here in the very tree the holder works in, and a build longer than [`START_WAIT_S`] makes the start say "holds no
// lock" of a runner that comes up later. With both set it runs the tool there is, stale or not, and builds none where there is
// none. The runner drops both at once ([`work_cli`]), so nothing it runs inherits them, and rebuilds its tool once it holds the
// tree's lock.
pub const UNBUILT: [&str; 2] = ["L7R_GATE_STALE_OK", "L7R_GATE_NO_BUILD"];

// Set in the child process that a test of an `exec` runs in (`exec_tests`). An `exec` in the test process itself, which has many
// threads, frees the environment while another thread's spawn may be reading it.
#[cfg(test)]
pub(crate) const EXEC_CHILD: &str = "L7R_LANE_EXEC_CHILD";

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// Every descriptor past the standard three is marked close-on-exec, so that the detached runner holds none of the caller's.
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

// Sets (`on`) or clears the close-on-exec flag of descriptor `fd`.
fn cloexec(fd: i32, on: bool) {
    extern "C" {
        fn fcntl(fd: i32, cmd: i32, arg: i32) -> i32;
    }
    // SAFETY: F_SETFD (2) sets only the descriptor's close-on-exec flag (FD_CLOEXEC, 1); a descriptor gone already is an EBADF
    unsafe {
        fcntl(fd, 2, i32::from(on));
    }
}

// The lock handed down by the image this one replaced, so that it was never free between them: the descriptor that [`LOCK_FD`]
// names, where it is open in this process, is the lock's own file and holds the `flock`. Its close-on-exec flag is set again, since
// no child may hold the lock. For any other value this is `None`, and the runner takes the lock itself.
fn adopt(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<std::fs::File> {
    adopt_at(&lock_path(common), env)
}

// [`adopt`] for the lock file `path`, the lane's or the correctness tier's.
fn adopt_at(path: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<std::fs::File> {
    use std::os::fd::FromRawFd as _;
    use std::os::unix::fs::MetadataExt as _;
    let fd: i32 = env(LOCK_FD)?.trim().parse().ok().filter(|fd| *fd > 2)?;
    let want = std::fs::metadata(path).ok()?;
    let got = std::fs::metadata(format!("/proc/self/fd/{fd}")).ok()?;
    if (want.dev(), want.ino()) != (got.dev(), got.ino())
        || !l7r_lane_facts::runner::holds(std::process::id(), path)
    {
        return None;
    }
    cloexec(fd, true);
    // SAFETY: `fd` is open in this process (its metadata was just read) and is the lock's file, handed down for this by the image
    // before the exec, which owned it alone; nothing else here owns it
    Some(unsafe { std::fs::File::from_raw_fd(fd) })
}

// Replaces this process with the lane's runner as `launcher` runs it, handing down the lock's descriptor `fd`. It returns only
// where the `exec` failed.
fn exec_live(launcher: &Path, common: &Path, fd: i32) -> std::io::Error {
    exec_words(&argv(launcher, common), fd)
}

// Replaces this process with `words`, the program first, naming the lock's descriptor `fd` in [`LOCK_FD`]. Both runners replace
// themselves through it. It returns only where the `exec` failed.
fn exec_words(words: &[String], fd: i32) -> std::io::Error {
    use std::os::unix::process::CommandExt as _;
    #[cfg(test)]
    let child = std::env::var_os(EXEC_CHILD).is_some();
    #[cfg(test)]
    assert!(child, "486 T18: a test's exec runs in a child (exec_tests)");
    exec_command(words, fd).exec()
}

// [`exec_words`]'s command. The caller's words and builder settings are taken off here as they are at the spawn, in case the
// runner was started with them.
fn exec_command(words: &[String], fd: i32) -> std::process::Command {
    let mut c = std::process::Command::new(&words[0]);
    ask::no_caller_words(&mut c);
    c.args(&words[1..])
        .env(LOCK_FD, fd.to_string())
        .env(TOOLS, "1")
        .env_remove(UNBUILT[0])
        .env_remove(UNBUILT[1]);
    ask::no_builder_settings(&mut c);
    c
}

// What a test hands in for [`exec_live`]: the launcher, the common directory and the lock's descriptor.
pub type Exec = fn(&Path, &Path, i32) -> std::io::Error;

// The runner's spawn: `launcher` with `words`, from the common directory that ends them, its standard streams `/dev/null`. A runner
// that a hand-in starts would keep `make builder-done`'s variables for its whole life, and `T` and `F` would reach the `make land`
// it runs, so [`ask::no_caller_words`] and the caller's builder settings are taken off.
fn spawn_command(launcher: &str, words: &[String]) -> std::process::Command {
    let mut c = std::process::Command::new(launcher);
    c.args(words)
        .current_dir(words.last().map_or(".", String::as_str))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    ask::no_caller_words(&mut c);
    ask::no_builder_settings(&mut c);
    // The launcher is to run the tools' build, not the tree's own ([`TOOLS`]). It is set after the variables above are taken off.
    c.env(TOOLS, "1");
    c
}

// [`spawn_command`], with the launcher told to build nothing ([`UNBUILT`]) where `unbuilt`.
fn spawn_unbuilt(launcher: &str, words: &[String], unbuilt: bool) -> std::process::Command {
    let mut c = spawn_command(launcher, words);
    if unbuilt {
        c.envs(UNBUILT.map(|k| (k, "1")));
    }
    c
}

// What a start whose runner took no lock adds where `by` held the lane's tree, so that no tool was built; empty where nobody held
// it.
fn unbuilt_why(by: Option<&str>) -> String {
    by.map_or_else(String::new, |by| {
        format!("lane: the lane's tree was held by {by}, so its tool was not built before the spawn (461 T115): a tree with no tool built starts no runner - run make lane-start again once its holder lets it go\n")
    })
}

// The program the runner runs: `scripts/gates/l7r-gate.sh` of the tree that starts the runners ([`launcher_tree`]: the
// coordinator's at the `staged` base, else the lane's), where that script stands. It sees that the tool is built, the tree's own
// `l7r-gate` or, at the `staged` base, develop's build of it ([`TOOLS`]), and `exec`s it, so the runner's command line is still
// `<binary> lane --work <common>`, which the stall watchdog looks for. The caller's own binary, `fallback`, would be a builder's
// tree's, rebuilt or removed under the runner; it serves only where there is no such tree yet, or in a scratch repository.
#[must_use]
pub fn runner_exe(common: &Path, fallback: &Path) -> PathBuf {
    launcher_tree(common)
        .map(|t| t.join("scripts/gates/l7r-gate.sh"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| fallback.to_path_buf())
}

// The open batch whose carry stopped in the lane's tree, and that tree. Both halves are asked: a cherry-pick stands in progress
// there, and the log's last batch is open with its last `carry` line's code not 0 (the code is read here because `log::state_of`
// takes any `carry` line for a batch at its gate). A pick in progress with no such batch is somebody's own work and is left alone.
fn stopped_carry(common: &Path) -> Option<(String, PathBuf)> {
    let tree = l7r_text::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_text::builder_pool::Tree::lane)?
        .tree;
    crate::git::git(&tree, &["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"])?;
    let b = log::batches(&log::read(common)).pop().filter(Batch::open)?;
    let carry = b.lines.iter().rev().find(|l| l["event"] == "carry")?;
    (carry["code"] != 0).then_some((b.id, tree))
}

// Brings the lane's tree to `origin/main` before the start builds its tool, in three cases. The first two would otherwise keep
// every start from working.
//
// A carry that stopped leaves its pick in progress in the tree. Where the conflict is in a file the gate is built from, the build
// fails on the markers and no runner starts, yet the resume that would clear the tree is the runner's. So with no runner alive the
// start makes the resume's own call itself, and the resume makes it again.
//
// A tree left [`behind`] origin/main may hold a launcher too old to run the runner at all, and the step that would bring it forward
// runs only once a runner is up. The clone's own launcher is no way around it: the clone may hold the coordinator's uncommitted
// work, while the lane lands on `origin/main`.
//
// The finished carry of an open batch, left by a killed runner, is brought there too, so that the runner starts on that tree's tool
// ([`behind`]).
//
// What was done is the first text. A reset that failed is the second, and the start goes on, so the build's own words follow it.
fn reset_stopped(common: &Path, bring: &dyn Fn(&Path) -> Reply) -> (String, String) {
    let said = match (stopped_carry(common), behind(common)) {
        (Some((id, tree)), _) => format!("lane: the lane's tree {} held batch {id}'s stopped carry (a cherry-pick in progress): brought to origin/main before the build, as the runner's resume brings it\n", tree.display()),
        (None, Some((tree, at, None))) => format!("lane: the lane's tree {} was at {at}, behind origin/main (its launcher may predate the runner): brought to origin/main before the build\n", tree.display()),
        (None, Some((tree, at, Some(id)))) => format!("lane: the lane's tree {} was at {at}, open batch {id}'s carry, off origin/main: brought to origin/main before the build, as the runner's resume brings it, so the runner starts on that tree's tool (461 T153)\n", tree.display()),
        (None, None) => return (String::new(), String::new()),
    };
    let brought = bring(&home(common));
    if brought.code != 0 {
        return (String::new(), brought.stderr);
    }
    (said, String::new())
}

// The tree `builder-tree lane` runs from: the coordinator's, never the main checkout that holds `common`.
fn home(common: &Path) -> PathBuf {
    l7r_text::layout::Layout::from_common(common).coordinator()
}

// The lane's tree with its HEAD's short sha, where that tree should be brought to `origin/main` before a start: no tracked file is
// changed there, and its HEAD is one of two things. A strict ancestor of `origin/main` (fetched first) is a tree only left behind.
// A HEAD off `origin/main` while the log's last batch is open is that batch's finished carry, left by a runner that was killed; the
// third value is then the batch's id. The resume would bring such a tree to `origin/main` in any case, and the start does it first
// so that it spawns the tool of that tree.
//
// A tree at `origin/main`, one with changes, one off `origin/main` with no batch open (somebody's own commits) and one whose fetch
// fails are left as they are.
fn behind(common: &Path) -> Option<(PathBuf, String, Option<String>)> {
    let tree = l7r_text::builder_pool::read_all(common)
        .into_iter()
        .find(l7r_text::builder_pool::Tree::lane)?
        .tree;
    let git = |args: &[&str]| crate::git::git(&tree, args);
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

// `make lane-start`: the runner of `common` started detached through `launcher`, or the one running named; exit 0 either way. Exit
// 1 where a hold stands, a step on the way failed or the runner took no lock within `wait_s`.
#[must_use]
pub fn start(common: &Path, exe: &Path, launcher: &str, wait_s: f64) -> Reply {
    let doors = Doors {
        launcher,
        spawn: &mut detached,
        bring: &brought,
    };
    start_by(common, exe, doors, wait_s)
}

// How a start starts its runner: the command made ([`spawn_unbuilt`]) and started, detached. Handed in so that a test can stand a
// runner up in its own process, or none.
pub(crate) type Spawn<'a> = dyn FnMut(&mut std::process::Command) -> std::io::Result<()> + 'a;

// The live [`Spawn`]: the child is left to itself.
fn detached(c: &mut std::process::Command) -> std::io::Result<()> {
    c.spawn().map(drop)
}

// What a start does past its own files: the program that detaches the runner, its spawn, and the lane's tree brought to `origin/main`
// from the coordinator's tree.
pub(crate) struct Doors<'a> {
    pub(crate) launcher: &'a str,
    pub(crate) spawn: &'a mut Spawn<'a>,
    pub(crate) bring: &'a dyn Fn(&Path) -> Reply,
}

// The live [`Doors::bring`]: `builder-tree lane`, run from `home`.
fn brought(home: &Path) -> Reply {
    l7r_gate_task_tree::builder_tree::cli(&["lane".to_owned()], home)
}

// [`start`] with its doors handed in.
fn start_by(common: &Path, exe: &Path, doors: Doors, wait_s: f64) -> Reply {
    // The hold is asked first. A runner still alive under one is ending, so it is not to be named as running, and the reset and the
    // build write the lane's tree, which a hold keeps still.
    if let Some(refused) = held_back(common) {
        return refused;
    }
    if let Some(pid) = holder(common) {
        // A batch the running runner has parked on its error is taken up again on this start's word.
        let asked = parked::ask(common, pid).unwrap_or_default();
        return reply(
            format!("lane: the runner already runs (pid {pid})\n{asked}"),
            String::new(),
            0,
        );
    }
    // The reset and the build write the lane's tree, so they run only under its lock, tried once. Where another holds it, both are
    // left to the runner, which brings the tree itself once it has the lock, and the spawn goes on.
    let who = format!(
        "the lane's start (pid {}), resetting and building the lane's tree",
        std::process::id()
    );
    let held = match crate::tree_lock::take(common, &who) {
        Ok(held) => held,
        Err(e) => return reply(String::new(), e + "\n", 1),
    };
    let held_by = held.is_none().then(|| crate::tree_lock::holder(common));
    let (reset, reset_err) = match &held_by {
        None => reset_stopped(common, doors.bring),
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
    // Asked again, since the build may have run for minutes and a hold placed meanwhile is to get no runner.
    if let Some(refused) = held_back(common) {
        return refused;
    }
    let started = start_built(common, exe, doors, wait_s, built, held_by.as_deref());
    reply(
        reset + &started.stdout,
        reset_err + &started.stderr,
        started.code,
    )
}

// A start's refusal while a hold stands: exit 1, naming the hold and `make lane-release`.
fn held_back(common: &Path) -> Option<Reply> {
    let h = crate::hold::standing(common)?;
    Some(reply(
        String::new(),
        crate::hold::refusal(&h, crate::hold::now()),
        1,
    ))
}

// The rest of [`start`]: the spawn and the wait for the lock. `built` is how the build went. `unbuilt` names who held the lane's
// tree, where somebody did; the launcher is then told to build nothing either ([`UNBUILT`]).
fn start_built(
    common: &Path,
    exe: &Path,
    doors: Doors,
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
    // Spawned under its supervisor, which starts it again where it dies with work waiting.
    let sup = supervise::supervised(crate::supervised::Which::Lane, &words, exe, common);
    let mut command = spawn_unbuilt(doors.launcher, &sup, unbuilt.is_some());
    if let Err(e) = (doors.spawn)(&mut command) {
        return reply(String::new(), format!("lane: {}: {e}\n", doors.launcher), 1);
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

// Sends `sig` to the runner's whole process group, its gate's children with it. It calls kill(2) itself, because at the container's
// process limit a `kill` program cannot start, and the runner would live on with nothing said.
fn kill_group(sig: i32, pid: u32) {
    crate::dispatch::builder::signal(&[group_target(pid)], sig);
}

// What [`kill_group`] signals: the group `pid` leads. `l7r_os::signal` refuses the pids 0 and 1 and any past `i32`: as a group,
// kill(2) would read 0 as the sender's own and 1 as every process, and a pid past `i32` would wrap to a wrong target.
fn group_target(pid: u32) -> crate::dispatch::builder::Target {
    crate::dispatch::builder::Target::Group(pid)
}

// GUESS: the least time a `NOW=1` stop waits after its KILL for the lock to be let go. Under load a killed runner can take longer
// than a short `wait_s` to be gone, and the stop would then say "stopped" of a runner that still holds the lock. The wait ends as
// soon as the lock is free, so only a process the kernel cannot end at once meets this bound.
pub const KILL_WAIT_S: f64 = 10.0;

// `NOW=1`'s end of the runner `pid` that holds the lock file `lock`, the lane's or the correctness tier's: TERM to its group, then
// KILL where the lock is still held after `wait_s`.
fn end_now(pid: u32, lock: &Path, wait_s: f64) {
    kill_group(crate::dispatch::builder::SIGTERM, pid);
    if !within(wait_s, || !held_at(lock)) {
        kill_group(crate::dispatch::builder::SIGKILL, pid);
        within(wait_s.max(KILL_WAIT_S), || !held_at(lock));
    }
}

// PROCESS: LANE_STOPPED_BY_COMMAND.stopped_by_command
// `make lane-stop`: the runner is asked to end after its batch in flight and waited for `wait_s`. With `now` its process group is
// ended at once and its `stop` line written here. With no runner it says so. Exit 0, or 1 where the request could not be written.
#[must_use]
pub fn stop(common: &Path, now: bool, wait_s: f64) -> Reply {
    stop_within(common, now, wait_s, settle::SETTLE_S)
}

// [`stop`] with the wait for a runner that has not yet written its pid, `settle_s`, handed in.
fn stop_within(common: &Path, now: bool, wait_s: f64, settle_s: f64) -> Reply {
    let Some(pid) = settle::settled_holder_at(&lock_path(common), settle_s) else {
        let said = if held(common) {
            "lane: the lock is held, but the lock file names no live holder of it (a runner taking it, not yet written) - nothing signalled; run make lane-stop again\n"
        } else {
            "lane: no runner\n"
        };
        return reply(said.to_owned(), String::new(), 0);
    };
    if now {
        supervise::end(common, crate::supervised::Which::Lane); // its supervisor first, so that it restarts nothing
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
            "lane: the runner (pid {pid}) is asked to stop; it ends after the batch in flight (make lane shows it; make lane-stop NOW=1 TIER=lane ends it at once)"
        );
    }
    reply(out, String::new(), 0)
}

// The resume step as the loop calls it: an open batch, and the changes its lines leave.
pub type Resume<'a> = dyn FnMut(&Batch, &[String]) -> Result<(), String> + 'a;

// What one runner's loop reads and calls, handed in so that a test drives it on a clock of its own.
pub struct Run<'a> {
    pub common: &'a Path,
    pub pid: u32,
    pub idle_s: f64,
    pub poll_s: f64,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // The commits of every hand-in on the lane now.
    pub hand_ins: &'a dyn Fn() -> BTreeSet<String>,
    // Takes up an open batch: one a killed runner left, or one this runner had parked.
    pub resume: &'a mut Resume<'a>,
    // One batch step: true when it ran a batch.
    pub step: &'a mut dyn FnMut() -> Result<bool, String>,
    // The commit this runner's tool was built from, for its `start` line; empty where the launcher named none.
    pub built: &'a str,
    // Asked after the resume and after each step: why the loop must end, where either found that the tree's tool is no longer this
    // runner's build and left its batch unformed or open.
    pub moved: &'a dyn Fn() -> Option<String>,
}

// The stop request's pid, where one is left.
fn requested(common: &Path) -> Option<String> {
    std::fs::read_to_string(stop_path(common))
        .ok()
        .map(|t| t.trim().to_owned())
}

// The loop's end where the tree's tool moved ([`Run::moved`]): the `stop` line written and its why, on which the runner replaces
// itself. Where a stop request names this runner the why is `make lane-stop` instead. The loop reads requests only between steps,
// and a step's build may take minutes, so without this a stop asked meanwhile would start the new build for nothing. A stop asked
// after this point names the same pid, and the new image reads it.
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

// The commits of every hand-in on the lane of `common`, read as `make lane` reads them: kept by a done ref or a task branch. Refs
// that cannot be read count as none.
fn on_lane(common: &Path) -> BTreeSet<String> {
    let pool = crate::log::pool(common);
    let refs = l7r_lane::task_refs::commits(common).unwrap_or_default();
    log::on_lane(log::hand_ins(&pool), &refs, &log::read(common))
        .into_iter()
        .map(|h| h.commit)
        .collect()
}

// `l7r-gate lane --work <common>`: the detached runner itself. It takes the lock, or leaves at once where another runner won the
// race.
#[must_use]
pub fn work_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    // What the spawn set for the launcher must not reach any make, build or launcher that this runner runs.
    for k in UNBUILT.iter().chain(&[TOOLS]) {
        std::env::remove_var(k);
    }
    // A plain `kill <pid>` of the runner ends its whole group, the gate it runs with it.
    term::catch();
    keep_logs(
        crate::gate::exe().as_deref(),
        l7r_lane::lane_log::tail::enable,
    );
    // 502 T38: a wait of its steps on a lock is said on the lane's log, with who holds it
    crate::lock_wait::watch(crate::gate::exe().as_deref(), common, None);
    work_cli_with(common, env, exec_live, &Clock::live())
}

// The clock a runner's loop and its steps read: the seconds since the epoch, and the wait between two polls.
#[derive(Clone, Copy)]
pub(crate) struct Clock<'a> {
    pub(crate) now: &'a dyn Fn() -> f64,
    pub(crate) sleep: &'a dyn Fn(f64),
    // How long a lock that another process holds is tried for ([`TAKE_S`]).
    pub(crate) take_s: f64,
}

impl Clock<'_> {
    // The machine's own.
    fn live() -> Self {
        Self {
            now: &epoch,
            sleep: &nap,
            take_s: TAKE_S,
        }
    }
}

fn epoch() -> f64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

fn nap(s: f64) {
    std::thread::sleep(Duration::from_secs_f64(s.max(0.0)));
}

// A runner reads the lane's and the pool's logs many times a poll, so it keeps them parsed and reads only the bytes appended since
// (`l7r_lane::lane_log::tail`). The switch holds for the whole process, so it stays off in a test harness, where some tests rewrite
// a log in place; there `gate` is none.
fn keep_logs(gate: Option<&Path>, enable: impl Fn()) {
    if gate.is_some() {
        enable();
    }
}

// [`work_cli`] with its `exec` and its clock handed in, so that a test can give an `exec` that fails and wait out no poll.
fn work_cli_with(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    exec: Exec,
    clock: &Clock,
) -> Reply {
    let (idle_s, poll_s) = match ready(common, env) {
        Ok(k) => k,
        Err(r) => return r,
    };
    let mut lock = match taken(common, env, clock.take_s) {
        Ok(f) => f,
        Err(r) => return r,
    };
    let pid = std::process::id();
    let _ = lock
        .set_len(0)
        .and_then(|()| lock.rewind())
        .and_then(|()| lock.write_all(pid.to_string().as_bytes()));
    let hand_ins = || on_lane(common);
    let moved = std::cell::RefCell::new(None);
    let lane = run::Lane {
        common,
        now: clock.now,
        env,
        moved: &moved,
    };
    let built = built_from(&env(l7r_gate_core::build::ENV).unwrap_or_default());
    let asked = || moved.borrow().as_ref().map(|m: &Moved| m.why.clone());
    let mut resume = |b: &Batch, r: &[String]| l7r_gate_lane_snapshot::run::resume(&lane, b, r);
    let mut step = check::revive::with(common, || {
        crate::moves::after(common, l7r_gate_lane_snapshot::run::step(&lane))
    });
    let mut run = Run {
        common,
        pid,
        idle_s,
        poll_s,
        now: clock.now,
        sleep: clock.sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: &built,
        moved: &asked,
    };
    let done =
        crate::dispatch::run::with_beside(common, crate::supervised::Which::Lane, poll_s, || {
            work(&mut run)
        });
    ended(common, (lock, pid), moved.take(), done, exec)
}

// The runner's knobs (`LANE_IDLE_S`, `LANE_POLL_S`), or the reply it ends on: a knob that is no number, a `common` that is no
// directory, or a standing hold. A runner spawned just as a hold was placed so leaves before it takes its lock, writes its `start`
// line or resumes anything.
fn ready(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<(f64, f64), Reply> {
    let knobs = knob(env, "LANE_IDLE_S", LANE_IDLE_S)
        .and_then(|idle| Ok((idle, knob(env, "LANE_POLL_S", POLL_S)?)));
    let k = knobs.map_err(|e| reply(String::new(), e, 2))?;
    if !common.is_dir() {
        return Err(reply(
            String::new(),
            format!("lane: {} is no git directory\n", common.display()),
            1,
        ));
    }
    if crate::hold::standing(common).is_some() {
        return Err(reply(
            format!("lane: the runner stopped ({HELD})\n"),
            String::new(),
            0,
        ));
    }
    Ok(k)
}

// The runner's lock, adopted from the image it replaces or taken within `take_s`; else the reply it ends on, which says nothing
// where another runner holds the lock.
fn taken(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    take_s: f64,
) -> Result<std::fs::File, Reply> {
    let taken = match adopt(common, env) {
        Some(f) => Ok(Some(f)),
        None => flock_within(&lock_path(common), take_s),
    };
    match taken {
        Ok(Some(f)) => Ok(f),
        Ok(None) => Err(reply(String::new(), String::new(), 0)),
        Err(e) => Err(reply(
            String::new(),
            format!("lane: {}: {e}\n", lock_path(common).display()),
            1,
        )),
    }
}

// The runner's end. Where the loop ended because the tree's tool moved, and not on a stop request read just then ([`moved_stop`]),
// this process is replaced by the tree's launcher, the lock's descriptor left open across the `exec`. An `exec` that fails gets a
// second `stop` line, which `make lane-wait` quotes when it says that the runner is dead. In every other case the lock is let go
// and the loop's end said.
fn ended(
    common: &Path,
    (lock, pid): (std::fs::File, u32),
    moved: Option<Moved>,
    done: Result<String, String>,
    exec: Exec,
) -> Reply {
    let on = moved.filter(|m| done.as_ref().is_ok_and(|why| *why == m.why));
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

// Every hand-in starts the lane's runner, where the lane serves hand-ins (`serves`, by `l7r_lane::lane_wake::serves_hand_ins`).
// Where it does not, the coordinator lands by hand, and a runner that batched the same hand-ins would race it. A refused hand-in
// starts nothing. The start's lines come after the hand-in's, and its failure never changes the hand-in's exit. `land` is the
// arguments of `l7r-gate land`; any verb but `--hand-in` passes through untouched.
#[must_use]
pub fn on_hand_in(land: &[String], mut done: Reply, serves: bool, cwd: &Path, exe: &Path) -> Reply {
    if land.first().map(String::as_str) != Some("--hand-in") || !handed(done.code) || !serves {
        return done;
    }
    let Some(common) = clone_of::for_hand_in(cwd, &mut done, "the lane's runner", true) else {
        return done;
    };
    // The hand-in is committed and queued already, so under a hold it only learns that it waits.
    if let Some(h) = crate::hold::standing(&common) {
        done.stdout += &crate::hold::queued(&h, crate::hold::now());
        return done;
    }
    let started = start(&common, &runner_exe(&common, exe), "setsid", START_WAIT_S);
    done.stdout += &started.stdout;
    done.stderr += &started.stderr;
    done
}

// Whether a hand-in that ended with `code` put work in the lane. A fix-up whose merge into `staging` its builder still owes has: it
// belongs to its batch already.
fn handed(code: i32) -> bool {
    code == 0 || code == l7r_gate_task_tree::builder_tree::stopped_merge::OWED
}

// Starts the correctness tier's runner after each verb that can put a commit on `staging`: a hand-in, a filing (`--file-staged`),
// the page-session queue's filing (`--file-pages`) and a tick (`--tick`). A filing that started none would wait on `staging`, and
// `make builder-next` would offer tasks that no tree cut from `develop` holds. `staged` says whether the clone's hand-in base is
// `staged`, and only then is anything started. A hold does not keep it from starting, since this tier writes neither main nor the
// lane's tree. A verb that was refused starts nothing, and the start's failure never changes the verb's exit.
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
pub(crate) mod stand_in;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod start_tests;

#[cfg(test)]
mod on_lane_tests;

#[cfg(test)]
mod held_tests;

#[cfg(test)]
mod hold_tests;

#[cfg(test)]
mod validation_tests;

#[cfg(test)]
pub(crate) mod exec_tests;

#[cfg(test)]
mod parked_tests;
