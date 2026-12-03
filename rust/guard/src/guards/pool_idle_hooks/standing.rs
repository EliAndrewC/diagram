//! THE STANDING ESCAPE (468 T107; the GM 2026-12-03: "make each say a thing once until it changes ... block only when a decision is
//! new"): a `POOL_IDLE_OK` escape that passed, or a `SCHED_OK` that left nothing to hand out, keeps the free trees (each with the
//! time it was freed, the pool's `since`) and the policy's pick in the session's said-once record (`shared::once`), and a later stop
//! of the session over no tree freed since and the same pick is not held again. WHY: measured over the coordinator's transcript,
//! 2026-12-02 12:35Z to 2026-12-03 05:20Z, 70 tree-idle blocks (67,135 bytes), each a whole turn of a 400k+ token context, nearly all
//! answered within seconds by the same `POOL_IDLE_OK: the GM's structural-first plan` line the stop before had given. The GM's
//! standing intent holds: a tree freed since (a new `since`) or a changed pick is a new decision, and holds the stop in full; a tree
//! TAKEN since frees nothing, so it holds nothing; a compaction forgets the record (`once::forget`), so the block is said again.
// GUARD_EDIT_OK: feature 468 T107 - adding an operation, the pool-idle Stop's standing escape

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::shared::builder_queue::{self, Idle, Verdict};
use crate::shared::once;

/// The record's key.
const KEY: &str = "pool-idle-standing";

/// The session's said-once record in the clone's git common directory; none for a payload with no session id.
fn file(input: &Value, clone: &Path) -> Option<PathBuf> {
    once::file(&super::common_of(clone), input)
}

/// The pool's free trees, each `<tree>@<since>`: a tree freed again carries a new `since`.
fn free(clone: &Path) -> Vec<String> {
    let trees = crate::shared::builder_pool::read(&super::common_of(clone));
    trees
        .iter()
        .filter(|t| t.free())
        .map(|t| format!("{}@{}", t.tree.display(), t.since))
        .collect()
}

/// The pick as the block names it: the unlisted work first, else the READY entry or repair, with its command.
pub(super) fn pick(i: &Idle) -> String {
    i.unlisted.first().map_or_else(
        || format!("{} {}", i.tasks, i.command),
        |u| format!("{} {}", u.tasks, u.command),
    )
}

/// Kept at an escape that passed: the free trees and the pick no ground passes over, where a tree is free and a pick stands.
pub(crate) fn keep(input: &Value, clone: &Path, builders: usize) {
    let Some(f) = file(input, clone) else {
        return;
    };
    if let Verdict::Idle(i) = builder_queue::idle_past(clone, builders, "") {
        once::keep(
            Some(&f),
            KEY,
            json!({"free": free(clone), "pick": pick(&i)}),
        );
    }
}

/// Whether an escape this session gave stands over `i`: the same pick, and every tree free now free then.
pub(crate) fn stands(input: &Value, clone: &Path, i: &Idle) -> bool {
    let Some(k) = once::kept(file(input, clone).as_deref(), KEY) else {
        return false;
    };
    let was: Vec<&str> = k["free"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    k["pick"].as_str() == Some(pick(i).as_str())
        && free(clone).iter().all(|t| was.contains(&t.as_str()))
}
