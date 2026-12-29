// A LANE CONDITION AS A HOLD'S END: `make pool-hold ON=lane:<id>` names a batch of the lane's log (`lane-114`) or a repair entry
// (`r164`), read as the batch its line in `karo-lane/repairs.jsonl` names. The hold stands while that batch's state
// ([`karo_lane::lane_log::state_of`]) is anything but `landed` - `stopped` too, which a resume reopens - and ends ON ITS OWN when the
// batch lands. An id the log names no such batch for (a typo, or a repair of a check-tier snapshot, `check-<n>`, which forms no batch)
// holds NOTHING.

use serde_json::Value;

use karo_lane::lane_log::{Batch, BatchState};

// What a lane wait's id resolves to: the batch, and its state; none where the log names no such batch.
pub type Resolved = Option<(String, BatchState)>;

// The batch `id` names - one of `batches` (the lane's log's, [`karo_lane::lane_log::batches`]) by its own id, or a repair entry of
// `repairs` by its `batch` - and that batch's state; none where the log forms no such batch.
#[must_use]
pub fn resolve(id: &str, batches: &[Batch], repairs: &[Value]) -> Resolved {
    let batch = repairs
        .iter()
        .rev()
        .find(|r| r["repair"] == id)
        .and_then(|r| r["batch"].as_str())
        .unwrap_or(id);
    let b = batches.iter().rev().find(|b| b.id == batch)?;
    Some((b.id.clone(), b.state.clone()))
}
