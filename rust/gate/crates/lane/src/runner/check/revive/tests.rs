//! The killed tier's runner restarted (470 T39): only a kill - no lock, no `stop` line - only at `staged`, only past the grace, only
//! under the handout's line, and one line a kill's outcome on the lane's log.

use std::cell::{Cell, RefCell};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::memuse::RESERVE_BYTES;
use serde_json::{json, Value};

use super::{errored, killed, live_start, look, with, Ask, Watch, ERROR_WAIT_S, EVENT, GRACE_S};
use crate::log;
use crate::snapshot::{lines, TIER};

/// 10 GiB, the containers' cap.
const MAX: u64 = 10_737_418_240;

struct World {
    _dir: l7r_shared::tempdir::TempDir,
    common: PathBuf,
    proc: PathBuf,
    cgroup: PathBuf,
}

fn world(tag: &str) -> World {
    let dir = l7r_shared::tempdir::TempDir::new(tag);
    let (common, proc, cgroup) = (dir.join("common"), dir.join("proc"), dir.join("cgroup"));
    for d in [&common, &proc, &cgroup] {
        std::fs::create_dir_all(d).unwrap();
    }
    World {
        _dir: dir,
        common,
        proc,
        cgroup,
    }
}

impl World {
    /// This container's own use, bytes, against the 10 GiB cap.
    fn uses(&self, anon: u64) {
        std::fs::write(
            self.cgroup.join("memory.stat"),
            format!("anon {anon}\nkernel 0\n"),
        )
        .unwrap();
        std::fs::write(self.cgroup.join("memory.max"), format!("{MAX}\n")).unwrap();
    }

    /// A line of the tier's.
    fn tier(&self, event: &str, pid: u64) {
        log::append(
            &self.common,
            "2026-12-02T08:43:00Z",
            event,
            &json!({"tier": TIER, "pid": pid}),
        )
        .unwrap();
    }

    fn ask<'a>(&'a self, now: f64, staged: bool, start: &'a dyn Fn() -> Reply) -> Ask<'a> {
        Ask {
            common: &self.common,
            proc: &self.proc,
            cgroup: &self.cgroup,
            now,
            staged,
            start,
        }
    }

    fn restarts(&self) -> Vec<Value> {
        lines(&self.common)
            .into_iter()
            .filter(|l| l["event"] == EVENT)
            .collect()
    }
}

fn said(stdout: &str, stderr: &str) -> Reply {
    Reply {
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        code: 0,
    }
}

/// The tier's lock taken in this process with its pid written, as a started runner holds it.
fn hold(common: &Path) -> std::fs::File {
    let lock = super::super::lock_path(common);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let mut f = l7r_shared::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    f.write_all(std::process::id().to_string().as_bytes())
        .unwrap();
    f
}

#[test]
fn a_kill_is_a_tier_s_last_line_that_is_no_stop() {
    let w = world("revive-killed");
    assert_eq!(killed(&w.common), None);
    w.tier("start", 41);
    assert_eq!(killed(&w.common), Some(41));
    w.tier("snapshot", 0);
    assert_eq!(killed(&w.common), Some(41));
    w.tier(EVENT, 7);
    // its own restart line is left out
    assert_eq!(killed(&w.common), Some(41));
    w.tier("stop", 41);
    assert_eq!(killed(&w.common), None);
    // the lane runner's own lines are not the tier's
    log::append(
        &w.common,
        "2026-12-02T08:44:00Z",
        "start",
        &json!({"pid": 9}),
    )
    .unwrap();
    assert_eq!(killed(&w.common), None);
}

#[test]
fn a_killed_tier_is_restarted_past_the_grace_under_the_line_and_says_so() {
    let w = world("revive-restart");
    w.uses(2_000_000_000);
    w.tier("start", 41);
    let held = RefCell::new(None);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        *held.borrow_mut() = Some(hold(&w.common));
        said("lane: the correctness tier's runner started\n", "")
    };
    let mut watch = Watch::default();
    // first seen: the grace
    assert_eq!(look(&w.ask(1000.0, true, &start), &mut watch), None);
    assert_eq!(
        look(&w.ask(1000.0 + GRACE_S - 1.0, true, &start), &mut watch),
        None
    );
    assert_eq!(calls.get(), 0);
    let line = look(&w.ask(1000.0 + GRACE_S, true, &start), &mut watch).unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(line["outcome"], "restarted");
    assert_eq!(line["killed"], 41);
    assert_eq!(line["pid"], u64::from(std::process::id()));
    assert_eq!(line["from"], "own");
    assert_eq!(line["used"], 2_000_000_000_u64);
    // the line reserves both runners whole, neither found under the empty /proc
    let cap = l7r_shared::memuse::Use {
        used: 0,
        max: MAX,
        from: "own",
    };
    let want = cap.line(l7r_shared::memuse::REFUSE_FRAC) - 2 * RESERVE_BYTES;
    assert_eq!(line["line"], want);
    assert!(line["why"]
        .as_str()
        .unwrap()
        .contains("(pid 41) was killed (no stop line); restarted as pid"));
    assert_eq!(w.restarts().len(), 1);
    assert_eq!(w.restarts()[0]["tier"], TIER);
    // running now: nothing more
    assert_eq!(look(&w.ask(2000.0, true, &start), &mut watch), None);
    assert_eq!(calls.get(), 1);
}

#[test]
fn past_the_line_the_restart_waits_said_once_and_goes_once_under() {
    let w = world("revive-held");
    w.uses(6_000_000_000);
    w.tier("start", 41);
    let held = RefCell::new(None);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        *held.borrow_mut() = Some(hold(&w.common));
        said("", "")
    };
    let mut watch = Watch::default();
    assert_eq!(look(&w.ask(0.0, true, &start), &mut watch), None);
    let line = look(&w.ask(GRACE_S, true, &start), &mut watch).unwrap();
    assert_eq!(line["outcome"], "held");
    assert!(line["why"]
        .as_str()
        .unwrap()
        .contains("waits for memory under the handout's line (5.59 GiB in use"));
    // said once a kill
    assert_eq!(look(&w.ask(GRACE_S + 5.0, true, &start), &mut watch), None);
    assert_eq!(calls.get(), 0);
    w.uses(2_000_000_000);
    let line = look(&w.ask(GRACE_S + 10.0, true, &start), &mut watch).unwrap();
    assert_eq!(line["outcome"], "restarted");
    assert_eq!(calls.get(), 1);
    assert_eq!(w.restarts().len(), 2);
}

#[test]
fn a_failed_start_is_said_once_and_tried_again_after_the_grace() {
    let w = world("revive-failed");
    w.tier("start", 41);
    // no memory reading at all (no cgroup files, no samples): the start is not held, as a handout is not
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        said("", "lane: the build failed\n")
    };
    let mut watch = Watch::default();
    assert_eq!(look(&w.ask(0.0, true, &start), &mut watch), None);
    let line = look(&w.ask(GRACE_S, true, &start), &mut watch).unwrap();
    assert_eq!(line["outcome"], "failed");
    assert!(line.get("used").is_none());
    assert!(line["why"]
        .as_str()
        .unwrap()
        .ends_with("its restart failed (no memory reading): lane: the build failed"));
    // the grace again
    assert_eq!(look(&w.ask(GRACE_S + 5.0, true, &start), &mut watch), None);
    assert_eq!(calls.get(), 1);
    // tried, not said again
    assert_eq!(look(&w.ask(2.0 * GRACE_S, true, &start), &mut watch), None);
    assert_eq!(calls.get(), 2);
    assert_eq!(w.restarts().len(), 1);
}

#[test]
fn nothing_is_restarted_off_staged_while_held_or_after_a_stop() {
    let w = world("revive-none");
    w.uses(1_000_000_000);
    w.tier("start", 41);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        said("", "")
    };
    let mut watch = Watch::default();
    for now in [0.0, GRACE_S, 2.0 * GRACE_S] {
        // not staged
        assert_eq!(look(&w.ask(now, false, &start), &mut watch), None);
    }
    let lock = hold(&w.common);
    for now in [0.0, GRACE_S, 2.0 * GRACE_S] {
        // its lock held
        assert_eq!(look(&w.ask(now, true, &start), &mut watch), None);
    }
    drop(lock);
    w.tier("stop", 41);
    for now in [0.0, GRACE_S, 2.0 * GRACE_S] {
        assert_eq!(look(&w.ask(now, true, &start), &mut watch), None, "stopped");
    }
    assert_eq!(calls.get(), 0);
    assert!(w.restarts().is_empty());
    // the stand-in counts its calls, so the zero above is no start asked
    start();
    assert_eq!(calls.get(), 1);
}

#[test]
fn a_new_kill_restarts_its_grace() {
    let w = world("revive-new-kill");
    w.uses(1_000_000_000);
    w.tier("start", 41);
    let start = || said("", "");
    let mut watch = Watch::default();
    assert_eq!(look(&w.ask(0.0, true, &start), &mut watch), None);
    w.tier("start", 42);
    // pid 42 first seen now
    assert_eq!(look(&w.ask(GRACE_S, true, &start), &mut watch), None);
    let line = look(&w.ask(2.0 * GRACE_S, true, &start), &mut watch).unwrap();
    assert_eq!(line["killed"], 42);
}

#[test]
fn the_live_step_runs_its_step_and_looks_first() {
    let w = world("revive-with");
    w.tier("start", 41);
    let steps = Cell::new(0);
    // a scratch common directory with no switch record reads as no `staged` base: the look starts nothing
    let mut step = with(&w.common, || {
        steps.set(steps.get() + 1);
        Ok(true)
    });
    assert_eq!(step(), Ok(true));
    assert_eq!(step(), Ok(true));
    assert_eq!(steps.get(), 2);
    assert!(w.restarts().is_empty());
}

#[test]
fn the_live_start_is_the_tier_s_start() {
    let dir = l7r_shared::tempdir::TempDir::new("revive-live-start");
    l7r_gate_core::ci::fixtures::git(&dir, &["init", "-q", "-b", "main"]);
    let r = live_start(&dir.join(".git"), Path::new("/nonexistent/l7r-gate"))();
    let said = r.stdout;
    let none = said.contains("has no staging and develop branches");
    assert!(none, "{said}");
}

/// 477 T433, RED FIRST on 2026-12-12's four stops: a tier's runner whose step failed wrote `stop` `error: ...` and ended, and only
/// a hand-in or the session's `make lane-start` brought it back (check-2436's runner, stopped 00:15:04Z, started again 00:21:49Z
/// by the session's `make file-staged`). Such a stop is a dead runner too: restarted past its wait, said with the error.
#[test]
fn a_tier_stopped_on_an_error_is_restarted_past_its_wait_and_says_the_error() {
    let w = world("revive-errored");
    w.uses(1_000_000_000);
    w.tier("start", 41);
    let why = "error: develop was moved by another writer (to f72661c9d1) while snapshot check-2436 was bisected";
    log::append(
        &w.common,
        "2026-12-13T00:15:04Z",
        "stop",
        &json!({"tier": TIER, "pid": 41, "why": why}),
    )
    .unwrap();
    let held = RefCell::new(None);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        *held.borrow_mut() = Some(hold(&w.common));
        said("", "")
    };
    assert_eq!(killed(&w.common), None);
    assert_eq!(errored(&w.common), Some((41, why.to_owned())));
    let mut watch = Watch::default();
    assert_eq!(look(&w.ask(0.0, true, &start), &mut watch), None);
    // a kill's grace is not its wait
    assert_eq!(look(&w.ask(GRACE_S, true, &start), &mut watch), None);
    assert_eq!(
        look(&w.ask(ERROR_WAIT_S - 1.0, true, &start), &mut watch),
        None
    );
    assert_eq!(calls.get(), 0);
    let line = look(&w.ask(ERROR_WAIT_S, true, &start), &mut watch).unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(line["outcome"], "restarted");
    assert_eq!(line["errored"], 41);
    assert!(line.get("killed").is_none());
    let said = line["why"].as_str().unwrap();
    let want = format!("(pid 41) stopped on its step's error ({why}); restarted as pid");
    assert!(said.contains(&want), "{said}");
}

/// 486 T12 (the plan review of 2026-12-14): a death a live tier supervisor holds its lock over is the supervisor's to restart,
/// logged and counted toward its cap - revive asks no start while that lock is held, and acts as before once it is free.
#[test]
fn a_death_a_live_tier_supervisor_watches_is_left_to_it() {
    let w = world("revive-supervised");
    w.uses(1_000_000_000);
    w.tier("start", 41);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        said("", "")
    };
    let lock =
        crate::runner::supervise::lock_path(&w.common, crate::runner::supervise::Which::Check);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let held = l7r_shared::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let mut watch = Watch::default();
    for now in [0.0, GRACE_S, 2.0 * GRACE_S] {
        assert_eq!(look(&w.ask(now, true, &start), &mut watch), None);
    }
    assert_eq!(calls.get(), 0);
    drop(held);
    // read free before the next look: a child another test thread forks in that instant holds a copy of the lock's fd until its
    // exec (red once in 1,144 under coverage, 486 T12 r526)
    let which = crate::runner::supervise::Which::Check;
    let freed = (0..500).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(1));
        !crate::runner::supervise::held(&w.common, which)
    });
    assert!(freed);
    assert_eq!(look(&w.ask(3.0 * GRACE_S, true, &start), &mut watch), None);
    assert!(look(&w.ask(4.0 * GRACE_S, true, &start), &mut watch).is_some());
    assert_eq!(calls.get(), 1);
}
