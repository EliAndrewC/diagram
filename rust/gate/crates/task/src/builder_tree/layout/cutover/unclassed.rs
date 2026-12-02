//! THE UNCLASSED ENTRIES' GROUND (463 T130; lane-92's tier review, f147): [`ENTRIES`](super::ENTRIES) is migration.md's
//! inventory of 2026-12-01, fixed, so an entry of the clone's git directory made since then (on 2026-12-02: `l7r-spec-cycle/`,
//! `l7r-static-failed/`, `l7r-filing/`) would be left with the clone without a word. The cutover refuses while any entry of the
//! clone's git directory is in no class of the inventory and was written since it ([`INVENTORY`]), naming each, until it is classed
//! here or in `ENTRIES` (a landing) or taken out of the git directory.
//!
//! THE ROUTE, the algorithmically easier of T130's two (the record is silent on which): a ground, not step 1's two-day and
//! named-by-code rule re-run at the cutover. Every entry standing at the inventory was classed by that rule then, so an entry no class
//! names and unwritten since (its newest file's mtime, or its own, at or before [`INVENTORY`]) is the inventory's dead and left; only
//! what was made or written since asks a class, and a class asks the session's judgment (moved, merged or left), which no rule here
//! can supply - the code grep would say live but not how it is carried. ITS COST: an entry the inventory missed and unwritten since is
//! left unnamed (`stray-l7r-guard-permits.jsonl`, 2026-11-21, read by nothing: dead by step 1's rule too), and a new entry costs a
//! landing at the paused cutover - this task classes the three found on 2026-12-02 so the run-up meets none of them.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use l7r_shared::builder_pool;
use l7r_shared::layout::PARKED_PENDING;

use super::super::Ground;
use super::{entries, MOVED, PRE};

/// migration.md's inventory's instant, 2026-12-01T15:10Z ("observed 2026-12-01 about 15:10Z", its method `ls` of each entry).
pub(crate) const INVENTORY: u64 = 1_796_137_800;
/// [`INVENTORY`] as the ground says it.
const INVENTORY_SAID: &str = "2026-12-01T15:10Z";

/// GIT'S OWN (the inventory's first bucket, stays): the fourteen it lists, and the transient ones a git command in flight writes.
const GIT_OWN: &[&str] = &[
    "COMMIT_EDITMSG",
    "FETCH_HEAD",
    "HEAD",
    "ORIG_HEAD",
    "config",
    "description",
    "hooks",
    "index",
    "info",
    "logs",
    "objects",
    "packed-refs",
    "refs",
    "worktrees",
    "AUTO_MERGE",
    "MERGE_HEAD",
    "MERGE_MODE",
    "MERGE_MSG",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "REBASE_HEAD",
    "rebase-apply",
    "rebase-merge",
    "sequencer",
    "branches",
    "gc.log",
    "shallow",
];

/// LEFT WITH THE CLONE by name: the pool's registry (place 2, rewritten, never moved), the cache (its settled ledger costs, a
/// record, merged into the checkout's by `cutover.rs`'s `settle_in`: the round arbiter, ask:463-t144-land-ledger), the credential (the carry list's),
/// the parked-pending marker the move itself writes, and `l7r-filing/` - classed by 463 T130: `task_add/in_flight.rs`'s marks of a
/// filing in flight, each made by its filing and gone at its end, as a lock is (none stands once the drain is done).
const LEFT: &[&str] = &[
    builder_pool::FILE,
    "l7r-cache",
    "github-credentials",
    PARKED_PENDING,
    "l7r-filing",
];

/// LEFT by form: a lock or pid (its writer makes it anew), the move's own renamed copies, and a `.log` no entry names - the
/// inventory's dead bucket by form, "183 logs ... each of a dated session run" (`t<n>-land.log`, `verify-gate-<epoch>.log`): the
/// first run of this ground on the clone, 2026-12-02, named one such, `t102-done.log`, and a session writes them daily. Its cost: a
/// new `.log` some code reads is left unnamed; every `.log` code names today is in `ENTRIES`, which is asked first.
const LEFT_SUFFIXES: &[&str] = &[".lock", ".pid", ".log", MOVED, PRE];

/// Whether a class of the inventory, or one given since, names `name`.
fn classed(name: &str) -> bool {
    GIT_OWN.contains(&name)
        || LEFT.contains(&name)
        || LEFT_SUFFIXES.iter().any(|s| name.ends_with(s))
        || entries().iter().any(|(e, _)| *e == name)
}

/// The newest mtime of `path` and everything under it (symlinks not followed); None where any of it cannot be read.
fn newest(path: &Path) -> Option<SystemTime> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    let mut at = meta.modified().ok()?;
    if meta.is_dir() {
        for e in std::fs::read_dir(path).ok()? {
            at = at.max(newest(&e.ok()?.path())?);
        }
    }
    Some(at)
}

/// The entries of `common` no class names and written since the inventory (or unreadable), sorted, a directory's with its `/`.
pub(crate) fn unclassed(common: &Path) -> Vec<String> {
    let line = UNIX_EPOCH + Duration::from_secs(INVENTORY);
    let mut out: Vec<String> = std::fs::read_dir(common)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let since = newest(&e.path()).is_none_or(|t| t > line);
            (!classed(&name) && since).then(|| {
                if e.path().is_dir() {
                    format!("{name}/")
                } else {
                    name
                }
            })
        })
        .collect();
    out.sort();
    out
}

/// THE GROUND: every entry of the clone's git directory `common` classed, or the inventory's dead.
pub(crate) fn ground(common: &Path) -> Ground {
    let names = unclassed(common);
    if names.is_empty() {
        return Ground::ok(format!(
            "every entry of the clone's git directory written since migration.md's inventory ({INVENTORY_SAID}) is in a class of it"
        ));
    }
    Ground::not(
        format!(
            "{} entr{} of the clone's git directory {} in no class of migration.md's inventory and written since it ({INVENTORY_SAID}): {}",
            names.len(),
            if names.len() == 1 { "y" } else { "ies" },
            common.display(),
            names.join(", ")
        ),
        "class each in cutover.rs's ENTRIES (moved in or merged) or unclassed.rs's LEFT (stays with the clone) and land it, or take it out of the git directory (463 T130)".to_owned(),
    )
}
