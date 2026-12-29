// A repair filed for a task whose builder is still at work reaches that builder. The run list's builder was briefed on the task before the
// ejection, so nothing it holds names the repair, and a brief by the runner would be refused for its tree. The word is left as a note
// (`karo_lane_facts::repair_note`) that its next Bash call prints. Should it end without taking the repair up, the run list's walk offers the
// repair with the tree it left (`karo_queue::handout::idle::left`).

use std::path::Path;

use karo_lane_facts::repair_note;
use karo_queue::builder_queue::repairs::{self, Repair, FIXUP, INTEGRATE};
use karo_queue::handout::idle::left;
use serde_json::json;

// Whether repair `r` can be taken up in its task's tree: not one that merges or reverts, nor a batch's fix-up, which `make builder-brief`
// refuses there (the task tree crate's `rehand.rs`, `taken_up`).
fn in_place(r: &Repair) -> bool {
    r.kind != FIXUP && (r.kind != INTEGRATE || !["main", "revert"].contains(&r.why.as_str()))
}

// Leaves the note of repair `repair` for the builder at work on its task by `proc`, and gives what the `owed` line then says. None where no
// such builder works, or the note could not be written: the repair then goes the way of any other.
// PROCESS: REPAIR_TREE_AT_ITS_REF.told_at_next_call
pub(super) fn tell(common: &Path, proc: &Path, repair: &str) -> Option<String> {
    let r = repairs::open(common)
        .into_iter()
        .find(|r| r.id == repair && in_place(r))?;
    let (tree, builder) = left::can_take_up(common, proc, &r)?;
    let now = karo_gate_core::record::repo::utc_now();
    let note = json!({"utc": now, "marker": builder.marker, "repair": r.id, "brief": r.command()});
    let file = repair_note::file(common, &tree.holder());
    std::fs::create_dir_all(file.parent()?).ok()?;
    std::fs::write(&file, note.to_string()).ok()?;
    Some(format!(
        "the run list's builder of {} (pid {}, output {}) is at work on the task in {}, so it is told at its next Bash call to take the repair up there and no second one is started",
        tree.holder(),
        builder.pid,
        builder.agent_log,
        tree.tree.display()
    ))
}

#[cfg(test)]
mod tests;
