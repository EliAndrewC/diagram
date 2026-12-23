// THE LANE'S TWO WRITERS, WHERE EVERY CRATE REACHES THEM (feature 461 T131): the log's ([`append`], `l7r-lane/lane.jsonl`) and the
// repair entries' ([`file`], `l7r-lane/repairs.jsonl`), both in the git common directory. They were the lane crate's (`log.rs`,
// T11; `repairs.rs`, T15), which re-exports them under their old names. WHY HERE: the taking of main (the land crate's
// `take_main.rs`, plan D18) writes a `take-main` line and files an `integrate` entry, and the lane's runner is to run that taking
// (plan D20, D22) - so the land crate cannot build on the lane's, and a second writer of either file's form in the land crate
// would be a copy to keep in step by hand.
//
// A REPAIR ENTRY'S LINE, data-model.md's: `utc`, `repair` (`r<n>`, n one past the file's highest), `feature` (the spec directory's
// name, `461-landing-lane`), `tasks`, `kind`, `ejected` (always a list), `batch`, `why`, `units` and `attempt`. FILED ONCE: an
// entry of the same batch and the same `ejected` set is not written again - its id is returned - so a runner killed between the
// entry and its `eject` lines files no second repair when the batch is resumed (461 T15).
// GUARD_EDIT_OK: feature 461 T131 - the lane log's take-main event

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use l7r_base::names::LANE_DIR;
use l7r_base::names::LANE_LOG;

// The events of data-model.md's tables, the only ones [`append`] writes.
// GUARD_EDIT_OK: feature 461 T135 - the correctness tier's snapshot and moved events
// GUARD_EDIT_OK: feature 464 T66 - the gate run beside an owed review or fix-up check
// GUARD_EDIT_OK: feature 464 T103 - the correctness tier's probe of a red on develop alone
// GUARD_EDIT_OK: feature 461 T232 - the blocking class's direct landing of develop onto main
// GUARD_EDIT_OK: feature 463 T116 - the develop branch layout migration's layout event (plan D6)
// GUARD_EDIT_OK: feature 468 T77 - the event list grows by the move event
// GUARD_EDIT_OK: feature 470 T36 - the correctness tier's waits event, a hand-in held for its dependency's repair
// GUARD_EDIT_OK: feature 468 T73 - the event list grows by the linted event
// GUARD_EDIT_OK: feature 470 T39 - adding an operation, the restart event of a killed correctness tier's runner
// GUARD_EDIT_OK: feature 470 T134 - adding two operations, the rebuild and rebuilt events of a runner's tools build
// GUARD_EDIT_OK: feature 477 T500 - the event list grows by the carried-past event
// GUARD_EDIT_OK: feature 486 T12 - adding an operation, the gave-up event of a runner's supervisor past its cap
// GUARD_EDIT_OK: feature 499 T34 - adding an operation, the whole event of a snapshot batch red in no unit
pub const EVENTS: [&str; 61] = [
    "start",
    "stop",
    "batch",
    "carry",
    "run",
    "flaky",
    "fixup",
    "fixed",
    "attribute",
    "push",
    "eject",
    "landed",
    "owed",
    "hold",
    "release",
    // a setting of the switch record changed (461 T130, plan D19): `knob`, `from`, `to`, `why`, `who`
    "knob",
    // `staging` took main (461 T131, plan D18): `main`, `to`; or could not: `main`, `conflict` (the files), `repair`
    "take-main",
    // the correctness tier froze `staging`'s tip (461 T135, plan D20): `tier`, `id`, `snapshot`, `develop`, `changes`
    "snapshot",
    // the correctness tier moved `develop` to a snapshot it ran green (461 T135): `tier`, `id`, `snapshot`, `from`, `minutes`
    "moved",
    // a change ejected by a revert commit (461 T136, plan D21 step 3): `branch`, `reverted`, `to`, `snapshot`, `with` - written
    // before its `eject` line and naming the change under `reverted`, never `change`, so the `eject` stays the last line naming it
    "revert",
    // a backup push of `staging` or `develop` tried (461 T145, plan D16): `branch`, `commit`, `ok`, `seconds`; a failure's `last`
    "backup-push",
    // the batch step put off by another holder of the lane's tree's lock (461 T116): `holder`, once a holding, not once a poll
    "tree-held",
    // a refusal before the push the lane answers itself (461 T117): the ledger row's, the set run again once on `origin/main` taken
    // anew - `n`, `why` `ledger`, `line`, `attempt`; or a gate the tree's gate lock refused, its live holder waited out and the same
    // set run again (464 T88) - `n`, `why` `gate`, `pid` (the holder), `line`, `attempt`
    "again",
    // the gate run beside an owed tier review or fix-up check (464 T66): `n`, `head` (the candidate gated), `done` (its exit),
    // `t0`, `t1`, `minutes`, `attempt`; or `n` and `dropped` true, read neither green nor red (the check stopped the runner)
    "beside",
    // the runner waited out a live gate in the lane's tree before bringing it - a killed runner's, whose child ran on (464 T82):
    // `batch`, `pid`, `tree`; once a wait
    "gate-wait",
    // a live runner's step took an open batch the session held - its tier review's or fix-up check's reply recorded, or its fix-up's
    // commit arrived (464 T82): `batch`, `why` (`review` or `fixup`); the batch reads `gating` from here, not still awaiting the session
    "taken",
    // the correctness tier ran a placed red's crate again on `develop` alone (464 T103): `tier`, `id`, `develop`, `crate`, `code`,
    // `attempt` - red there, the red is develop's own and its change is ejected under the one `develop` repair
    "probe",
    // a move of `develop` over a `[blocking]` task's hand-in fast-forwarded main to it, or could not (461 T232): `tier`, `id`,
    // `develop`, `main`, `tasks`, `pushed`; `mirror` (and `mirror_why`) where it pushed, `why` where it did not
    "direct",
    // a snapshot batch's spec or archive row `staging` had fixed, its files taken onto the candidate (465 T11): `batch`, `staging`,
    // `paths`, `commit`
    "spec-taken",
    // a snapshot batch's red check run again alone over its crates on `staging`'s tip before a repair or eject is owed for it (465
    // T20): `batch`, `n`, `snapshot`, `frozen`, `staging`, `units`, `step`, `crates`, `code`, `attempt` - `code` 0, the repair dropped
    "recheck",
    // a snapshot batch's first pass refused on rows naming no change but naming files (468 T11): `batch`, `n`, `frozen`, `rows`,
    // `files`, `owners`, `checks` (those refusing), `attempt` - the batch ends and no batch forms again on `frozen`, nor on a later
    // tip of `develop` that refuses those checks still (494 T74, a `develop-wait` line of the ended batch)
    "unowned",
    // a fix-up the lane ended superseded folded into the next one it asked (468 T58, the lane's `lane_batch/src/run/fixup/fold.rs`):
    // `repair`, `batch` (the superseded one's), `into`, `into_batch`, `units` (added), `commit` (where it was handed in), `parked`
    "folded",
    // the lane's lint head start for a fix-up it asked (468 T73, the lane's `lane_batch/src/run/fixup/head.rs`): `repair`, `batch`, `commit`
    // (kept at `refs/l7r/fixup-lint/<batch>`), `base`, `crates` (those `make lint-fix` ran over), `failed`, `left` (past its cap)
    "linted",
    // a run of the develop branch layout's migration that wrote (463 T116, plan D6: "Each run writes a `layout` line on the lane's
    // log"): `verb` (`move`, `restore`), `step`, `checkout`, and what it made or removed (`made`, `left`, `failed`; `removed`)
    "layout",
    // GUARD_EDIT_OK: feature 468 T77 - a new operation, the lane log's move event for a routine move the runner makes
    // a routine move the runner made itself in place of waking the session (468 T77, the lane's `moves.rs`): `move` (`moot`), then
    // its own fields - for `moot`, `repair`, `batch`, `carried` (each commit's evidence), `said`
    "move",
    // a hand-in the correctness tier holds short of its snapshot (470 T36, the lane's `snapshot/waits.rs`): `change`, `on` (the
    // ejected change its base held), `revert`, `repair`, `cut` (the commit the snapshot stops at)
    "waits",
    // a killed correctness tier's runner seen by the lane's runner (470 T39, the lane's `lane_runner/src/runner/check/revive.rs`): `tier`, `killed`
    // (its pid), `outcome` (`restarted`, `held` past the memory line, `failed`), `why`; `pid` the new one; `used`, `max`, `from`, `line`
    "restart",
    // GUARD_EDIT_OK: feature 468 T157 - a new operation, a snapshot batch ended on its spent fix-up's stopping findings
    // a snapshot batch ended on stopping findings its spent fix-up left that no ejection takes out (468 T157, the lane's
    // `lane_snapshot/src/run/snapshot/spent.rs`): `batch`, `snapshot`, `repair` - no snapshot batch forms until that repair is on `develop`
    "spent",
    // GUARD_EDIT_OK: feature 468 T164 - a new operation, a snapshot batch formed again without the changes an ordering hold names
    // a snapshot batch's first pass held changes on an ordering row alone - a tick refused while the round arbiter's tooling fix is
    // open (468 T164, the lane's `lane_snapshot/src/run/snapshot/out.rs`): `batch`, `held`, `built_on` (those whose pick stopped without them),
    // `candidate` (the batch's new tip, on `origin/main`), `at` - the rest run in the same batch
    "held-out",
    // a runner's ask of its tree's tools build begun (470 T134, the lane's `lane_batch/src/built.rs`, `tool_moved_said`): `pid`, and `tier`
    // for the correctness tier's - the status line reads `rebuilding tools since H:MM` until its `rebuilt`, `start` or `stop` line
    "rebuild",
    // that build ended (470 T134): `pid`, `tier` as above, `seconds`, `moved` (the runner goes on as the new build), `ok`
    "rebuilt",
    // GUARD_EDIT_OK: feature 502 T38 - two new operations, a lane step's wait on a lock said with its holder, and that wait's end
    // a process under a runner waiting on a lock file past two minutes (502 T38, the lane's `lane_batch/src/lock_wait.rs`): `pid` (the
    // runner's), `tier` as above, `lock`, `holder` (its pid; null where none was found), `who` (its command line), `seconds`
    "lock-wait",
    // that wait over (502 T38): `pid`, `tier`, `lock`, `seconds` in all
    "lock-waited",
    // GUARD_EDIT_OK: feature 477 T146 - a new operation, one change of an open batch asked ejected by hand on the arbiter's ruling
    // one change of an open snapshot batch asked ejected on the round arbiter's ruling (477 T146, the lane's `lane_batch/src/eject_ask.rs`, `make
    // lane-eject`): `batch`, `change`, `reason`, `ruling`, `units` - the runner ejects it by a revert before its next run
    "eject-asked",
    // GUARD_EDIT_OK: feature 501 T15 - a new operation, a refused batch's rows asked again once its named changes are out
    // the first pass's rows asked again over a snapshot batch's candidate once a refusal's changes were ejected or held out (501 T15, the
    // lane's `lane_snapshot/src/run/snapshot/rows_again.rs`): `batch`, `n` (the refused attempt), `set`, `red`, `minutes`, `attempt`
    "rows-again",
    // GUARD_EDIT_OK: feature 477 T198 - a new operation, a promotion's ticks of the hand-ins it moved onto develop
    // a move of `develop` that promoted a hand-in owning a task id (477 T198, the lane's `snapshot/promoted.rs`): `id`, `develop` (the
    // tip it stands at); it ticks nothing since 486 T06 (plan D3), a box ticking inside the hand-in that carries its work (486 T05)
    "promoted",
    // GUARD_EDIT_OK: feature 477 T314 - a new operation, the batch step's reason for forming no batch while hand-ins wait
    // the batch step declined to form a batch with hand-ins waiting (477 T314, the lane's `lane_batch/src/run/declines.rs`): `why`, `at` (the
    // runner's clock) - once a state; `cleared` true and `at` where a standing state ends with no batch formed
    "declines",
    // GUARD_EDIT_OK: feature 477 T151 - a new operation, a snapshot batch waiting on develop for rows naming no change and no file
    // a snapshot batch's first pass refused on rows naming no change and no file of it, waiting on `develop` (477 T151, the lane's
    // `lane_batch/src/run/unowned/develop.rs`): `batch`, `n`, `frozen`, `rows`, `state` (`pending`, `refused`, `rebuilt`, `answered`),
    // `attempt`; `develop` (the tip re-checked) on each re-check - no attempt of the batch runs while it stands; and after an
    // `unowned` end, whether `develop` (the tip asked) refuses that batch's `checks` still: `refused` or `answered` (494 T74)
    "develop-wait",
    // GUARD_EDIT_OK: feature 477 T151 - a new operation, a waiting batch ended to re-form on the develop tip that answered its rows
    // those rows' checks passed on `develop`'s tip (477 T151): `batch`, `frozen`, `develop`, `rows`, `attempt` - the batch ends and
    // the next step forms it on `develop`'s tip, once
    "reformed",
    // GUARD_EDIT_OK: feature 477 T579 - a new operation, a stop on a stale snapshot read again at a restart
    // a snapshot batch's first pass refused on rows naming no change of it, a row beside naming one, `develop` not yet past its
    // snapshot (477 T579, the lane's `lane_batch/src/run/unowned/past.rs`): `batch`, `n`, `frozen`, `rows`, `attempt` - a resume whose
    // `develop` has moved past the snapshot since ends the batch, its snapshot never run again
    "stale-stop",
    // GUARD_EDIT_OK: feature 483 T55 - two new operations, a correctness tier snapshot held for its tier review and its hold's end
    // a correctness tier snapshot run green and held for its tier review at review-tier staged-to-develop (483 T55, the lane's
    // `snapshot/review.rs`): `id`, `snapshot`, `why` (`review`) - `develop` moves once the review is green
    "review-held",
    // that hold ended on a red review (483 T55): `id`, `snapshot`, and `ejected` (the changes its findings named, ejected) or `spent`
    // and `repair` (a finding no ejection takes out, filed as one repair)
    "review-released",
    // GUARD_EDIT_OK: feature 489 T99 - a new operation, a correctness tier green kept where it cannot be promoted
    // a correctness tier green that does not merge with the filings `develop` took meanwhile (489 T99, the lane's
    // `snapshot/kept.rs`): `id`, `snapshot`, `stands`, `why` - the promotion is tried again on the same run once `develop` moves
    "kept",
    // GUARD_EDIT_OK: feature 477 T476 - a new operation, a said stalled taking's repair found held
    // a stalled taking's repair the lane said found held by a builder (477 T476, the lane's `lane_snapshot/src/run/snapshot/stalled.rs`): `repair`
    // - its unheld spell ended, so found unheld again it is said again
    "stalled-held",
    // GUARD_EDIT_OK: feature 477 T500 - a new operation, the correctness tier carried past a commit on the arbiter's ruling
    // the correctness tier carried past a commit on the round arbiter's ruling (477 T500, the lane's `lane_tier/src/tier_carry.rs`, `make
    // tier-carry`): `change`, `reason`, `ruling` - a snapshot a waiting hand-in would cut at or before it runs whole
    "carried-past",
    // GUARD_EDIT_OK: feature 486 T12 - a new operation, a runner's supervisor past its cap
    // a runner's supervisor gave up restarting it past `restart-max` restarts within `restart-window-s` (486 T12, the lane's
    // `lane_runner/src/runner/supervise.rs`): `supervisor` (`lane`, `check`), `tier` for the correctness tier's, `died` (the pid), `restarts` (their
    // times), `why`, `line` - the lane's wait owes it once; its `restart` lines carry `supervisor`, `died`, `why`, `n`, `outcome`
    "gave-up",
    // GUARD_EDIT_OK: feature 477 T751 - a new operation, the wind-down's park of the batch in flight
    // the lane's runner parked its batch in flight for a wind-down (477 T751, the lane's `lane_batch/src/run/park.rs`): `batch` (where one is
    // open), `before` (what it parked before: `a gate attempt`), `why` (`lane_hold::winding`'s words) - the batch stays open
    "park",
    // GUARD_EDIT_OK: feature 499 T34 - a new operation, the end of a snapshot batch red in no unit, not bisected
    // a snapshot batch red in no unit ended with ONE repair on the whole candidate, not bisected (499 T34, the lane's
    // `lane_snapshot/src/run/snapshot/red.rs`, `whole`): `batch`, `snapshot`, `repair` - no snapshot batch forms until that repair is on develop
    "whole",
    // GUARD_EDIT_OK: feature 499 T04 - a new operation, a suite's red the record placed on a change but standing before it
    // a hook suite's red the correctness tier's record placed on a change, red on the prefix before it too, that suite run by name
    // (499 T04, the lane's `lane_tier/src/snapshot/red.rs`, `charge`): `id`, `snapshot`, `change`, `units`, `k` (the prefix's length),
    // `attempt` - the change is not ejected for those units, which are bisected for, or owed as develop's red where `develop` shows them
    "spared",
    // GUARD_EDIT_OK: feature 516 T52 - a new operation, the change a failing test placed on several turns red at
    // a failing test the correctness tier's record placed on several changes, its crate run again at one of them (516 T52, the lane's
    // `lane_tier/src/snapshot/red/contested.rs`): `id`, `snapshot`, `change`, `k`, `crate`, `units`, `code`, `red`, `minutes`, `attempt`
    "contested",
    // GUARD_EDIT_OK: feature 501 T03 - a new operation, a correctness tier snapshot's red run once more after a stray prefix
    // a correctness tier snapshot's red checks run once more after its bisection met a prefix red on another case of the snapshot's
    // hook suite (501 T03, the lane's `lane_tier/src/snapshot/red/stray.rs`): `id`, `snapshot`, `k`, `suite`, `first`, `prefix` (the
    // two runs' cases), `red`, `reproduced`, `why`, `minutes`, `attempt` - held, one `owed` line `stray`; else ended as a green snapshot
    "rerun",
];

// The repairs' file, in the lane's directory.
pub const REPAIRS: &str = "repairs.jsonl";

// The log's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(LANE_DIR).join(LANE_LOG)
}

// The repairs' lock, in the lane's directory (lane-72's review f116): held by `flock` around each read-and-write of [`REPAIRS`] -
// [`file_with`]'s read for the next id and its append, [`amend`]'s read and rename - since the lane is NOT the file's one writer:
// the land crate's `take_main.rs` files an `integrate` entry through [`file`], from a process of its own
// (`land --take-main`), and an entry appended between `amend`'s read and its rename was lost.
pub const REPAIRS_LOCK: &str = "repairs.lock";

// How long a writer waits for [`REPAIRS_LOCK`] before refusing, in seconds: a GUESS knob, far past one read and write of the file.
const REPAIRS_LOCK_S: f64 = 30.0;

// `f` run under [`REPAIRS_LOCK`], waited for up to `secs`; the lock let go by `flock -u` before the close (461 T14's reason: a child
// another thread forks holds a copy of the descriptor).
fn locked<T>(common: &Path, secs: f64, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let at = common.join(LANE_DIR).join(REPAIRS_LOCK);
    // each refusal names the repairs' file, as a write that failed did before the lock, and the lock
    let of = repairs_path(common);
    let lock = match l7r_base::tool::flock_within(&at, secs) {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            return Err(format!(
                "lane: {}: its lock {}: held past {secs} s",
                of.display(),
                at.display()
            ))
        }
        Err(e) => {
            return Err(format!(
                "lane: {}: its lock {}: {e}",
                of.display(),
                at.display()
            ))
        }
    };
    let out = f();
    let _ = l7r_base::tool::flock(&lock, "-u");
    out
}

// The repairs' path under the git common directory `common`.
#[must_use]
pub fn repairs_path(common: &Path) -> PathBuf {
    common.join(LANE_DIR).join(REPAIRS)
}

// One whole line appended to `file` of the lane's directory with one `write_all`, its newline included, so two writers never
// interleave inside a line.
fn line(common: &Path, file: &Path, text: &Value) -> Result<(), String> {
    std::fs::create_dir_all(common.join(LANE_DIR))
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(file)
        })
        .and_then(|mut f| f.write_all(format!("{text}\n").as_bytes()))
        .map_err(|e| format!("lane: {}: {e}", file.display()))
}

// One transition appended to the log: `utc` and `event`, then `fields`' own.
//
// # Errors
//
// An event data-model.md does not name, or the directory or file that cannot be written, as a line naming it.
pub fn append(common: &Path, now: &str, event: &str, fields: &Value) -> Result<(), String> {
    if !EVENTS.contains(&event) {
        return Err(format!(
            "lane: no event {event} (data-model.md's are {})",
            EVENTS.join(", ")
        ));
    }
    let mut out = Map::new();
    out.insert("utc".to_owned(), Value::from(now));
    out.insert("event".to_owned(), Value::from(event));
    for (k, v) in fields.as_object().into_iter().flatten() {
        out.insert(k.clone(), v.clone());
    }
    line(common, &path(common), &Value::Object(out))
}

// A repair entry to file (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub feature: String,
    pub tasks: Vec<String>,
    pub kind: String,
    pub ejected: Vec<String>,
    pub batch: String,
    pub why: String,
    pub units: Vec<String>,
    pub attempt: String,
}

// Every repair entry of the file, in the order filed.
#[must_use]
pub fn repairs(common: &Path) -> Vec<Value> {
    super::lines_of(&repairs_path(common))
}

// `e` filed at `now`: its id, a new one or the id of the same batch's entry for the same changes (the module's doc).
//
// # Errors
//
// The directory or the file that cannot be written, as a line naming it.
pub fn file(common: &Path, now: &str, e: &Entry) -> Result<String, String> {
    file_with(common, now, e, &[])
}

// [`file`], the line carrying `keys` after the entry's own (464 T51: an unmerged snapshot's `snapshot` and `main`, the two ends its
// closing reads); the filed-once rule is [`file`]'s.
//
// # Errors
//
// As [`file`]'s.
pub fn file_with(
    common: &Path,
    now: &str,
    e: &Entry,
    keys: &[(&str, &str)],
) -> Result<String, String> {
    locked(common, REPAIRS_LOCK_S, || {
        file_unlocked(common, now, e, keys)
    })
}

// [`file_with`] under [`REPAIRS_LOCK`].
fn file_unlocked(
    common: &Path,
    now: &str,
    e: &Entry,
    keys: &[(&str, &str)],
) -> Result<String, String> {
    let all = repairs(common);
    let mut wanted = e.ejected.clone();
    wanted.sort();
    let same = all.iter().find(|l| {
        let mut had: Vec<String> = l["ejected"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        had.sort();
        l["batch"] == e.batch.as_str() && had == wanted
    });
    if let Some(id) = same.and_then(|l| l["repair"].as_str()) {
        return Ok(id.to_owned());
    }
    let n = all
        .iter()
        .filter_map(|l| l["repair"].as_str()?.strip_prefix('r')?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    let id = format!("r{}", n + 1);
    let mut text = json!({
        "utc": now, "repair": id, "feature": e.feature, "tasks": e.tasks, "kind": e.kind, "ejected": e.ejected,
        "batch": e.batch, "why": e.why, "units": e.units, "attempt": e.attempt,
    });
    for (k, v) in keys {
        text[*k] = Value::from(*v);
    }
    line(common, &repairs_path(common), &text)?;
    Ok(id)
}

// THE ONE FIX-UP'S LATER REDS (468 T20, T30): entry `id`'s `units` amended in place with each of `units` it lacks, in order - the
// file written whole to a sibling and renamed over it, so a reader never meets half of it, every other line kept as it was (a torn
// one too). The units added; none where the entry holds them all or no entry has that id. WHY in place and not a second line of
// the same id: every reader takes an entry per line (`builder_queue::repairs::open`, the next id), so a second line would offer
// the fix-up twice. Under [`REPAIRS_LOCK`], which [`file`] takes too: the taking of main files entries beside the lane (lane-72's
// review f116).
//
// # Errors
//
// The file that cannot be read, written or renamed, as a line naming it.
pub fn amend(common: &Path, id: &str, units: &[String]) -> Result<Vec<String>, String> {
    locked(common, REPAIRS_LOCK_S, || amend_unlocked(common, id, units))
}

// GUARD_EDIT_OK: feature 489 T05 - a new operation, the repairs' file rewritten whole under its lock by the task move (plan D10(a))
// The repairs' file rewritten whole by `edit` (its text to the new text) under [`REPAIRS_LOCK`], renamed into place as [`amend`]
// writes it - `make task-move`'s rename of a closing feature's open entries (489 D10(a)). An absent file, or an edit that changes
// nothing, writes nothing.
//
// # Errors
//
// The lock held past its wait, or the file that cannot be read, written or renamed, as a line naming it.
pub fn edited(common: &Path, edit: &mut dyn FnMut(&str) -> String) -> Result<(), String> {
    locked(common, REPAIRS_LOCK_S, || {
        let file = repairs_path(common);
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("lane: {}: {e}", file.display())),
        };
        let out = edit(&text);
        if out == text {
            return Ok(());
        }
        let fresh = file.with_extension("jsonl.edit");
        // GUARD_EDIT_OK: 489 T05 - the new operation's write error said without a closure llvm-cov reads as unreached
        if let Err(e) = std::fs::write(&fresh, out).and_then(|()| std::fs::rename(&fresh, &file)) {
            return Err(format!("lane: {}: {e}", file.display()));
        }
        Ok(())
    })
}

// [`amend`] under [`REPAIRS_LOCK`].
fn amend_unlocked(common: &Path, id: &str, units: &[String]) -> Result<Vec<String>, String> {
    let file = repairs_path(common);
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("lane: {}: {e}", file.display())),
    };
    let mut added: Vec<String> = Vec::new();
    let mut out = String::with_capacity(text.len() + 64);
    for raw in text.lines() {
        let mut v = serde_json::from_str::<Value>(raw).unwrap_or(Value::Null);
        if added.is_empty() && v["repair"] == id {
            let had: Vec<String> = v["units"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            for u in units {
                if !had.contains(u) && !added.contains(u) {
                    added.push(u.clone());
                }
            }
            if !added.is_empty() {
                let all: Vec<String> = had.into_iter().chain(added.iter().cloned()).collect();
                v["units"] = json!(all);
                out.push_str(&v.to_string());
                out.push('\n');
                continue;
            }
        }
        out.push_str(raw);
        out.push('\n');
    }
    if added.is_empty() {
        return Ok(added);
    }
    let fresh = file.with_extension("jsonl.amend");
    std::fs::write(&fresh, out)
        .and_then(|()| std::fs::rename(&fresh, &file))
        .map_err(|e| format!("lane: {}: {e}", file.display()))?;
    Ok(added)
}

#[cfg(test)]
mod tests;
