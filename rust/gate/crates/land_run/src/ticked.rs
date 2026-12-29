// A task already ticked is dropped from the landing's tasks, never refused. A hand-in ticks its own box, so a landing of handed-in
// work finds its boxes ticked. Kept, each would be refused by a hand landing's first pass, and said by a lane batch to be owed its
// tick, for nothing a builder could fix. The landing drops the task, says so on its output (the lane's attempt log) and lands the
// rest. Where every task is ticked it drops them all and lands with no task, by hand or as a lane batch: that is the normal case.
//
// It is read after the done commits are carried, since `carry_done` reads the dropped task's done ref too, and before the first
// pass. A task is ticked as the tick and the lane read one: `karo_records::features::tasks::archived` in
// `karo_records::features::tasks::all_text` (tasks.md, tasks-done.md and its archive parts). The root tasks.md and tasks-done.md
// alone would miss a box archived into an `archive/tasks-done/` part. The lane's fix hold reads a box by the same text (`ticked` in
// `rust/gate/crates/lane_snapshot/src/run/snapshot/pending.rs`), so the hold and this pass agree on what is ticked.
//
// A lane batch reads its snapshot's ticks too: a box ticked on `develop` is ticked in the batch's snapshot, which a candidate built
// on another base (an attempt after a fix-up, on the fix-up's ref) does not carry.
// PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing

use std::path::Path;

use super::Group;

// The snapshot lane batch `batch`'s open `batch` line names (`carry_done::batch_line`), where it names one: the commit whose tasks
// hold the boxes ticked on `develop`.
pub(super) fn snapshot_of(root: &Path, batch: &str) -> Option<String> {
    let line = super::carry_done::batch_line(root, batch)?;
    line["snapshot"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

// `groups` less each task whose box is already ticked (a group left with none dropped whole), and one note a task dropped, naming
// it as the landing's lines do. Where that would leave nothing to land, every group is kept with no task to tick, each note said:
// the tickless landing. A box ticked in `snapshot` (the repository's root and a lane batch's snapshot, [`snapshot_of`]) is ticked
// too.
pub(super) fn drop_ticked(
    groups: &[Group],
    snapshot: Option<(&Path, &str)>,
) -> (Vec<Group>, Vec<String>) {
    let mut kept = Vec::new();
    let mut notes = Vec::new();
    let mut at = snapshot.map(|(root, sha)| karo_records::features::tasks::TextsAt::new(root, sha));
    for g in groups {
        // the reader the tick uses: the open and archived text, archive parts included
        let mut text = karo_records::features::tasks::all_text(&g.d).unwrap_or_default();
        // and the batch's snapshot's, where the box was ticked on develop
        if let Some(at) = at.as_mut() {
            text.push('\n');
            text.push_str(at.get(&super::name_of(&g.d)));
        }
        let (ticked, open): (Vec<String>, Vec<String>) = g
            .tasks
            .iter()
            .cloned()
            .partition(|t| karo_records::features::tasks::archived(&text, t));
        notes.extend(ticked.iter().map(|t| {
            format!(
                "land: {} is already ticked - dropped from this landing's tick, its change landed with the rest (461 T254)",
                g.token(t)
            )
        }));
        if !open.is_empty() {
            kept.push(Group {
                tasks: open,
                ..g.clone()
            });
        }
    }
    if kept.is_empty() {
        let none = groups
            .iter()
            .map(|g| Group {
                tasks: Vec::new(),
                ..g.clone()
            })
            .collect();
        return (none, notes);
    }
    (kept, notes)
}
