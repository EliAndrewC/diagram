// What each hand-in was built on. A hand-in's `done` line names the commit its tree's base stood at ([`bases`]), and what that base held is
// asked of git. Its readers are the correctness tier's
// waits and cures (`lane_tier/src/snapshot/later.rs`, `red/cures.rs`) and the batch step (`lane_snapshot/src/run.rs`, `run/form.rs`).
//
// Two older forms are read too, a list of the commits the base held that `origin/main` lacked: `built_on` in the `done` line, and in a file
// of its own beside the log ([`POOL_BUILT`]), whose lines are the `done` line's `event`, `handed_in`, `commit` and `built_on`. No writer
// makes either: such a list grew to 80 KB a hand-in while main stood still, and was 89% of the log (2026-12-24).
//
// The readers of the base's commit landed before its writer. WHY: a runner takes a new build only before its next batch while builders take
// it at once, and a runner that knows the lists alone reads such a line as built on nothing, and could promote a dependent of an ejected
// change.

use std::path::Path;
use std::sync::Arc;

use super::tail::{self, Rows};
use karo_text::names::POOL_BUILT;

pub mod bases;
use bases::Bases;

// The lists set apart under `common`, as [`tail::rows`] reads them.
#[must_use]
pub fn rows(common: &Path) -> Arc<Rows> {
    tail::rows(&common.join(POOL_BUILT))
}

// The commits that the hand-in `change` names its base held: its `done` line's own list in the pool's log `pool`, else the one set apart in
// `apart` ([`rows`]), else those of the commits asked about that the base its line names holds (`bases`); none where it names none of them.
#[must_use]
pub fn built_on<'a>(
    pool: &'a Rows,
    apart: &'a Rows,
    bases: &Bases<'a>,
    change: &str,
) -> Vec<&'a str> {
    let of = |rows: &'a Rows| row_of(rows, change).map(|i| rows.built_on(i));
    [of(pool), of(apart)]
        .into_iter()
        .flatten()
        .find(|list| !list.is_empty())
        .unwrap_or_else(|| bases.of(pool, change))
}

// The row of `rows` that is the hand-in `change`'s.
fn row_of(rows: &Rows, change: &str) -> Option<usize> {
    rows.iter().position(|l| {
        l["event"] == "done"
            && l["handed_in"] == true
            && l["commit"]
                .as_str()
                .is_some_and(|c| super::names(change, c))
    })
}

#[cfg(test)]
mod tests;
