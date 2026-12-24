// What each hand-in was built on. A hand-in's `built_on` names every commit its tree's base held that `origin/main` lacked, a thousand and
// more while validation is off. Two readers ask it: the correctness tier's waits (`lane_tier/src/snapshot/waits.rs`) and the batch step
// (`lane_snapshot/src/run.rs` and `run/form.rs`). It stands in the `done` line, where every one of the log's many readers reads it from
// disk: 31 of the log's 35 MB (2026-12-24).
//
// Both forms are read: the list in the `done` line, and one in a file of its own beside the log ([`POOL_BUILT`]). Every writer still
// writes the first. WHY the readers come first: a runner takes a new build only before its next batch while builders take it at once, and a
// runner that knows the first form alone would read a line of the second as built on nothing, and promote a dependent of an ejected change.
//
// A line of that file is the `done` line's `event`, `handed_in`, `commit` and `built_on`, so [`tail`](super::tail) keeps it as it keeps the
// log, each commit's text once.

use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::tail::{self, Rows};
use l7r_base::names::POOL_BUILT;

// The lists set apart under `common`, as [`tail::rows`] reads them.
#[must_use]
pub fn rows(common: &Path) -> Arc<Rows> {
    tail::rows(&common.join(POOL_BUILT))
}

// The commits that the hand-in `change` names its base held: its `done` line's own list in the pool's log `pool`, else the one set apart in
// `apart` ([`rows`]); none where neither names any.
#[must_use]
pub fn built_on<'a>(pool: &'a Rows, apart: &'a Rows, change: &str) -> Vec<&'a str> {
    let hand_in = |l: &Value| {
        l["event"] == "done"
            && l["handed_in"] == true
            && l["commit"]
                .as_str()
                .is_some_and(|c| super::names(change, c))
    };
    let of = |rows: &'a Rows| {
        let row = rows.iter().position(hand_in);
        row.map(|i| rows.built_on(i)).unwrap_or_default()
    };
    let own = of(pool);
    if own.is_empty() {
        of(apart)
    } else {
        own
    }
}

#[cfg(test)]
mod tests;
