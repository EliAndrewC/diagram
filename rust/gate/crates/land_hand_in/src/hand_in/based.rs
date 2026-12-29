// Which base a hand-in goes onto (step 2 of the hand-in): `staging`'s tip as it is now.

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_brief::builder_done::Found;

use super::{lined, staged};

// The hand-in base as it is now, the one reading a fresh hand-in and a resume share. A `staging` that does not exist is the refusal to
// say, nothing done. No fetch: `staging` is the clone's own ref, and nothing here reads `origin/main`.
pub(super) fn base_now(f: &Found, tree: &Path) -> Result<Result<String, Reply>, String> {
    lined(f, "base", || staged::base(tree))
}
