// The correctness tier's runner: a second instance of the lane's, `karo-gate lane --work --tier check <common>`, one for each clone,
// which moves `develop` to what it finds green on `staging`. It has a lock of its own, `karo-lane/check.lock`, read by the lane's
// rule: the lock tells whether the runner lives, and the pid in the file is believed only of the process that holds it. `make
// lane-start` and `make lane-stop` start and stop it beside the lane's runner, and whatever puts a commit on
// `staging` starts it too ([`super::on_hand_in_check_tier`]). It is spawned as the lane's runner is, through the same program
// ([`super::runner_exe`]).
//
// A start in a clone without the tiers' branches (`staging` and `develop`, made by `make tiers-init`) starts nothing, says so and
// exits 0, so that the lane's start beside it stands. A lane hold does not keep this runner from starting: a hold is for a landing
// by hand, which writes main and the lane's tree, and this tier writes neither. It takes main into `staging` in a tree of its own
// and moves `develop`.
//
// The loop ([`work`]) turns every [`super::POLL_S`]. A stop request that names this runner ends it, read between snapshots so that
// the one in flight finishes first. [`super::LANE_IDLE_S`] with no snapshot run, and with no repair builder of its own still
// running, ends it as `idle`, but never while it starts the pool's builders, whose trees come free at any time. Every line it writes carries `"tier": "check"`, its `start` and `stop` lines too, so that nothing
// takes them for the lane runner's.
//
// This runner also starts the pool's builders and reads their ends (`karo_lane::lane_wake::promotion_dispatches`),
// on threads beside its loop (`crate::dispatch::run::with_beside`): a check takes from minutes to two hours, and a freed tree must not
// wait for it. Validation's runner does so elsewhere. It would be the wrong one here, since a hold or validation switched off, which
// keep work from main alone, would then leave every tree empty.
//
// A runner that was killed is started again by its supervisor. Where no supervisor watches, the lane's runner does it ([`revive`]).

use std::fmt::Write as _;
use std::io::{Seek as _, Write as _};
use std::path::Path;

use karo_gate_core::Reply;
use karo_os::tool::flock_within;
use serde_json::{json, Value};

use crate::check_lock::{argv, holder, lock_path, stop_path};
use crate::log;
use crate::snapshot::{self, Seen};
use crate::tier::TIER;

// Whether both tiers' branches stand in the clone of `common`. A git that could not answer counts as no.
#[must_use]
pub fn ready(common: &Path) -> bool {
    matches!(stand(common, 0.0, &|r| verify(common, r)), Ok(true))
}

// Whether both tiers' branches stand, each asked of git by `ask` until it answers, for up to `wait_s`. Under load a git can fail to
// start or to answer. Read as a branch missing, that would make a start say "no staging and develop branches", exit 0, and start
// nothing. So only git's own "not a commit" (exit 1) means that the branch is missing.
//
// # Errors
//
// A branch git never answered for within `wait_s`: what it last said.
fn stand(
    common: &Path,
    wait_s: f64,
    ask: &dyn Fn(&str) -> Result<bool, String>,
) -> Result<bool, String> {
    for name in ["staging", "develop"] {
        let r = snapshot_ref(name);
        let last = std::cell::RefCell::new(ask(&r));
        if last.borrow().is_err() {
            super::within(wait_s, || {
                let now = ask(&r);
                let done = now.is_ok();
                *last.borrow_mut() = now;
                done
            });
        }
        match last.into_inner() {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(e) => {
                return Err(format!(
                    "git -C {} could not say whether {r} stands: {e}",
                    common.display()
                ))
            }
        }
    }
    Ok(true)
}

// Asks git whether `r` names a commit in `common`'s clone.
fn verify(common: &Path, r: &str) -> Result<bool, String> {
    verified(karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args(["rev-parse", "-q", "--verify", r]),
    ))
}

// The answer of a `rev-parse -q --verify`: exit 0, the commit stands; exit 1, it does not. Anything else is no answer: git did not
// run, was ended by a signal, or failed itself (128).
fn verified(out: std::io::Result<std::process::Output>) -> Result<bool, String> {
    let out = out.map_err(|e| e.to_string())?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "{} {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

fn snapshot_ref(name: &str) -> String {
    format!("refs/heads/{name}^{{commit}}")
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// Writes a line of this tier's to the lane's log.
fn append(common: &Path, event: &str, fields: &Value) -> Result<(), String> {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    log::append(common, &karo_gate_core::record::repo::utc_now(), event, &v)
}

// The tier's start. Exit 0 where the runner started, runs already or has no branches to run on; 1 where a step on the way failed or
// the runner took no lock within `wait_s`.
#[must_use]
pub fn start(common: &Path, exe: &Path, launcher: &str, wait_s: f64) -> Reply {
    start_by(common, exe, (launcher, &mut super::detached), wait_s)
}

// [`start`] with its spawn handed in, beside the launcher that the command runs.
fn start_by(
    common: &Path,
    exe: &Path,
    (launcher, spawn): (&str, &mut super::Spawn),
    wait_s: f64,
) -> Reply {
    if let Some(pid) = holder(common) {
        return reply(
            format!("lane: the correctness tier's runner already runs (pid {pid})\n"),
            String::new(),
            0,
        );
    }
    match stand(common, wait_s, &|r| verify(common, r)) {
        Ok(true) => {}
        Ok(false) => return reply(
            "lane: the correctness tier has no staging and develop branches (make tiers-init makes them) - its runner is not started\n".to_owned(),
            String::new(),
            0,
        ),
        Err(e) => return reply(
            String::new(),
            format!("lane: {e} - the correctness tier's runner is not started; run make lane-start again\n"),
            1,
        ),
    }
    // The launcher spawned ([`super::runner_exe`]) has a stale tool built before it `exec`s, in the lane's tree where it is that
    // tree's. So the build runs here first, under the tree's lock, tried once. Where another holds the tree nothing is built and the launcher is told to build nothing either;
    // the runner rebuilds the tool itself once it can hold that lock (`moved`). `develop`'s build of the tools is not waited for where a
    // kept one stands: the runner starts on that one, and takes the new one before a later batch.
    let who = format!(
        "the correctness tier's start (pid {}), building the lane's tree's tool",
        std::process::id()
    );
    let held = match crate::tree_lock::take(common, &who) {
        Ok(held) => held,
        Err(e) => return reply(String::new(), e + "\n", 1),
    };
    let held_by = held.is_none().then(|| crate::tree_lock::holder(common));
    let built = if held.is_some() {
        crate::built::prebuild_ahead(exe).map_err(|e| {
            let log = crate::built::keep(common, &e);
            format!("{e}lane: the build's words are kept in {}\n", log.display())
        })
    } else {
        Ok(())
    };
    drop(held);
    if let Err(e) = built {
        return reply(String::new(), e, 1);
    }
    let _ = std::fs::create_dir_all(common.join(log::DIR));
    super::close_inherited();
    let words = argv(exe, common);
    // Spawned under its supervisor, which starts it again where it dies with work waiting.
    let spawned =
        super::supervise::supervised(crate::supervised::Which::Check, &words, exe, common);
    if let Err(e) = spawn(&mut super::spawn_unbuilt(
        launcher,
        &spawned,
        held_by.is_some(),
    )) {
        return reply(String::new(), format!("lane: {launcher}: {e}\n"), 1);
    }
    if super::within(wait_s, || holder(common).is_some()) {
        let pid = holder(common).unwrap_or_default();
        return reply(
            format!("lane: the correctness tier's runner started (pid {pid})\n"),
            String::new(),
            0,
        );
    }
    reply(
        String::new(),
        format!(
            "lane: started `{}`, but it holds no lock after {wait_s} s - run make lane-start again; a second failure is the runner's own (run it by hand to see why)\n{}",
            words.join(" "),
            super::unbuilt_why(held_by.as_deref())
        ),
        1,
    )
}

// PROCESS: LANE_STOPPED_BY_COMMAND.stopped_by_command
// The tier's stop: the runner is asked to end after its snapshot in flight and waited for `wait_s`. With `now` its process group is
// ended at once and its `stop` line written here. With no runner it says so, and a lock held with no live
// holder named is said to be held. Exit 0, or 1 where the request could not be written.
#[must_use]
pub fn stop(common: &Path, now: bool, wait_s: f64) -> Reply {
    stop_within(common, now, wait_s, super::settle::SETTLE_S)
}

// [`stop`] with the wait for a runner that has not yet written its pid, `settle_s`, handed in.
fn stop_within(common: &Path, now: bool, wait_s: f64, settle_s: f64) -> Reply {
    let lock = lock_path(common);
    let Some(pid) = super::settle::settled_holder_at(&lock, settle_s) else {
        return super::settle::no_holder(
            &lock,
            "the correctness tier's lock",
            "no correctness tier's runner",
        );
    };
    if now {
        // Its supervisor is ended first, so that it starts nothing again.
        super::supervise::end(common, crate::supervised::Which::Check);
        super::end_now(pid, &lock, wait_s);
        let wrote = append(
            common,
            "stop",
            &json!({"pid": pid, "why": "make lane-stop NOW=1"}),
        );
        return reply(
            format!("lane: the correctness tier's runner (pid {pid}) stopped at once (NOW=1)\n"),
            wrote.err().map(|e| e + "\n").unwrap_or_default(),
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
    if super::within(wait_s, || !super::held_at(&lock)) {
        let _ = writeln!(
            out,
            "lane: the correctness tier's runner (pid {pid}) stopped after its snapshot in flight"
        );
    } else {
        let _ = writeln!(out, "lane: the correctness tier's runner (pid {pid}) is asked to stop; it ends after the snapshot in flight (make lane-stop NOW=1 TIER=check ends it at once)");
    }
    reply(out, String::new(), 0)
}

// What the tier's loop reads and calls, handed in so that a test drives it on a clock of its own.
pub struct Run<'a> {
    pub common: &'a Path,
    pub pid: u32,
    pub idle_s: f64,
    pub poll_s: f64,
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // One step: true when it ran a snapshot, or while a repair builder this runner started still runs.
    pub step: &'a mut dyn FnMut() -> Result<bool, String>,
    // Asked before each step ([`moved`]): why the loop must end, where the tool of the lane's tree is no longer this runner's
    // build. The step is then not run.
    pub moved: &'a mut dyn FnMut() -> Option<String>,
}

fn requested(common: &Path) -> Option<String> {
    std::fs::read_to_string(stop_path(common))
        .ok()
        .map(|t| t.trim().to_owned())
}

// The tier's loop, from its `start` line to its `stop` line. It returns why it stopped.
//
// # Errors
//
// A step that failed, or a line that could not be written. The `stop` line names the error where it can be written.
pub fn work(run: &mut Run) -> Result<String, String> {
    let (common, pid) = (run.common, run.pid);
    let end = |why: &str| append(common, "stop", &json!({"pid": pid, "why": why}));
    if requested(common).is_some_and(|p| p != pid.to_string()) {
        let _ = std::fs::remove_file(stop_path(common));
    }
    append(
        common,
        "start",
        &json!({"pid": pid, "why": "make lane-start"}),
    )?;
    let mut last = (run.now)();
    loop {
        if requested(common).is_some_and(|p| p == pid.to_string()) {
            let _ = std::fs::remove_file(stop_path(common));
            end("make lane-stop")?;
            return Ok("make lane-stop".to_owned());
        }
        if let Some(why) = (run.moved)() {
            end(&why)?;
            return Ok(why);
        }
        match (run.step)() {
            Ok(true) => last = (run.now)(),
            Ok(false) => {}
            Err(e) => {
                let _ = end(&format!("error: {e}"));
                return Err(e);
            }
        }
        if (run.now)() - last >= run.idle_s {
            end("idle")?;
            return Ok("idle".to_owned());
        }
        (run.sleep)(run.poll_s);
    }
}

// What the tier runs beside the knob's checks, whatever the knob names: the list of what builders pay for (`make builder-steps`). It is
// asked here once for all because no builder may be made to ask it. Its place among them is the tier's to find (`snapshot/order.rs`): it
// runs on `develop`'s kept tools and compiles nothing, so it is a quick one, run before any compile.
// PROCESS: BUILDER_STEP_WEIGHED.asked_at_promotion
pub const STEPS: &str = "builder-steps";

// The tier's knobs `check-tier-wait-s` and `check-tier-checks`. They are read from the clone's switch record before each step, so
// that a `make tiers SET=` reaches a tier already running.
//
// # Errors
//
// A record or a value the knob's reader refuses, in its words.
pub fn knobs(common: &Path) -> Result<(f64, Vec<String>), String> {
    use karo_lane::tiers::{seconds, targets, CHECK_TIER_CHECKS, CHECK_TIER_WAIT_S};
    #[expect(
        clippy::cast_precision_loss,
        reason = "a wait in seconds, far below the 2^52 an f64 holds exactly"
    )]
    let wait = seconds(common, CHECK_TIER_WAIT_S)? as f64;
    let mut checks = targets(common, CHECK_TIER_CHECKS)?;
    if !checks.iter().any(|c| c == STEPS) {
        checks.push(STEPS.to_owned());
    }
    Ok((wait, checks))
}

// `karo-gate lane --work --tier check <common>`: the tier's detached runner. It takes its lock, or leaves at once where another won
// the race.
#[must_use]
pub fn work_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    // What the spawn set for the launcher must reach no check this runner runs: the checks judge `staging` by its own tree's build,
    // and build it where they need to.
    for k in super::UNBUILT.iter().chain(&[super::TOOLS]) {
        std::env::remove_var(k);
    }
    // A TERM to this pid alone ends its whole group, the checks it runs with it.
    super::term::catch();
    super::keep_logs(
        crate::gate::exe().as_deref(),
        karo_lane::lane_log::tail::enable,
    );
    // 502 T38: as the lane's runner, its steps' waits on a lock said, with who holds it
    crate::lock_wait::watch(
        crate::gate::exe().as_deref(),
        common,
        Some(crate::tier::TIER),
    );
    work_cli_with(common, env, moved::exec_live, &super::Clock::live())
}

// Looks after the repair builders this runner started, after each step. One that ended with nothing handed in has its owed line
// written again, which wakes the session, or, where a light builder gave it back, is started again in a Rust tree. One that lingers after its hand-in is ended once its grace is over. The answer is whether
// one still runs, or a repair waits for memory: that counts as work, so the runner does not idle out while there is a builder to wake
// for, to end or to start.
fn repair_builders(common: &Path) -> bool {
    let proc = Path::new("/proc");
    let now = karo_gate_core::record::repo::utc_now();
    let env = |k: &str| karo_text::env::opt(k);
    let _ = crate::dispatch::builder::tier::to_rust(common, &env, &now, proc);
    let _ = crate::dispatch::builder::tier::wake(common, &now, proc);
    let grace = crate::dispatch::reap::grace(&env);
    let _ = crate::dispatch::builder::tier::reap(common, &now, proc, grace);
    crate::dispatch::builder::tier::running(common, proc)
        || !crate::dispatch::builder::tier::held(common).is_empty()
}

// The readers of the builders' steps asked before a promotion takes its changes, so that a row that landed a moment ago is not met by it
// with nobody asked.
// PROCESS: BUILDER_STEP_WEIGHED.reader_asked_as_it_lands
fn steps_read(common: &Path, env: &dyn Fn(&str) -> Option<String>) {
    let now = karo_gate_core::record::repo::utc_now();
    let at = crate::dispatch::run::restart::At {
        common,
        env,
        now: &now,
    };
    let _ = crate::dispatch::run::step_readers::sweep(at, Path::new("/proc"));
}

// The second tree, where `develop` is asked a failed test, built beside the runner's work where it was not yet (`snapshot::readied`). The
// thread ends with the runner, and the next one's goes on.
fn second_built(common: &Path, env: &dyn Fn(&str) -> Option<String>) {
    let set = |name: &str| env(name).filter(|v| !v.is_empty());
    let root = set("KARO_BUILDER_CACHE").map(std::path::PathBuf::from);
    let home = || Some(Path::new(&set("HOME")?).join(".cache/l7r-cargo-target"));
    let Some(caches) = root.or_else(home) else {
        return;
    };
    let common = common.to_path_buf();
    std::thread::spawn(move || {
        let tree = |commit: &str| snapshot::second_tree(&common, commit);
        let second = snapshot::Second {
            tree: &tree,
            make: &snapshot::make_apart,
            look: snapshot::LOOK,
        };
        snapshot::readied(&common, &second, &caches);
    });
}

// [`work_cli`] with its `exec` and its clock handed in, so that a test can give an `exec` that fails and wait out no poll.
fn work_cli_with(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    exec: super::Exec,
    clock: &super::Clock,
) -> Reply {
    let knobs_s = super::knob(env, "LANE_IDLE_S", super::LANE_IDLE_S)
        .and_then(|idle| Ok((idle, super::knob(env, "LANE_POLL_S", super::POLL_S)?)));
    let (idle_s, poll_s) = match knobs_s {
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
    let taken = match super::adopt_at(&lock_path(common), env) {
        Some(f) => Ok(Some(f)),
        None => flock_within(&lock_path(common), clock.take_s),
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
    let tree = |commit: &str| snapshot::tree(common, commit);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        snapshot::recorded(common, tree, target, attempt)
    };
    let second_tree = |commit: &str| snapshot::second_tree(common, commit);
    second_built(common, env);
    let mut seen: Option<Seen> = None;
    let mut rest = snapshot::Rest::default();
    let mut step = || {
        let (wait_s, checks) = knobs(common)?;
        let t = snapshot::Tier {
            common,
            now: clock.now,
            wait_s,
            checks: &checks,
            tree: &tree,
            make: &make,
            push: &snapshot::direct::push,
            mirror: &snapshot::direct::mirror,
            refresh: &snapshot::tools,
            env,
            second: Some(snapshot::Second {
                tree: &second_tree,
                make: &snapshot::make,
                look: snapshot::LOOK,
            }),
        };
        steps_read(common, env);
        let ran = snapshot::polled(&t, &mut seen, &mut rest);
        let busy = repair_builders(common) || karo_lane::lane_wake::promotion_dispatches(common);
        ran.map(|r| r || busy)
    };
    let own = env(karo_gate_core::build::ENV);
    let (mut seen, found) = (None, std::cell::RefCell::new(None));
    let mut asked = || {
        let tree = crate::built::launcher_tree(common);
        let m = moved::outrun(common, &tree, own.as_deref(), &mut seen);
        let why = m.as_ref().map(|m| m.why.clone());
        *found.borrow_mut() = m;
        why
    };
    let mut run = Run {
        common,
        pid,
        idle_s,
        poll_s,
        now: clock.now,
        sleep: clock.sleep,
        step: &mut step,
        moved: &mut asked,
    };
    let which = crate::supervised::Which::Check;
    let done = crate::dispatch::run::with_beside(common, which, poll_s, || work(&mut run));
    // The runner goes on as the build it now has to be, its lock never let go.
    let on = found
        .take()
        .filter(|m: &super::Moved| done.as_ref().is_ok_and(|why| *why == m.why));
    if let Some(m) = on {
        return moved::go_on(common, pid, &m.launcher, lock, exec);
    }
    super::release(lock);
    match done {
        Ok(why) => reply(
            format!("lane: the correctness tier's runner stopped ({why})\n"),
            String::new(),
            0,
        ),
        Err(e) => reply(
            String::new(),
            format!("lane: the correctness tier's runner failed: {e}\n"),
            1,
        ),
    }
}

// `make lane`'s lines of the correctness tier: its runner, `develop` beside `staging`, and how its last snapshot stands. Empty
// where the tier has never written a line and its branches do not stand.
//
// `tip` gives each branch's commit, where it stands, so that `make lane` can read every ref it shows in one git call. It returns an
// owned `String` and not a generic type, because coverage counts each instance of a generic function apart, and the closures of a
// second one would count as lines no test reached.
#[must_use]
pub fn status(common: &Path, tip: &dyn Fn(&str) -> Option<String>) -> String {
    let own = crate::tier::lines(common);
    if own.is_empty() && !ready(common) {
        return String::new();
    }
    let runner = holder(common).map_or_else(
        || "no runner".to_owned(),
        |pid| format!("its runner pid {pid}"),
    );
    let tip = |r: &str| {
        tip(r).map_or_else(
            || "none".to_owned(),
            |s| s.get(..10).unwrap_or("").to_owned(),
        )
    };
    let mut out = format!(
        "lane: the correctness tier: {runner}; develop at {}, staging at {}\n",
        tip("develop"),
        tip("staging")
    );
    let last = own.iter().rev().find(|l| l["event"] == "snapshot");
    if let Some(s) = last {
        let id = s["id"].as_str().unwrap_or_default();
        // A `run` or `moved` line with a `prefix` is of a part of the snapshot, run alone to find what broke it, so it is not the
        // snapshot's own.
        let of = |e: &str| {
            own.iter()
                .rev()
                .find(|l| l["event"] == e && l["id"] == id && l["prefix"].is_null())
        };
        let state = match (of("moved"), of("run")) {
            (Some(_), _) => "green, develop moved to it".to_owned(),
            (None, Some(r)) if r["code"] != 0 => format!(
                "red in {}",
                r["red"]
                    .as_array()
                    .map(|a| a
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", "))
                    .unwrap_or_default()
            ),
            _ => "running".to_owned(),
        };
        let sha = s["snapshot"].as_str().unwrap_or_default();
        let _ = writeln!(
            out,
            "lane: the correctness tier's last snapshot {id} ({}): {state}",
            sha.get(..10).unwrap_or(sha)
        );
    }
    out
}

mod moved;
pub mod revive;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod start_tests;
