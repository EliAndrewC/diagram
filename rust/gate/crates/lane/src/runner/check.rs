// THE CORRECTNESS TIER'S RUNNER (feature 461 T135, plan D20): a SECOND instance of the lane's runner, `l7r-gate lane --work --tier
// check <common>`, one a clone, held by `flock` on its own lock `l7r-lane/check.lock` (the lock the truth of whether it lives, the
// pid written there named only while that process holds it: [`super::holder_at`], T62's rule), started and stopped beside the
// lane's by `make lane-start` and `make lane-stop` (`lane.rs`), and from the `staged` base by every hand-in ([`super::on_hand_in`]).
// Its spawn is the lane's (`setsid`, `/dev/null` streams, none of the caller's descriptors or make variables) through the same
// program ([`super::runner_exe`]), built where stale under the lane's tree's lock by this start itself - or, where another holds that
// tree, spawned told to build nothing, as the lane's start does (461 T115, T192; [`start`]).
//
// A START WITH NO TIERS' BRANCHES (`staging`, `develop`: `make tiers-init`) starts nothing and says so, exit 0 - the lane's start
// beside it stands. THE HOLD (`make lane-hold`) does not hold it: a hold is for a landing by hand, which writes main and the lane's
// tree, and this tier writes neither - it takes main into `staging` in its own tree and moves `develop`.
//
// ITS LOOP ([`work`]), each [`super::POLL_S`]: a stop request naming this runner ends it (`check-stop-request`, read between
// snapshots, so a snapshot in flight finishes first); one step ([`crate::snapshot::step`]); and [`super::LANE_IDLE_S`] with no
// snapshot run and no repair builder of its own running ends it (`idle`; 468 T99: [`crate::dispatch::builder::tier::running`]).
// Every line it writes carries `"tier": "check"` - its `start` and `stop` lines too, which the lane's wake therefore never reads
// as the lane runner's ([`crate::wake`]).
//
// `NOW=1` ends its process group at once (TERM, then KILL past the wait), and the STOPPER writes its `stop` line.
//
// A KILLED RUNNER (no lock, no `stop` line - memguard's, 2026-12-02) is restarted by the lane's runner before each of its steps,
// once memory is under the handout's line, with a `restart` line saying so ([`revive`], 470 T39).

use std::fmt::Write as _;
use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_gate_core::Reply;
use l7r_shared::tool::flock_within;
use serde_json::{json, Value};

use crate::log;
use crate::snapshot::{self, Seen, TIER};

// The tier's runner's lock, in the lane's directory.
pub const LOCK: &str = "check.lock";
// The stop request `make lane-stop` leaves for the tier's runner, in the lane's directory.
pub const STOP: &str = "check-stop-request";

// The tier's lock under the git common directory `common`.
#[must_use]
pub fn lock_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(LOCK)
}

// The tier's stop request under `common`.
#[must_use]
pub fn stop_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(STOP)
}

// The tier's live runner's pid.
#[must_use]
pub fn holder(common: &Path) -> Option<u32> {
    super::holder_at(&lock_path(common))
}

// The tier's runner's command line: the lane's with `--tier check` after `--work`.
#[must_use]
pub fn argv(exe: &Path, common: &Path) -> Vec<String> {
    vec![
        exe.to_string_lossy().into_owned(),
        "lane".to_owned(),
        "--work".to_owned(),
        "--tier".to_owned(),
        TIER.to_owned(),
        common.to_string_lossy().into_owned(),
    ]
}

// Both tiers' branches stand in the clone of `common` (a git that could not answer read as not).
#[must_use]
pub fn ready(common: &Path) -> bool {
    matches!(stand(common, 0.0, &|r| verify(common, r)), Ok(true))
}

// Whether both tiers' branches stand, each asked by `ask` until it answers, for up to `wait_s`; the last failure where one never
// did. Why (462 T635): a git that could not run or answer was read as a branch missing, so a start under load said "no staging
// and develop branches", exit 0, and started nothing - the start test's one red (`holder()` None, 2026-12-01), reproduced 50 of
// 50 by a git failing its first `rev-parse` (exit 128); a spawn failing under load is measured in this crate (EFAULT, 1 crate
// run of 16, 2026-12-01). Only git's own "not a commit" (exit 1) is the branch missing.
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

// `git rev-parse -q --verify <r>` in `common`'s clone, read by [`verified`].
fn verify(common: &Path, r: &str) -> Result<bool, String> {
    verified(l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args(["rev-parse", "-q", "--verify", r]),
    ))
}

// A `rev-parse -q --verify`'s answer: exit 0 the commit stands, exit 1 it does not; anything else - no git run, a signal, git's
// own error (128) - no answer.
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

// A line of the tier's own on the lane's log: `tier` first.
fn append(common: &Path, event: &str, fields: &Value) -> Result<(), String> {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    log::append(common, &l7r_gate_core::record::repo::utc_now(), event, &v)
}

// The tier's start (the module's doc): exit 0 started, running already, or with no branches to run on; 1 where the spawn failed or
// the runner took no lock within `wait_s`.
#[must_use]
pub fn start(common: &Path, exe: &Path, launcher: &str, wait_s: f64) -> Reply {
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
    // THE LANE'S TREE'S LOCK (461 T192, the lane's start's rule, 461 T113 and T115): the launcher spawned is the lane tree's, which
    // builds a stale `l7r-gate` there before it `exec`s - so the build runs here, under the tree's lock, tried; where another holds
    // the tree (a hand landing) nothing is built and the launcher is told to build nothing either (`UNBUILT`), the runner's compare
    // rebuilding once it holds the lock (461 T184, `moved`)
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
        super::prebuild(exe).map_err(|e| {
            let log = super::built::keep(common, &e);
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
    // 486 T12: spawned under its supervisor, which starts it again where it dies with work waiting
    let spawned = super::supervise::supervised(super::supervise::Which::Check, &words, exe, common);
    if let Err(e) = super::spawn_unbuilt(launcher, &spawned, held_by.is_some()).spawn() {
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

// The tier's stop: asked to end after its snapshot in flight, waited for `wait_s`; `now`: its process group ended at once and its
// `stop` line written here. Exit 0; with no runner, says so.
#[must_use]
pub fn stop(common: &Path, now: bool, wait_s: f64) -> Reply {
    let lock = lock_path(common);
    let Some(pid) = super::settle::settled_holder_at(&lock, super::settle::SETTLE_S) else {
        return reply(
            "lane: no correctness tier's runner\n".to_owned(),
            String::new(),
            0,
        );
    };
    if now {
        // 486 T12: its supervisor ended first, so it starts nothing again
        super::supervise::end(common, super::supervise::Which::Check);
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
        let _ = writeln!(out, "lane: the correctness tier's runner (pid {pid}) is asked to stop; it ends after the snapshot in flight (make lane-stop NOW=1 ends it at once)");
    }
    reply(out, String::new(), 0)
}

// What the tier's loop reads and calls, handed in so a test drives it on a clock of its own.
pub struct Run<'a> {
    pub common: &'a Path,
    pub pid: u32,
    pub idle_s: f64,
    pub poll_s: f64,
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // One step: true when it ran a snapshot, or a repair builder the runner started still runs (468 T99).
    pub step: &'a mut dyn FnMut() -> Result<bool, String>,
    // Asked before each step (461 T184, [`moved`]): the `stop` line's why where the lane tree's tool is no longer this runner's
    // build - the loop ends there, its step not run.
    pub moved: &'a mut dyn FnMut() -> Option<String>,
}

fn requested(common: &Path) -> Option<String> {
    std::fs::read_to_string(stop_path(common))
        .ok()
        .map(|t| t.trim().to_owned())
}

// The tier's loop, from its `start` line to its `stop` line: the why it stopped (`idle`, `make lane-stop`).
//
// # Errors
//
// A step that failed, or a line that could not be written; the `stop` line names it where it can be written.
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

// The tier's knobs read from the clone's switch record (`l7r_shared::tiers`, plan D19) before each step, so a `make tiers SET=`
// reaches a running tier: `check-tier-wait-s` and `check-tier-checks`.
//
// # Errors
//
// A record or value the knob refuses, as its reader says it.
pub fn knobs(common: &Path) -> Result<(f64, Vec<String>), String> {
    use l7r_shared::tiers::{seconds, targets, CHECK_TIER_CHECKS, CHECK_TIER_WAIT_S};
    #[expect(
        clippy::cast_precision_loss,
        reason = "a wait in seconds, far below the 2^52 an f64 holds exactly"
    )]
    let wait = seconds(common, CHECK_TIER_WAIT_S)? as f64;
    Ok((wait, targets(common, CHECK_TIER_CHECKS)?))
}

// `l7r-gate lane --work --tier check <common>`: the tier's detached runner. It takes its lock or leaves at once (another won the
// race), writes its pid there and runs [`work`] with the production step.
#[must_use]
pub fn work_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    // the tools' mark (464 T62, `super::TOOLS`) reaches no check this runner runs: they judge staging by its tree's own build
    // nor the build knobs a start under a held tree spawns it with (461 T192, `super::UNBUILT`): its checks build as they will
    for k in super::UNBUILT.iter().chain(&[super::TOOLS]) {
        std::env::remove_var(k);
    }
    // 464 T89: as the lane's runner, a TERM to this pid alone ends its whole group, the checks it runs with it
    super::term::catch();
    // 477 T733: as the lane's runner, its polls read the logs kept parsed, their appended bytes alone
    super::keep_logs();
    work_cli_with(common, env, moved::exec_live)
}

// The repair builders this runner started, after a step (468 T98, T99): one that ended with nothing handed in has its owed line
// written again, a wake; one lingering past its grace after its hand-in ended (477 T09); whether one still runs, which is work -
// the runner stays to wake for it, or to end it, never idling out under it.
fn repair_builders(common: &Path) -> bool {
    let proc = Path::new("/proc");
    let now = l7r_gate_core::record::repo::utc_now();
    let _ = crate::dispatch::builder::tier::wake(common, &now, proc);
    let grace = crate::dispatch::reap::grace(&|k: &str| l7r_shared::env::opt(k));
    let _ = crate::dispatch::builder::tier::reap(common, &now, proc, grace);
    crate::dispatch::builder::tier::running(common, proc)
}

// [`work_cli`] with its `exec` (`runner::Exec`, 461 T184).
fn work_cli_with(common: &Path, env: &dyn Fn(&str) -> Option<String>, exec: super::Exec) -> Reply {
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
    // the lock handed down by the image this one replaced (461 T184), else taken
    let taken = match super::adopt_at(&lock_path(common), env) {
        Some(f) => Ok(Some(f)),
        None => flock_within(&lock_path(common), super::TAKE_S),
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
    let tree = |commit: &str| snapshot::tree(common, commit);
    let mut seen: Option<Seen> = None;
    let mut step = || {
        let (wait_s, checks) = knobs(common)?;
        let t = snapshot::Tier {
            common,
            now: &now,
            wait_s,
            checks: &checks,
            tree: &tree,
            make: &snapshot::make,
            push: &snapshot::direct::push,
            mirror: &snapshot::direct::mirror,
            refresh: &snapshot::tools,
            env,
        };
        let ran = snapshot::step(&t, &mut seen);
        let busy = repair_builders(common);
        ran.map(|r| r || busy)
    };
    let (tree, own) = (moved::lane_tree(common), env(l7r_gate_core::build::ENV));
    let (mut seen, found) = (None, std::cell::RefCell::new(None));
    let mut asked = || {
        let m = moved::outrun(common, tree.as_deref(), own.as_deref(), &mut seen);
        let why = m.as_ref().map(|m| m.why.clone());
        *found.borrow_mut() = m;
        why
    };
    let mut run = Run {
        common,
        pid,
        idle_s,
        poll_s,
        now: &now,
        sleep: &sleep,
        step: &mut step,
        moved: &mut asked,
    };
    let done = work(&mut run);
    // THE RUNNER GOES ON AS THE LANE TREE'S TOOL (461 T184, `moved`'s doc): its lock's descriptor left open across the `exec`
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

// `make lane`'s lines of the correctness tier: its runner, `develop` against `staging`, and its last snapshot's state. Empty where
// the tier has never written a line and its branches do not stand.
//
// Each branch's tip is read by `tip` (`develop`, `staging`: its commit, where it stands): `make lane` reads every ref it shows in
// one `for-each-ref` (470 T97), where this asked `rev-parse` once a branch. Its tip is an owned `String`, not a generic `AsRef<str>`:
// a second instantiation's closures were lines no test reached (repair r214).
#[must_use]
pub fn status(common: &Path, tip: &dyn Fn(&str) -> Option<String>) -> String {
    let own = snapshot::lines(common);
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
        // a prefix's run or move (461 T137's bisection) is not the snapshot's own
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
