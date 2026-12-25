// What each hand-in was built on, in a file of its own beside the pool's log ([`POOL_BUILT`]). A hand-in's `built_on` names every commit
// its tree's base held that `origin/main` lacked, a thousand and more while validation is off. Its readers are the correctness tier's
// waits and cures (`lane_tier/src/snapshot/later.rs`, `red/cures.rs`) and the batch step (`lane_snapshot/src/run.rs`, `run/form.rs`). While it stood in the
// `done` line, every one of the log's many readers read it from disk: 31 of the log's 35 MB (2026-12-24).
//
// A line of the file is the `done` line's `event`, `handed_in`, `commit` and `built_on`, so [`tail`](super::tail) keeps it as it keeps the
// log, each commit's text once. It is written before the `done` line, so a reader that sees a hand-in finds its list; where it cannot be
// written, the list stays in the `done` line. An older `done` line carries its own, which is read first.
//
// A `done` line may name the commit its base stood at in place of any list ([`bases`]): what the base held is then asked of git.
//
// The readers of both forms landed before this writer. WHY: a runner takes a new build only before its next batch while builders take it at
// once, and a runner that knows the older form alone reads a line of this one as built on nothing, and could promote a dependent of an
// ejected change.

use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};

use super::tail::{self, Rows};
use l7r_base::names::POOL_BUILT;

pub mod bases;
use bases::Bases;

// The field of a hand-in's list.
const FIELD: &str = "built_on";

// The line `line` of the pool's log under `common` as the log takes it: a `done` line's list written to [`POOL_BUILT`] and taken out of it.
// Any other line, and one whose list could not be written, as it is.
#[must_use]
pub fn set_apart(common: &Path, mut line: Value) -> Value {
    if line["event"] != "done" || !line[FIELD].is_array() {
        return line;
    }
    let own = json!({"event": "done", "handed_in": line["handed_in"], "commit": line["commit"], FIELD: line[FIELD]});
    let kept = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(common.join(POOL_BUILT))
        .and_then(|mut f| f.write_all(format!("{own}\n").as_bytes()));
    if let (Ok(()), Some(o)) = (kept, line.as_object_mut()) {
        o.shift_remove(FIELD);
    }
    line
}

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
