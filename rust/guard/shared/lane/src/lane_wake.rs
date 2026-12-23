// THE LANE'S READ MARK (feature 461 T20, plan D9, data-model.md "The log line"): the `owed` lines of the lane's log
// (`l7r-lane/lane.jsonl` of the git common directory) not yet shown to the coordinator, taken ONCE. `l7r-gate lane wait` (`make
// lane-wait`, the lane crate's `wake.rs`) and the prompt hook (`clone-sync-hooks`) both read here, so one rule says what is unread:
// the lines past `l7r-lane/read-mark`, a byte offset into the log.
//
// WHICHEVER READER COMES FIRST MOVES THE MARK, the hook too (a decision, the easier route of D9's "prints any unread lane lines, so a
// wake-up command killed early loses nothing"): a hook that printed without moving it would have each re-armed wait print at once
// what the prompt already showed, a wake FR-005 does not list. So the read, the lines taken and the mark moved run under the mark's
// own lock (`read-mark.lock`, by `flock`, let go by `flock -u` before the close - 461 T14's reason: a child another thread forks holds
// a copy of the descriptor until its `exec`), and the mark is written whole by a rename. Only complete lines are taken: a writer's
// torn last line (no newline yet) is read again once whole. A mark past the log's end (the log replaced) reads from its start.
//
// It creates nothing where the lane has no log: a clone with no lane prints nothing and is left as it was.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

use l7r_base::names::{lane_dir, LANE_LOG, POOL_LOG};
// GUARD_EDIT_OK: feature 468 T230 - fix-up r264: `lines_of` read by `Reading` alone since `waiting` was removed
// GUARD_EDIT_OK: feature 477 T356 - a slow guard: `waiting_unasked` no longer called here (`lane_log::waiting_over`)
use l7r_base::tool::{flock, flock_within};

// The read mark: the byte offset into [`LANE_LOG`] up to which every `owed` line was shown.
pub const MARK: &str = "read-mark";
// The mark's lock, held while a reader reads, takes and moves.
pub const MARK_LOCK: &str = "read-mark.lock";
// GUESS: how long a reader waits for another holding the mark's lock (its read takes milliseconds) before it leaves the lines to
// that reader, which is showing them.
pub const LOCK_S: f64 = 5.0;

// The mark's offset as written; none where it is missing or no number.
fn mark_of(dir: &Path) -> Option<u64> {
    std::fs::read_to_string(dir.join(MARK))
        .ok()
        .and_then(|t| t.trim().parse().ok())
}

// Whether any byte of the log lies past the mark: asked without the lock, so a reader with nothing to take spawns no `flock`.
#[must_use]
pub fn unread(common: &Path) -> bool {
    let d = lane_dir(common);
    std::fs::metadata(d.join(LANE_LOG)).is_ok_and(|m| mark_of(&d) != Some(m.len()))
}

// The `line` of every `owed` event past the mark, in the log's order, and the mark moved past the last complete line read: each
// such line is taken once, by whichever reader comes first. Empty where there is no log, nothing past the mark, or another reader
// holds the lock past [`LOCK_S`].
#[must_use]
pub fn take_unread(common: &Path) -> Vec<String> {
    take_unread_split(common)
        .into_iter()
        .map(|(l, _)| l)
        .collect()
}

// GUARD_EDIT_OK: feature 468 T129 - adding an operation, the owed line that owes the session nothing and the wait's reading of it
// THE FIELD OF AN `owed` LINE THAT OWES THE SESSION NOTHING (468 T129; the GM 2026-12-03, of five wakes in 14 minutes on landed and
// fast-forward lines: "That is sooooooo much output and so many turns!"): written `true` on a batch landed, main fast-forwarded and
// a heartbeat while the lane's log still moves. `make lane-wait` ends on none of them ([`owes`]); each is kept past the mark and
// summed up in one line before the next line that owes an action ([`wake_lines`]). The prompt's reader shows it whole as ever.
pub const INFO: &str = "info";

// [`take_unread`] with each line's [`INFO`] mark beside it.
#[must_use]
pub fn take_unread_split(common: &Path) -> Vec<(String, bool)> {
    if !unread(common) {
        return Vec::new();
    }
    let d = lane_dir(common);
    let Ok(Some(lock)) = flock_within(&d.join(MARK_LOCK), LOCK_S) else {
        return Vec::new();
    };
    let taken = take(&d);
    let _ = flock(&lock, "-u");
    taken
}

// Whether any line past the mark owes the session an action: an `owed` line [`take_unread`] would take that is not [`INFO`]. Read
// without the lock and the mark not moved, as `wake.rs`'s settle window reads it.
#[must_use]
pub fn owes(common: &Path) -> bool {
    unread(common)
        && past_mark(&lane_dir(common)).is_some_and(|(b, _)| owed(&b).iter().any(|(_, info)| !info))
}

// The lines a wake prints from `taken` ([`take_unread_split`]): the [`INFO`] lines summed up in ONE line ahead (each less its
// `lane: `, joined by `; `), then the lines that owe an action, in the log's order.
#[must_use]
pub fn wake_lines(taken: Vec<(String, bool)>) -> Vec<String> {
    let (info, owe): (Vec<_>, Vec<_>) = taken.into_iter().partition(|(_, i)| *i);
    let said: Vec<&str> = info
        .iter()
        .map(|(l, _)| l.strip_prefix("lane: ").unwrap_or(l))
        .collect();
    let head =
        (!said.is_empty()).then(|| format!("lane: meanwhile, owing nothing: {}", said.join("; ")));
    head.into_iter()
        .chain(owe.into_iter().map(|(l, _)| l))
        .collect()
}

// The log's complete lines past the mark and the offset just past them; none where no complete line lies there.
// GUARD_EDIT_OK: 501 T20 - the same lines read in fewer bytes: the log from the mark on, no decision changed
fn past_mark(dir: &Path) -> Option<(Vec<u8>, usize)> {
    let (bytes, from) = from_mark(&dir.join(LANE_LOG), mark_of(dir))?;
    let end = bytes.iter().rposition(|b| *b == b'\n')?;
    let from = usize::try_from(from).ok()?;
    Some((bytes[..end].to_vec(), from + end + 1))
}

// The log's bytes from `mark` to its end and the offset they start at - from its start where no mark is or the mark is past its
// end. WHY (501 T20): the prompt read the lane's whole log (15 MB, 39,737 lines, 2026-12-21) to take the few lines past the mark.
fn from_mark(log: &Path, mark: Option<u64>) -> Option<(Vec<u8>, u64)> {
    let mut f = std::fs::File::open(log).ok()?;
    let len = f.metadata().ok()?.len();
    let from = mark.filter(|m| *m <= len).unwrap_or(0);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    Some((bytes, from))
}

// [`take_unread`] under the lock: the log read from the mark, its complete lines' owed lines, the mark moved past them.
fn take(dir: &Path) -> Vec<(String, bool)> {
    let Some((rest, to)) = past_mark(dir) else {
        return Vec::new();
    };
    let lines = owed(&rest);
    let tmp = dir.join(format!("{MARK}.{}", std::process::id()));
    let _ =
        std::fs::write(&tmp, to.to_string()).and_then(|()| std::fs::rename(&tmp, dir.join(MARK)));
    lines
}

// The `line` of each `owed` event among `bytes`' lines, with its [`INFO`] mark; a line that does not parse is skipped, as the log's
// reader skips it, and one written `shown` (464 T168: the Stop rule's block showed it) is passed over.
fn owed(bytes: &[u8]) -> Vec<(String, bool)> {
    String::from_utf8_lossy(bytes)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        // 468 T78: a line the lane's runner moved is its own agent's, no wake (`agent`)
        .filter(|l| l["event"] == "owed" && l[heartbeat::SHOWN] != true && l[agent::MOVED] != true)
        .filter_map(|l| l["line"].as_str().map(|s| (s.to_owned(), l[INFO] == true)))
        .collect()
}

// WHAT THE LANE HOLDS FOR ITS COORDINATOR (feature 461 T21, D9's Stop rule, read by `pool-idle-hooks`): an open batch, or a waiting
// hand-in while the runner lives - the cases in which a line owed to the coordinator will come, so its `make lane-wait` must run.
// THE ONE READING OF THE LANE'S STATES (`crate::lane_log`, 461 T63), which the lane crate's `log.rs` re-exports: an open batch is
// `lane_log::batches`' open one, a waiting hand-in `lane_log::state`'s `waiting` (`lane_log::waiting_unasked`), so a change to a
// batch's or a hand-in's state moves this rule with it. Two of its parts are read the easier way, each labeled:
// - "landed" is a `landed` line listing the hand-in, or its done ref gone; `origin/main` holding it (the lane's `held_by`) is not
//   asked, a git walk a Stop hook would pay every turn - but since 468 T129 [`holds_at`] asks plain ancestry of each WAITING one
//   (`merge-base --is-ancestor`, no walk where none waits), so a hand-in landed on `origin/main` while its done ref still stands
//   (461 T169's, held the Stop four days after it landed) holds nothing. Cost left: one landed as a different commit (a cherry-pick
//   by hand) still reads as waiting.
// - in PHASE 1 a waiting hand-in counts ONLY WHILE THE RUNNER LIVES (a deliberate deviation from D9's literal "a waiting hand-in"):
//   before T22 flips `HAND_IN_BASE` no hand-in starts the runner (T12 Decision 6), the coordinator lands each by hand, and a wait
//   over it could never wake (`wake::unserved` is quiet there on purpose). From PHASE 2'S BASE ([`serves_hand_ins`], 461 T64, T130) it counts
//   whether the runner lives or not: every hand-in starts the runner there, so one no runner serves is a start that failed, and the
//   wait this rule keeps armed says that death once (`wake::unserved`, 461 T56).

// The runner's lock, in [`LANE_DIR`] (the lane crate's `runner::LOCK`): held by `flock` while a runner lives.
pub const RUNNER_LOCK: &str = "lane.lock";

// Whether a runner holds the lane's lock: the file opened (never made) and the lock asked for at once, let go at once.
#[must_use]
pub fn runner_lives(common: &Path) -> bool {
    lock_held(common, RUNNER_LOCK)
}

// GUARD_EDIT_OK: feature 486 T23 - adding an operation: a runner's supervisor read as restarting
// A RUNNER ITS SUPERVISOR RESTARTS (486 T23, over 486 T12's supervisor): each runner runs under a supervisor holding
// `supervise-<lane|check>.lock` in [`LANE_DIR`] (the lane crate's `runner::supervise::lock_path`) for its whole life; after its child
// dies it waits `LANE_DEAD_GRACE_S` (30 s) and starts it again where work waits. So the supervisor's lock held with the runner's free
// is a RESTART within that grace, not a dead runner: the stall line says so, and the readers that ask whether a runner will serve
// (the Stop's phase-1 hold, the run list's picks, the tree's drop) read it as one living. A DECISION: the grace can also end in no
// restart (a stop by design the supervisor reads late, no work waiting); for those 30 s it reads as a restart, the supervisor's
// own end then freeing its lock.
// The lane's runner's supervisor's lock, in [`LANE_DIR`].
pub const SUPERVISE_LOCK: &str = "supervise-lane.lock";
// The correctness tier's runner's supervisor's lock, in [`LANE_DIR`].
pub const SUPERVISE_CHECK_LOCK: &str = "supervise-check.lock";

// Whether the lane's runner is being restarted: its supervisor holds its lock and no runner holds the runner's.
#[must_use]
pub fn runner_restarting(common: &Path) -> bool {
    !runner_lives(common) && lock_held(common, SUPERVISE_LOCK)
}

// Whether the correctness tier's runner is being restarted, as [`runner_restarting`] asks it of the tier's locks.
#[must_use]
pub fn check_restarting(common: &Path) -> bool {
    !lock_held(common, CHECK_LOCK) && lock_held(common, SUPERVISE_CHECK_LOCK)
}

// Whether the lane's runner lives or its supervisor is restarting it: the reading of a reader that asks whether a runner will
// serve the lane's work.
#[must_use]
pub fn runner_or_restart(common: &Path) -> bool {
    runner_lives(common) || lock_held(common, SUPERVISE_LOCK)
}

// GUARD_EDIT_OK: feature 477 T398 - adding an operation: the coordinator watchdog's lock, which the Stop reads as a wake source
// The coordinator watchdog's lock, in [`LANE_DIR`] (the lane crate's `watchdog`, 477 T398): held by `flock` while a `make watchdog` of
// the clone runs, so a second is refused and the pool-idle Stop reads it as a wake source.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
// PROCESS: `COORDINATOR_KEPT_AWAKE.unwoken_stop`
pub const WATCHDOG_LOCK: &str = "watchdog.lock";

// The correctness tier's runner's lock, in [`LANE_DIR`] (the lane crate's `runner::check::LOCK`, 461 T135).
pub const CHECK_LOCK: &str = "check.lock";

// Whether a runner holds the lock file `name` of [`LANE_DIR`] (the lane's [`RUNNER_LOCK`], the correctness tier's [`CHECK_LOCK`]).
#[must_use]
pub fn lock_held(common: &Path, name: &str) -> bool {
    std::fs::File::open(lane_dir(common).join(name)).is_ok_and(|f| {
        let free = flock(&f, "-n");
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor (461 T14)
        let _ = free && flock(&f, "-u");
        !free
    })
}

// WHETHER THE LANE SERVES HAND-INS, ASKED IN ONE PLACE (461 T56, T64; named for what it asks by T130, plan D17 - it was
// `origin_base`, and a reader that asks "is it `origin`" would read the third value as phase 1: no runner started, a quiet Stop
// rule): whether `base`, the hand-in base as `crate::tiers::hand_in_base` read it, has every hand-in start the runner (T12
// Decision 6). `origin` and `staged` do; `clone` (phase 1: the coordinator lands by hand) and a value the reader refuses, whose
// hand-in starts nothing, do not. The Stop rule ([`holds`]), `make lane-wait` (the lane crate's `wake.rs`) and the hand-in's
// runner start (the binary's `land_or_hand_in`) all ask it, here because the guard reaches no gate crate. The value is the
// clone's switch record's, never the environment's: the Stop hook and `make lane-wait` never saw a `HAND_IN_BASE=` given on
// `make builder-done`'s command line.
#[must_use]
pub fn serves_hand_ins(base: &Result<l7r_base::builder_pool::Base, String>) -> bool {
    use l7r_base::builder_pool::Base;
    matches!(base, Ok(Base::Origin | Base::Staged))
}

// What the lane under the git common directory `common` holds for its coordinator, said in a few words: its first open batch, else
// its first waiting hand-in - in phase 1 only while the runner lives, where the lane serves hand-ins whether it lives or not
// ([`holds_at`]); none where it holds neither. The base is the clone's record's (`crate::tiers::hand_in_base`), asked by
// [`serves_hand_ins`].
#[must_use]
pub fn holds(common: &Path) -> Option<String> {
    holds_in(&Reading::new(common.to_path_buf()))
}

// GUARD_EDIT_OK: feature 470 T141 - what the lane holds asked of the Stop's one reading
// [`holds`] asked of the reading `r` (470 T141: the Stop's one reading of the lane).
#[must_use]
pub fn holds_in(r: &Reading) -> Option<String> {
    holds_at_in(r, serves_hand_ins(&crate::tiers::hand_in_base(r.common())))
}

// [`holds`] on the base given, `origin` true from phase 2's base. In phase 1 a lane with no log holds nothing; from phase 2's a
// hand-in whose runner never started may have left none, so the hand-ins are read all the same.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
pub fn holds_at(common: &Path, origin: bool) -> Option<String> {
    holds_at_in(&Reading::new(common.to_path_buf()), origin)
}

// [`holds_at`] asked of the reading `r`.
fn holds_at_in(r: &Reading, origin: bool) -> Option<String> {
    let common = r.common();
    // GUARD_EDIT_OK: feature 489 T08 - under validation off a batch is parked and a hand-in's work is done once on develop
    let off = crate::validation::off(common);
    // GUARD_EDIT_OK: feature 477 T257 - the batches as the Stop's reading formed them once
    if let Some(b) = r.batches().iter().find(|b| b.open()).filter(|_| !off) {
        return Some(format!("batch {} is open", b.id));
    }
    // GUARD_EDIT_OK: feature 477 T356 - a slow guard: whether the log holds a line asked of the rules' lines first
    // GUARD_EDIT_OK: feature 486 T23 - a runner its supervisor restarts lives for this hold
    if !origin && (!r.lane_has_lines() || !runner_or_restart(common)) {
        return None;
    }
    // 468 T129: a hand-in `origin/main` already holds by ancestry waits on nothing (461 T169's c464a1de97, landed 2026-11-29, held
    // the Stop on 2026-12-03) - asked of the waiting ones alone, all at once in the reading (477 T249: it was one git a hand-in,
    // 288 a Stop), as the heartbeat's `standing` asks it
    // 489 T08: validation off, main not moving is no stall - a hand-in waits only until develop holds it, the promotion's work
    let waits = |c: &str| if off { !r.on_develop(c) } else { !r.on_main(c) };
    let switch = off
        .then(|| crate::validation::said(common, l7r_base::iso::now()))
        .flatten()
        .map(|s| format!(" to reach develop - {s}"))
        .unwrap_or_default();
    r.waiting().iter().find(|h| waits(&h.commit)).map(|h| {
        let short = h.commit.get(..10).unwrap_or(&h.commit);
        format!(
            "hand-in {} {} ({short}) waiting{switch}",
            h.feature,
            h.tasks.join(",")
        )
    })
}

// GUARD_EDIT_OK: feature 468 T230 - fix-up r264 (lane-220): `waiting`, its last caller moved onto `Reading` by 470 T143, removed
// The hand-ins waiting on the lane under `common` (`lane`, its log), `origin/main` not asked ([`crate::lane_log::waiting_unasked`], the Stop rule's
// reading), over the pool's log `pool` as the caller parsed it ([`Reading::pool`], 470 T143) and the done refs read here: one
// assembly for [`holds_at`] and the hold's rule (`crate::lane_hold::standing`, 461 T152), through [`Reading::waiting`].
// GUARD_EDIT_OK: feature 477 T257 - the pool's hand-ins as the Stop's reading read them once (`Reading::hand_ins`), not read again
// GUARD_EDIT_OK: feature 477 T356 - a slow guard: over the reading's rules' lines and its own batches, formed once a Stop
fn waiting_over(r: &Reading, all: &[crate::lane_log::HandIn]) -> Vec<crate::lane_log::HandIn> {
    // no hand-in ever: no git spawned, a Stop of every phase-2 coordinator asks this
    if all.is_empty() {
        return Vec::new();
    }
    // the done refs and the task branches (463 T149), a read that failed none, as before
    let refs = crate::task_refs::commits(r.common()).unwrap_or_default();
    crate::lane_log::waiting_over(all, &refs, r.lane_read(), r.batches())
}

// GUARD_EDIT_OK: feature 468 T78 - an agent the lane's runner started: its identity, its moved owed line, its stranded wake
pub mod agent;

// GUARD_EDIT_OK: feature 464 T66 - the dispatch the lane owes its coordinator, read by pool-idle-hooks' lane rule
pub mod owed;

// GUARD_EDIT_OK: feature 470 T141 - the lane's log and its waiting hand-ins read once a Stop
pub mod reading;
pub use reading::Reading;

// GUARD_EDIT_OK: feature 477 T249 - which waiting hand-ins origin/main holds, asked in two spawns
pub mod ancestry;

// GUARD_EDIT_OK: feature 464 T160 - the coordinator's heartbeat: origin/main unmoved past a ceiling while the lane has work
pub mod heartbeat;

// GUARD_EDIT_OK: feature 477 T515 - a runner's builder whose transcript stands silent, read by the runner and the stall line
pub mod silent;

// GUARD_EDIT_OK: feature 477 T611 - the runner's launch record, read by builder-brief and the builder dispatch guard
pub mod launched;

// GUARD_EDIT_OK: feature 497 T08 - the repairs the runner is briefing, read by every reader of the builder count
pub mod briefing;

// GUARD_EDIT_OK: 502 T36 - the session a process runs under, read from its own process, and the watchdog's state in one place
pub mod session_proc;
pub mod watchdog;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod holds_tests;

#[cfg(test)]
mod stop_tests;
