// The lane's two writers, where every crate reaches them: the log's ([`append`], `karo-lane/lane.jsonl`) and the repair entries' ([`file`],
// `karo-lane/repairs.jsonl`), both in the git common directory. They stand here and not in the lane's crates because the taking of main
// (`rust/gate/crates/land_carry/src/take_main.rs`) writes a `take-main` line and files an `integrate` entry, and the lane's runner runs
// that taking, so the crate of the taking cannot build on the lane's. A second writer of either file's form would be a copy to keep in step
// by hand.
//
// A repair entry's line holds `utc`, `repair` (`r<n>`, n one past the file's highest), `feature` (the spec directory's name,
// `461-landing-lane`), `tasks`, `kind`, `ejected` (always a list), `batch`, `why`, `units` and `attempt`. An entry is filed once: one of
// the same batch and the same `ejected` set is not written again, and its id is returned, so that a runner killed between the entry and its
// `eject` lines files no second repair when the batch is resumed.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use karo_text::names::LANE_DIR;
use karo_text::names::LANE_LOG;

// The lane log's events, the only ones [`append`] writes, many with the main fields of their line. The files named are under
// `rust/gate/crates/`. The correctness tier is the run over a frozen tip of `staging` that moves `develop`.
pub const EVENTS: &[&str] = &[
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
    // that change said its deletion was safe (`land_carry/src/eject_revert.rs`): `batch`, `change`, `feature`, `tasks`, `why`, and `said`,
    // the reason it gave; one beside its `eject` line
    "deletion-red",
    "landed",
    "owed",
    "hold",
    "release",
    // a setting of the switch record changed: `knob`, `from`, `to`, `why`, `who`
    "knob",
    // `staging` took main: `main`, `to`; or could not: `main`, `conflict` (the files), `repair`
    "take-main",
    // the correctness tier froze `staging`'s tip: `tier`, `id`, `snapshot`, `develop`, `changes`
    "snapshot",
    // the correctness tier moved `develop` to a snapshot it ran green: `tier`, `id`, `snapshot`, `from`, `minutes`
    "moved",
    // a change ejected by a revert commit: `branch`, `reverted`, `to`, `snapshot`, `with`. It is written before the change's `eject` line
    // and names the change under `reverted`, never `change`, so that the `eject` stays the last line naming it
    "revert",
    // a backup push of `staging` or `develop` tried: `branch`, `commit`, `ok`, `seconds`; a failure's `last`
    "backup-push",
    // the batch step put off by another holder of the lane's tree's lock: `holder`, once a holding, not once a poll
    "tree-held",
    // a refusal before the push that the lane answers itself, the same set run again: for the ledger's row, once, on `origin/main` taken
    // anew (`n`, `why` `ledger`, `line`, `attempt`); for a gate that the tree's gate lock refused, once its live holder is waited out (`n`,
    // `why` `gate`, `pid` of the holder, `line`, `attempt`); or for a gate that the build cache's disk floor refused, once free trees are
    // dropped (`why` `floor`, `lane_batch/src/run/disk_floor.rs`)
    "again",
    // the gate run beside an owed tier review or fix-up check: `n`, `head` (the candidate gated), `done` (its exit), `t0`, `t1`, `minutes`,
    // `attempt`; or `n` and `dropped` true, read neither green nor red (the check stopped the runner)
    "beside",
    // the runner waited out a live gate in the lane's tree before bringing it, one whose runner was killed and whose child ran on: `batch`,
    // `pid`, `tree`; once a wait
    "gate-wait",
    // a live runner's step took an open batch the session held, its tier review's or fix-up check's reply recorded or its fix-up's commit
    // arrived: `batch`, `why` (`review` or `fixup`); the batch reads `gating` from here, no longer awaiting the session
    "taken",
    // the correctness tier ran a crate of a snapshot's red test units again on `develop` alone, before any change is ejected or bisected
    // for: `tier`, `id`, `develop`, `crate`, `code`, `minutes`, `attempt`. A unit red there too is develop's own: it is owed as the one
    // `develop` repair, and no change is ejected for it
    "probe",
    // a move of `develop` over a `[blocking]` task's hand-in fast-forwarded main to it, or could not: `tier`, `id`, `develop`, `main`,
    // `tasks`, `pushed`; `mirror` (and `mirror_why`) where it pushed, `why` where it did not
    "direct",
    // a snapshot batch's spec or archive row that `staging` had fixed, its files taken onto the candidate: `batch`, `staging`, `paths`,
    // `commit`
    "spec-taken",
    // a snapshot batch's red check run again alone over its crates on `staging`'s tip before a repair or eject is owed for it: `batch`,
    // `n`, `snapshot`, `frozen`, `staging`, `units`, `step`, `crates`, `code`, `attempt`; at `code` 0 the repair is dropped. Or, with `tier`,
    // a repair's red tests run on that tip by the correctness tier before its builder is started (`lane_tier/src/snapshot/red/tip.rs`):
    // `id`, `snapshot`, `repair`, `staging`, `checks`, `code`, `minutes`, `attempt`; at `code` 0 the repair is answered moot
    "recheck",
    // a snapshot batch's first pass refused on rows naming no change but naming files: `batch`, `n`, `frozen`, `rows`, `files`, `owners`,
    // `checks` (those refusing), `attempt`. The batch ends, and no batch forms again on `frozen`, nor on a later tip of `develop` that
    // still refuses those checks (a `develop-wait` line of the ended batch)
    "unowned",
    // a fix-up the lane ended superseded, folded into the next one it asked (`lane_batch/src/run/fixup/fold.rs`): `repair`, `batch` (the
    // superseded one's), `into`, `into_batch`, `units` (added), `commit` (where it was handed in), `parked`
    "folded",
    // the lane's lint head start for a fix-up it asked (`lane_batch/src/run/fixup/head.rs`): `repair`, `batch`, `commit` (kept at
    // `refs/karo/fixup-lint/<batch>`), `base`, `crates` (those `make lint-fix` ran over), `failed`, `left` (past its cap)
    "linted",
    // a run of the develop branch layout's migration that wrote: `verb` (`move`, `restore`), `step`, `checkout`, and what it made or
    // removed (`made`, `left`, `failed`; `removed`)
    "layout",
    // a routine move the runner made itself in place of waking the session (`lane_dispatch/src/moves.rs`): `move` (`moot`), then its own
    // fields; for `moot`, `repair`, `batch`, `carried` (each commit's evidence), `said`
    "move",
    // a hand-in the correctness tier holds short of its snapshot (`lane_tier/src/snapshot/waits.rs`): `change`, `on` (the ejected change
    // its base held), `revert`, `repair`, `cut` (the commit the snapshot stops at). Or, with no `tier`, one that a batch was cut short of
    // because a change it is built on cannot be carried (`lane_snapshot/src/run/form.rs`): `change`, `on`, `state`, `repair`
    "waits",
    // a killed correctness tier's runner seen by the lane's runner (`lane_runner/src/runner/check/revive.rs`): `tier`, `killed` (its pid),
    // `outcome` (`restarted`, `held` past the memory line, `failed`), `why`; `pid` the new one; `used`, `max`, `from`, `line`
    "restart",
    // a snapshot batch ended on stopping findings that its spent fix-up left and no ejection takes out
    // (`lane_snapshot/src/run/snapshot/spent.rs`): `batch`, `snapshot`, `repair`; no snapshot batch forms until that repair is on `develop`
    "spent",
    // a snapshot batch's first pass held changes on an ordering row alone, a tick refused while the round arbiter's tooling fix is open
    // (`lane_snapshot/src/run/snapshot/out.rs`): `batch`, `held`, `built_on` (those whose pick stopped without them), `candidate` (the
    // batch's new tip, on `origin/main`), `at`; the rest run in the same batch
    "held-out",
    // a runner's ask of its tree's tools build begun (`lane_batch/src/built.rs`, `tool_moved_said`): `pid`, and `tier` for the correctness
    // tier's. The status line says that the tools are being rebuilt until its `rebuilt`, `start` or `stop` line
    "rebuild",
    // that build ended: `pid`, `tier` as above, `seconds`, `moved` (the runner goes on as the new build), `ok`
    "rebuilt",
    // a process under a runner waiting on a lock file past two minutes (`lane_batch/src/lock_wait.rs`): `pid` (the runner's), `tier` as
    // above, `lock`, `holder` (its pid; null where none was found), `who` (its command line), `seconds`
    "lock-wait",
    // that wait over: `pid`, `tier`, `lock`, `seconds` in all
    "lock-waited",
    // one change of an open snapshot batch asked ejected on the round arbiter's ruling (`lane_batch/src/eject_ask.rs`, `make lane-eject`):
    // `batch`, `change`, `reason`, `ruling`, `units`; the runner holds it out of the candidate before its next run, nothing reverted
    "eject-asked",
    // the first pass's rows asked again over a snapshot batch's candidate once a refusal's changes were ejected or held out
    // (`lane_snapshot/src/run/snapshot/rows_again.rs`): `batch`, `n` (the refused attempt), `set`, `red`, `minutes`, `attempt`
    "rows-again",
    // a move of `develop` that promoted a hand-in owning a task id (`lane_tier/src/snapshot/promoted.rs`): `id`, `develop` (the tip it
    // stands at). It ticks nothing: a box is ticked inside the hand-in that carries its work
    "promoted",
    // a check of the correctness tier made again at once because the external drive went away under it (`lane_tier/src/snapshot.rs`,
    // `run_command`): `tree`, `target`, `t0` and `t1` (the dead run's span, whose reds are no snapshot's), `why`, `attempt`
    "drive-lost",
    // the batch step declined to form a batch with hand-ins waiting (`lane_batch/src/run/declines.rs`): `why`, `at` (the runner's clock),
    // once a state; `cleared` true and `at` where a standing state ends with no batch formed
    "declines",
    // a snapshot batch's first pass refused on rows naming no change and no file of it, waiting on `develop`
    // (`lane_batch/src/run/unowned/develop.rs`): `batch`, `n`, `frozen`, `rows`, `state` (`pending`, `refused`, `rebuilt`, `answered`),
    // `attempt`; `develop` (the tip re-checked) on each re-check. No attempt of the batch runs while it stands. After an `unowned` end it
    // says whether `develop` (the tip asked) still refuses that batch's `checks`: `refused` or `answered`
    "develop-wait",
    // those rows' checks passed on `develop`'s tip: `batch`, `frozen`, `develop`, `rows`, `attempt`; the batch ends and the next step forms
    // it on `develop`'s tip, once. Or, with `past` true, `develop` had only moved past the batch's snapshot, and its rows were not asked
    // there (`lane_batch/src/run/unowned/past.rs`)
    "reformed",
    // a snapshot batch's first pass refused on rows naming no change of it, a row beside naming one, `develop` not yet past its snapshot
    // (`lane_batch/src/run/unowned/past.rs`): `batch`, `n`, `frozen`, `rows`, `attempt`. A resume that finds `develop` moved past the
    // snapshot since ends the batch, its snapshot never run again
    "stale-stop",
    // a correctness tier snapshot run green and held for its tier review, where the knob `review-tier` is `staged-to-develop`
    // (`lane_tier/src/snapshot/review.rs`): `id`, `snapshot`, `why` (`review`); `develop` moves once the review is green
    "review-held",
    // that hold ended without a move of `develop`: `id`, `snapshot`, and `ejected` (the changes that a red review's findings named), or
    // `spent` and `repair` (a finding no ejection takes out, filed as one repair), or `kept` (the review was done, but the green does not
    // merge with the filings `develop` took)
    "review-released",
    // a correctness tier green that does not merge with the filings `develop` took meanwhile (`lane_tier/src/snapshot/kept.rs`): `id`,
    // `snapshot`, `stands`, `why`; the promotion is tried again on the same run once `develop` moves
    "kept",
    // a stalled taking's repair, which the lane had said no builder held, found held by one (`lane_snapshot/src/run/snapshot/stalled.rs`):
    // `repair`; found with no holder again, it is said again
    "stalled-held",
    // the correctness tier carried past a commit on the round arbiter's ruling (`lane_tier/src/tier_carry.rs`, `make tier-carry`):
    // `change`, `reason`, `ruling`; a snapshot that a waiting hand-in would cut at or before it runs whole
    "carried-past",
    // a fix put from `staging` onto `develop` at once (`lane_tier/src/develop_fix.rs`, `make develop-fix`): `change`, `from`, `to`,
    // `staging`, `batches` (the snapshots its fault turned red), `crates`, `reason`, `skipped` (the broken check left out), `minutes`,
    // `attempt`
    "develop-fix",
    // that check, which promotion runs on the fix once it works again (`lane_tier/src/snapshot/skipped.rs`): `state` (`owed`, then `green`,
    // `out` where a red took the fix off `develop`, or `stands` where it could not), `check`, `change`, `from`, `to`
    "skipped-check",
    // a runner's supervisor gave up restarting it past `restart-max` restarts within `restart-window-s`
    // (`lane_runner/src/runner/supervise.rs`): `supervisor` (`lane`, `check`), `tier` for the correctness tier's, `died` (the pid),
    // `restarts` (their times), `why`, `line`. The lane's wait owes it once; its `restart` lines carry `supervisor`, `died`, `why`, `n`,
    // `outcome`
    "gave-up",
    // the lane's runner parked its batch in flight for a wind-down (`lane_batch/src/run/park.rs`): `batch` (where one is open), `before`
    // (what it parked before: `a gate attempt`), `why` (`lane_hold::winding`'s words); the batch stays open
    "park",
    // a snapshot batch red in no unit ended with one repair on the whole candidate, not bisected (`lane_snapshot/src/run/snapshot/red.rs`,
    // `whole`): `batch`, `snapshot`, `repair`; no snapshot batch forms until that repair is on develop
    "whole",
    // a hook suite's red that the correctness tier's record placed on a change, but red on the prefix before it too, that suite run by name
    // (`lane_tier/src/snapshot/red.rs`, `charge`): `id`, `snapshot`, `change`, `units`, `k` (the prefix's length), `attempt`. The change is
    // not ejected for those units, which are bisected for, or owed as develop's red where `develop` shows them
    "spared",
    // a failing test that the correctness tier's record placed on several changes, its crate run again at one of them
    // (`lane_tier/src/snapshot/red/contested.rs`): `id`, `snapshot`, `change`, `k`, `crate`, `units`, `code`, `red`, `minutes`, `attempt`
    "contested",
    // a correctness tier snapshot's red checks run once more after its bisection met a prefix red on another case of the snapshot's hook
    // suite (`lane_tier/src/snapshot/red/stray.rs`): `id`, `snapshot`, `k`, `suite`, `first`, `prefix` (the two runs' cases), `red`,
    // `reproduced`, `why`, `minutes`, `attempt`. The snapshot is held, with one `owed` line `stray`; else it ended as a green one
    "rerun",
    // a test that failed in the correctness tier and was run again at once, alone (`lane_tier/src/snapshot/again.rs`): `id`, `crate`,
    // `test`, `passed`, `cases` (its reruns in the batch), `at` (the tier's clock), and where it passed `task`, the one it was filed as or
    // into, null where the filing failed, and `first`, whether that task went to the front of the queue
    "test-again",
    // a filing of the correctness tier's that failed again, its `owed` line said within the day (`lane_tier/src/snapshot/look.rs`): `why`, `at`
    "unfiled",
    // a check of seconds that failed on a snapshot of the correctness tier, told before anything compiles
    // (`lane_tier/src/snapshot/early.rs`): `id`, `snapshot`, `check`, `code`, `minutes` (since the snapshot was taken up), `attempt`
    "failed",
    // `develop` asked that check at once: `id`, `snapshot`, `develop`, `check`, `code`, `same` (whether every finding of the snapshot's
    // stands there too), `minutes`, `attempt`. A test that
    // failed twice has both rows too, while its run goes on (`snapshot/asked.rs`), with `crate` and `tests` for `check`; the answer's
    // `passed`, `failed` and `lacking` are lists of tests, `after` the minutes since the failure, `why` a second tree not brought
    "asked-develop",
    // such tests that `develop` passed, run once more on the snapshot: `id`, `snapshot`, `crate`, `tests`, `code`, `passed`, `failed`,
    // `minutes`, `attempt`
    "asked-again",
    // those that passed then, charged to nobody: `id`, `snapshot`, `tests`, `red` (the checks still red), `promotes`
    "cleared",
    // the second tree's first build, or why it stopped: `crates`, `minutes`, `kib`, `attempt`; `why`
    "develop-built",
    // what a killed runner's check left running, ended by the correctness tier's next runner before it moves the tree
    // (`lane_tier/src/snapshot/leftover.rs`): `target`, `tree`, `pids`
    "leftover",
    // a check of that tier that another live run's lock refused, asked again once that run has ended: `target`, `pid` (the run's), `attempt`
    "check-refused",
    // the units a red snapshot of promotion was red in, and the changes it held (`snapshot/red/shut_in.rs`)
    "red-units",
    // a finding of the watchdog's that waited to be filed, settled by a closed task filed for it by hand since it was first kept
    // (`lane_tier/src/snapshot/watched.rs`): `key`, `task`, `at`
    "watch-settled",
];

// The repairs' file, in the lane's directory.
pub const REPAIRS: &str = "repairs.jsonl";

// The log's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(LANE_DIR).join(LANE_LOG)
}

// The repairs' lock, in the lane's directory, held by `flock` around each read-and-write of [`REPAIRS`]: [`file_with`]'s read for the next
// id and its append, [`amend`]'s and [`edited`]'s read and rename. The lane is not the file's one writer, since the taking of main files an
// `integrate` entry through [`file`] from a process of its own (`land --take-main`); without the lock, an entry appended between another
// writer's read and its rename would be lost.
pub const REPAIRS_LOCK: &str = "repairs.lock";

// How long a writer waits for [`REPAIRS_LOCK`] before refusing, in seconds. GUESS: a knob, far past one read and write of the file.
const REPAIRS_LOCK_S: f64 = 30.0;

// Runs `f` under [`REPAIRS_LOCK`], waited for up to `secs`. The lock is let go by `flock -u` before the close, since a child that another
// thread forks holds a copy of the descriptor, and the close alone would leave the lock with it.
fn locked<T>(common: &Path, secs: f64, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let at = common.join(LANE_DIR).join(REPAIRS_LOCK);
    // each refusal names the repairs' file, as a failed write does, and the lock
    let of = repairs_path(common);
    let lock = match karo_os::tool::flock_within(&at, secs) {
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
    let _ = karo_os::tool::flock(&lock, "-u");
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
// An event that is none of [`EVENTS`], or the directory or file that cannot be written, as a line naming it.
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

// A repair entry to file, as the file's opening comment describes it.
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

// `e` filed at `now`: its id, a new one or that of the same batch's entry for the same changes.
//
// # Errors
//
// The directory or the file that cannot be written, as a line naming it.
pub fn file(common: &Path, now: &str, e: &Entry) -> Result<String, String> {
    file_with(common, now, e, &[])
}

// [`file`], the line carrying `keys` after the entry's own (an unmerged snapshot's `snapshot` and `main`, which its closing reads); an
// entry is filed once, as [`file`]'s is.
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

// The later reds of a fix-up already filed: entry `id`'s `units` amended in place with each of `units` it lacks, in order. Returns the
// units added; none where the entry holds them all or no entry has that id. The file is written whole to a sibling and renamed over it, so
// that a reader never meets half of it, and every other line is kept as it was (a torn one too). It is amended in place, and no second line
// of the same id is appended, because every reader takes one entry a line (`builder_queue::repairs::open`, the next id), so a second line
// would offer the fix-up twice.
//
// # Errors
//
// The file that cannot be read, written or renamed, as a line naming it.
pub fn amend(common: &Path, id: &str, units: &[String]) -> Result<Vec<String>, String> {
    locked(common, REPAIRS_LOCK_S, || amend_unlocked(common, id, units))
}

// The repairs' file rewritten whole by `edit` (its text to the new text) under [`REPAIRS_LOCK`] and renamed into place as [`amend`] writes
// it, for `make task-move`'s rename of a closing feature's open entries. An absent file, or an edit that changes nothing, writes nothing.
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
        // said without a closure, which the coverage run would read as unreached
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
