// A DEAD RUNNER RESTARTS ITSELF (feature 486 T12, plan D9, US4, FR-010): each runner - the lane's (`lane --work`) and the
// correctness tier's (`lane --work --tier check`) - is started under a SUPERVISOR, one parent process a runner, `l7r-gate lane
// --supervise <lane|check> <launcher> <common>`, which [`super::start`] and [`super::check::start`] spawn through `setsid` in
// place of the runner itself. The supervisor spawns the runner's own words (`<launcher> lane --work <common>`, [`super::argv`] or
// [`super::check::argv`], so the stall watchdog's `runs_lane` still matches it) as its child, in a process group of the child's
// own - so `NOW=1`'s kill of the runner's group leaves the supervisor - and waits on it.
//
// It never takes the runner's lock, whose `flock` stays the truth of whether the runner lives; it holds its own,
// `l7r-lane/supervise-<lane|check>.lock` ([`lock_path`]), which the lane's wait reads (`wake.rs`'s `wait_cli`): while it is held
// the wait writes no dead-runner line, so a restart and a death line never both wake the session. A supervisor that finds that
// lock held as it starts (a hand-in's start while an older supervisor waits out its grace) runs its child all the same and takes
// the lock when its child ends, waiting for it; the older one, finding another runner holding the runner's lock, ends.
//
// WHEN THE CHILD EXITS it waits the grace - `LANE_DEAD_GRACE_S` (30 s, a GUESS knob, `wake.rs`), never past `restart-s` - so a
// stopper's `stop` line, written after its kill, is read, and judges it by US4 scenario 1 ([`judge`]):
//
// - a stop by design ([`BY_DESIGN`]: `make lane-stop`, `NOW=1`, the idle exit, the hold's), a leave under a standing hold
//   (`work_cli`'s; `hold::release` starts the runner again), or another runner holding the lock ends the supervisor with it;
// - a death (no `stop` line after its `start`, or a `stop` on an error) with work waiting ([`lane_work`], [`check_work`])
//   starts the runner again as its child - its Recovery resuming an open batch (US4's edge case 4) - with one `restart` line on
//   the lane's log (when, which runner, the pid that died, why it was judged dead);
// - a death with no work waiting ends it: the next hand-in starts both runners, as before.
//
// PAST THE CAP: a runner restarted `restart-max` times within `restart-window-s` (GUESS knobs, `l7r_shared::tiers`; its
// `restart` lines of the log counted, so a new supervisor counts the old one's too) is not restarted again - the supervisor
// writes one `gave-up` line naming the runner and its restarts and exits, which the lane's wait reads as owed once
// (`wake.rs`'s `gave_up`). The coordinator watchdog restarts nothing.
//
// A CHILD BUILDS NOTHING BEFORE IT RUNS (a decision, 486 T12): every child is spawned with [`super::UNBUILT`] set - the tool
// there is runs, and the runner rebuilds and replaces itself once it holds its lock (461 T115, T153) - so a restart never builds
// in the lane's tree outside the tree's lock; the first child's tool the start built under that lock already.
//
// LABELS: the bounds are GUESSes (US4's, unmeasured); a supervisor, over the runners restarting each other, is the plan's
// choice (D9). A supervisor itself killed (the OOM killer, a reboot) leaves its runner unsupervised until the next hand-in or `make lane-start` - the exception ruled by `spec-fidelity`
// (2026-12-13, round 3) - and the wait's dead-runner line stands for it as before.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::{Seek as _, Write as _};
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::tool::flock_within;
use serde_json::{json, Value};

use super::{reply, HELD, START_WAIT_S, TAKE_S};
use crate::log;

// The event of a supervisor's restart line (the tier's revive writes the same event, 470 T39; this one carries `supervisor`).
pub const RESTART: &str = "restart";
// The event of a supervisor's line past the cap.
pub const GAVE_UP: &str = "gave-up";
// The `why`s of a runner's `stop` line that end it by design (US4 scenario 1): `make lane-stop`, `NOW=1`, the idle exit, the
// hold's. Any other - an error, a failed `exec` - is a death.
pub const BY_DESIGN: [&str; 4] = ["make lane-stop", "make lane-stop NOW=1", "idle", HELD];

// Which runner a supervisor watches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    // The lane's runner (`lane --work`).
    Lane,
    // The correctness tier's runner (`lane --work --tier check`).
    Check,
}

impl Which {
    // The word on the command line and in the lock's name: `lane` or `check`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "lane" => Some(Self::Lane),
            "check" => Some(Self::Check),
            _ => None,
        }
    }

    // The word [`Which::parse`] reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Lane => "lane",
            Self::Check => "check",
        }
    }

    // The runner in words.
    #[must_use]
    pub fn said(self) -> &'static str {
        match self {
            Self::Lane => "the lane's runner",
            Self::Check => "the correctness tier's runner",
        }
    }

    // The runner's own lock.
    #[must_use]
    pub fn runner_lock(self, common: &Path) -> PathBuf {
        match self {
            Self::Lane => super::lock_path(common),
            Self::Check => super::check::lock_path(common),
        }
    }

    // The runner's command line, `launcher` first.
    #[must_use]
    pub fn words(self, launcher: &Path, common: &Path) -> Vec<String> {
        match self {
            Self::Lane => super::argv(launcher, common),
            Self::Check => super::check::argv(launcher, common),
        }
    }

    // This runner's lines of the lane's log `all`: the tier's (`"tier": "check"`) or the lane's (none).
    fn own(self, all: &[Value]) -> Vec<Value> {
        all.iter()
            .filter(|l| (l["tier"] == crate::snapshot::TIER) == (self == Self::Check))
            .cloned()
            .collect()
    }

    // A line of this runner's on the lane's log, `tier` set for the correctness tier's.
    fn append(self, common: &Path, event: &str, mut fields: Value) -> Result<(), String> {
        if self == Self::Check {
            fields["tier"] = json!(crate::snapshot::TIER);
        }
        fields["supervisor"] = json!(self.name());
        log::append(
            common,
            &l7r_gate_core::record::repo::utc_now(),
            event,
            &fields,
        )
    }
}

// The supervisor's own lock under the git common directory `common`.
#[must_use]
pub fn lock_path(common: &Path, which: Which) -> PathBuf {
    // the names the guard's readers ask (486 T23, `l7r_shared::lane_wake::runner_restarting`)
    common.join(log::DIR).join(match which {
        Which::Lane => l7r_shared::lane_wake::SUPERVISE_LOCK,
        Which::Check => l7r_shared::lane_wake::SUPERVISE_CHECK_LOCK,
    })
}

// Whether a supervisor of `which` holds its lock.
#[must_use]
pub fn held(common: &Path, which: Which) -> bool {
    super::held_at(&lock_path(common, which))
}

// The supervisor's command line: `exe lane --supervise <which> <launcher> <common>`.
#[must_use]
pub fn argv(exe: &Path, which: Which, launcher: &Path, common: &Path) -> Vec<String> {
    vec![
        exe.to_string_lossy().into_owned(),
        "lane".to_owned(),
        "--supervise".to_owned(),
        which.name().to_owned(),
        launcher.to_string_lossy().into_owned(),
        common.to_string_lossy().into_owned(),
    ]
}

// The supervisor's bounds: its grace after a death, and the cap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    // Seconds after the child's exit before it is judged: `LANE_DEAD_GRACE_S`, at most `restart-s`.
    pub grace_s: f64,
    // `restart-max`.
    pub max: usize,
    // `restart-window-s`.
    pub window_s: f64,
}

// The bounds of `common`'s clone: the record's knobs (their defaults where it does not read) and `LANE_DEAD_GRACE_S` from `env`.
//
// # Errors
//
// A grace that is no number.
pub fn limits(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Result<Limits, String> {
    use l7r_shared::tiers::{seconds, whole, RESTART_MAX, RESTART_S, RESTART_WINDOW_S};
    let grace = super::knob(env, "LANE_DEAD_GRACE_S", crate::wake::DEAD_GRACE_S)?;
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "knob seconds and counts, far under 2^52"
    )]
    let (restart_s, max, window_s) = (
        seconds(common, RESTART_S).unwrap_or(300) as f64,
        whole(common, RESTART_MAX).unwrap_or(3) as usize,
        seconds(common, RESTART_WINDOW_S).unwrap_or(3600) as f64,
    );
    Ok(Limits {
        grace_s: grace.min(restart_s),
        max,
        window_s,
    })
}

// What a supervisor makes of its child's exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    // It ends, saying why.
    End(String),
    // It starts the runner again, saying why the runner was judged dead.
    Restart(String),
}

// US4 scenario 1 over this runner's lines `own` (the lane's log, [`Which::own`]): `hold` a standing hold, `other` the pid of
// another runner holding the lock, `work` what waits for the runner.
#[must_use]
pub fn judge(own: &[Value], hold: bool, other: Option<u32>, work: Option<String>) -> Verdict {
    if hold {
        return Verdict::End(format!("a hold stands ({HELD})"));
    }
    if let Some(pid) = other {
        return Verdict::End(format!("another runner holds its lock (pid {pid})"));
    }
    // the runner's own start and stop lines: a stop naming a batch is the batch's, never the runner's end
    let last = own
        .iter()
        .rev()
        .find(|l| l["batch"].is_null() && (l["event"] == "start" || l["event"] == "stop"));
    let stop = last
        .filter(|l| l["event"] == "stop")
        .map(|l| l["why"].as_str().unwrap_or_default().to_owned());
    if let Some(why) = stop.as_deref().filter(|w| BY_DESIGN.contains(w)) {
        return Verdict::End(format!("it stopped by design ({why})"));
    }
    let how = stop.map_or_else(
        || "it was killed (no stop line)".to_owned(),
        |why| format!("it stopped on {why}"),
    );
    match work {
        Some(w) => Verdict::Restart(format!("{how}, with work waiting ({w})")),
        None => Verdict::End(format!("{how}, with no work waiting")),
    }
}

// This supervisor's `restart` lines of `own` written within `window_s` before `now`.
#[must_use]
pub fn recent(own: &[Value], which: Which, now: f64, window_s: f64) -> Vec<&Value> {
    own.iter()
        .filter(|l| l["event"] == RESTART && l["supervisor"] == which.name())
        .filter(|l| {
            l["utc"]
                .as_str()
                .and_then(l7r_shared::iso::parse)
                .is_some_and(|t| now - t < window_s)
        })
        .collect()
}

// What the lane's runner has waiting: its open batch, the hand-ins it has not landed, or `develop` ahead of `origin/main`.
#[must_use]
pub fn lane_work(common: &Path) -> Option<String> {
    let lane = crate::wake::lane_only(&log::read(common));
    if let Some(b) = log::batches(&lane).pop().filter(log::Batch::open) {
        return Some(format!("batch {} open", b.id));
    }
    let waiting = crate::wake::waiting_on(common);
    if !waiting.is_empty() {
        return Some(format!("{} hand-in(s) waiting", waiting.len()));
    }
    let out = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args([
                "rev-list",
                "--count",
                "refs/remotes/origin/main..refs/heads/develop",
                "--",
            ]),
    )
    .ok()
    .filter(|o| o.status.success())?;
    let ahead: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
    (ahead > 0).then(|| format!("develop {ahead} commit(s) ahead of origin/main"))
}

// What the correctness tier's runner has waiting: a hand-in or filing on `staging` not promoted to `develop`.
#[must_use]
pub fn check_work(common: &Path) -> Option<String> {
    let (_, changes) = crate::wake::promotion::ahead(common)?;
    (!changes.is_empty()).then(|| format!("{} change(s) on staging not promoted", changes.len()))
}

// What one supervisor reads and calls, handed in so a test drives it with a child and a clock of its own.
pub struct Sup<'a> {
    pub common: &'a Path,
    pub which: Which,
    pub limits: Limits,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // The runner spawned and waited on: its pid once it has exited, or why it could not be spawned.
    pub run_child: &'a mut dyn FnMut() -> Result<u32, String>,
    // The supervisor's lock held, waiting for it where another holds it: false where it never came.
    pub take_lock: &'a mut dyn FnMut() -> bool,
    // Whether a hold stands (the lane's runner alone).
    pub hold: &'a dyn Fn() -> bool,
    // Another runner's pid holding the runner's lock.
    pub other: &'a dyn Fn() -> Option<u32>,
    // What waits for the runner ([`lane_work`], [`check_work`]).
    pub work: &'a dyn Fn() -> Option<String>,
}

// The supervisor's loop (the module's doc): the why it ended.
//
// # Errors
//
// The first child that could not be spawned, or a line that could not be written. A RESTART that cannot be spawned (EAGAIN or
// ENOMEM just after an OOM death) is no end (the plan review of 2026-12-14): the runner is still dead, so it is judged again after
// the grace and tried again with its own `restart` line, counted toward the cap, its `why` naming the spawn's error.
pub fn supervise(s: &mut Sup) -> Result<String, String> {
    let mut last = None;
    loop {
        let failed = match ((s.run_child)(), last) {
            (Ok(pid), _) => {
                last = Some(pid);
                None
            }
            (Err(e), None) => return Err(e),
            (Err(e), Some(_)) => Some(e),
        };
        let died = last.unwrap_or_default();
        if !(s.take_lock)() {
            return Ok("another supervisor watches the runner".to_owned());
        }
        (s.sleep)(s.limits.grace_s);
        let own = s.which.own(&log::read(s.common));
        let why = match judge(&own, (s.hold)(), (s.other)(), (s.work)()) {
            Verdict::End(why) => return Ok(why),
            Verdict::Restart(why) => match failed {
                None => why,
                Some(e) => format!("{why}; its restart could not be spawned ({e})"),
            },
        };
        let past = recent(&own, s.which, (s.now)(), s.limits.window_s);
        if past.len() >= s.limits.max {
            let at: Vec<&Value> = past.iter().map(|l| &l["utc"]).collect();
            let line = format!(
                "lane: {} (pid {died}) died again - {why} - after {} restart(s) within {} s, so it is not restarted again; make lane shows the lane, make lane-start starts it",
                s.which.said(),
                past.len(),
                s.limits.window_s
            );
            s.which.append(
                s.common,
                GAVE_UP,
                json!({"died": died, "restarts": at, "why": why, "line": line}),
            )?;
            return Ok(format!("gave up after {} restart(s)", past.len()));
        }
        s.which.append(
            s.common,
            RESTART,
            json!({"died": died, "why": why, "n": past.len() + 1, "outcome": "restarted"}),
        )?;
    }
}

// The runner's words spawned as the supervisor's child, in a process group of its own, and waited on: its pid.
fn spawn_and_wait(words: &[String]) -> Result<u32, String> {
    use std::os::unix::process::CommandExt as _;
    let mut child = super::spawn_unbuilt(&words[0], &words[1..], true)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("lane: {}: {e}", words[0]))?;
    let pid = child.id();
    let _ = child.wait();
    Ok(pid)
}

// `l7r-gate lane --supervise <which> <launcher> <common>`: the supervisor itself (the module's doc). Exit 0 where it ended; 1
// where its child could not be spawned or a line not written; 2 where a knob is no number.
#[must_use]
pub fn supervise_cli(
    which: Which,
    launcher: &Path,
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Reply {
    let limits = match limits(common, env) {
        Ok(l) => l,
        Err(e) => return reply(String::new(), e, 2),
    };
    let lock = lock_path(common, which);
    let mine: RefCell<Option<std::fs::File>> = RefCell::new(None);
    let take = |wait_s: f64| {
        if mine.borrow().is_some() {
            return true;
        }
        let Ok(Some(mut f)) = flock_within(&lock, wait_s) else {
            return false;
        };
        let _ = f
            .set_len(0)
            .and_then(|()| f.rewind())
            .and_then(|()| f.write_all(std::process::id().to_string().as_bytes()));
        *mine.borrow_mut() = Some(f);
        true
    };
    // tried once as it starts: an older supervisor in its grace holds it, and this one's child runs all the same
    take(TAKE_S);
    let words = which.words(launcher, common);
    let mut run_child = || spawn_and_wait(&words);
    let mut take_lock = || take(limits.grace_s + START_WAIT_S + TAKE_S);
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64()
    };
    let sleep = |s: f64| std::thread::sleep(std::time::Duration::from_secs_f64(s.max(0.0)));
    let hold = || which == Which::Lane && crate::hold::standing(common).is_some();
    let runner_lock = which.runner_lock(common);
    let other = || super::holder_at(&runner_lock);
    let work = || match which {
        Which::Lane => lane_work(common),
        Which::Check => check_work(common),
    };
    let done = supervise(&mut Sup {
        common,
        which,
        limits,
        now: &now,
        sleep: &sleep,
        run_child: &mut run_child,
        take_lock: &mut take_lock,
        hold: &hold,
        other: &other,
        work: &work,
    });
    if let Some(f) = mine.take() {
        super::release(f);
    }
    match done {
        Ok(why) => reply(
            format!("lane: {}'s supervisor ended ({why})\n", which.said()),
            String::new(),
            0,
        ),
        Err(e) => reply(String::new(), format!("{e}\n"), 1),
    }
}

// The pid of `which`'s live supervisor, where one holds its lock (written there as it took it).
#[must_use]
pub fn holder(common: &Path, which: Which) -> Option<u32> {
    super::holder_at(&lock_path(common, which))
}

// `make lane`'s line of each runner's supervisor (486 T12, the task line's `make lane-status` reader): its pid where one watches,
// and its last `restart` or `gave-up` line - when, the pid that died, why; none for a runner with neither.
#[must_use]
pub fn status_line(common: &Path) -> String {
    let all = log::read(common);
    let mut out = String::new();
    for which in [Which::Lane, Which::Check] {
        let last = all.iter().rev().find(|l| {
            l["supervisor"] == which.name() && (l["event"] == RESTART || l["event"] == GAVE_UP)
        });
        let pid = holder(common, which);
        if pid.is_none() && last.is_none() {
            continue;
        }
        let watch = pid.map_or_else(
            || "no supervisor".to_owned(),
            |p| format!("its supervisor pid {p}"),
        );
        let said = last.map_or_else(String::new, |l| {
            let (utc, died, why) = (text(&l["utc"]), &l["died"], text(&l["why"]));
            if l["event"] == GAVE_UP {
                format!(
                    "; it GAVE UP at {utc} (pid {died} died: {why}) - make lane-start starts it"
                )
            } else {
                format!("; last restarted at {utc} (pid {died} died: {why})")
            }
        });
        let _ = writeln!(out, "lane: {}: {watch}{said}", which.said());
    }
    out
}

// A line's string field, empty where it is none.
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

// `NOW=1`'s end of `which`'s supervisor, before its runner's group is ended, so it restarts nothing: TERM to its pid.
pub fn end(common: &Path, which: Which) {
    if let Some(pid) = holder(common, which) {
        crate::dispatch::builder::signal(
            &[crate::dispatch::builder::Target::Process(pid)],
            crate::dispatch::builder::SIGTERM,
        );
    }
}

// THE WORDS A START SPAWNS (486 T12, the module's doc): the runner's `words` (`exe` the launcher, over `common`) under its
// supervisor, `<supervisor> lane --supervise <which> <exe> <common>`, where the build has one ([`supervisor`]); the runner's
// own words where none.
pub(super) fn supervised(which: Which, words: &[String], exe: &Path, common: &Path) -> Vec<String> {
    supervised_by(supervisor().as_deref(), which, words, exe, common)
}

// [`supervised`] by the supervisor program `sup`.
pub(super) fn supervised_by(
    sup: Option<&Path>,
    which: Which,
    words: &[String],
    exe: &Path,
    common: &Path,
) -> Vec<String> {
    sup.map_or_else(|| words.to_vec(), |s| argv(s, which, exe, common))
}

// The supervisor's program: this process's own `l7r-gate` (the caller's build, kept loaded for the supervisor's life). A test
// build has none - its binary is the test harness - so its starts spawn the runner bare, as before (486 T12).
#[cfg(not(test))]
fn supervisor() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

// The test build's [`supervisor`]: none.
#[cfg(test)]
fn supervisor() -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests;
