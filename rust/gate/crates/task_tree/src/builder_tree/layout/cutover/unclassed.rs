// The cutover is refused while the clone's git directory holds an entry nobody has decided about. [`ENTRIES`](super::ENTRIES) is
// the fixed inventory of `specs/463-develop-branch-layout/migration.md`, so an entry made after it was taken would be left behind
// with the clone without a word. Each entry that is in no class of the inventory and was written since ([`INVENTORY`]) is named,
// until it is classed here or in `ENTRIES`, or taken out of the git directory.
//
// How an entry is carried (moved, merged or left) is a judgment, which no rule here can make; so this only asks for a class. An
// entry in no class whose newest file is no later than the inventory was judged dead when that was taken, and is left. The cost
// is that an entry the inventory itself overlooked is left unnamed if nothing has written it since.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use l7r_base::builder_pool;
use l7r_base::layout::PARKED_PENDING;

use super::super::Ground;
use super::{entries, MOVED, PRE};

// When migration.md's inventory was taken, in Unix seconds.
pub(crate) const INVENTORY: u64 = 1_796_137_800;
// [`INVENTORY`] as the ground says it.
const INVENTORY_SAID: &str = "2026-12-01T15:10Z";

// Git's own entries, which stay: the fourteen the inventory lists, and others that git may write there, most of them only while a
// command is in flight.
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

// What stays with the clone, by name: the pool's registry, since the checkout has its own, into which the move writes the
// reserved holders; the cache, whose settled ledger costs alone are a record and are merged into the checkout's by `cutover.rs`'s
// `settle_in`; the credential; the parked-pending marker the move itself writes; and `l7r-filing`, the marks of filings in
// flight, each gone when its filing ends, as a lock is.
const LEFT: &[&str] = &[
    builder_pool::FILE,
    "l7r-cache",
    "github-credentials",
    PARKED_PENDING,
    "l7r-filing",
];

// What stays with the clone, by form: a lock or pid, which its writer makes anew; the move's own renamed copies; and a `.log`,
// since sessions write dated logs there every day and nothing reads them. A `.log` that code does read must be in `ENTRIES`: one
// missing there would be left behind unnamed.
const LEFT_SUFFIXES: &[&str] = &[".lock", ".pid", ".log", MOVED, PRE];

// Whether a class of the inventory, or one given since, names `name`.
fn classed(name: &str) -> bool {
    GIT_OWN.contains(&name)
        || LEFT.contains(&name)
        || LEFT_SUFFIXES.iter().any(|s| name.ends_with(s))
        || entries().iter().any(|(e, _)| *e == name)
}

// The newest mtime of `path` and everything under it (symlinks not followed); None where any of it cannot be read.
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

// The entries of `common` no class names and written since the inventory (or unreadable), sorted, a directory's with its `/`.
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

// The cutover's precondition: every entry of the clone's git directory `common` is classed, or was already dead at the inventory.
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
