//! A TASK ALREADY TICKED IS DROPPED FROM THE LANDING'S TICK, NEVER REFUSED (461 T254). WHY: lane-43 (2026-11-30) ejected the whole
//! hand-in 73dcd0e28c (461 T243, T198, T202) because the first pass refused `T198 is already ticked` and `T202 is already ticked` -
//! boxes a wrong auto-tick (336b688000) had ticked before the change landed - so a change with work in it (T243's) was reverted and
//! re-handed as a repair (r79) for nothing a builder could fix. A ticked box needs no tick: the landing drops it, says so on its
//! output (the lane's attempt log), and lands the rest.
//!
//! A decision (486 T07 widened it to a hand landing): where EVERY task of a landing is ticked it drops them all and lands tickless, as
//! 461 T262's empty `T=` does - a hand landing's refusal of it ("a landing run again by mistake") went when a hand-in came to tick its
//! own box (486 T05), every landing of handed-in work then finding its boxes ticked. A LANE BATCH (`L7R_LANE_BATCH`) did so first
//! (477 f398): since 477 T198 its boxes are ticked on `develop` at their promotion and the candidate carries
//! those tick commits, which `lane::log::landed_on` (reading `origin/main`'s) never sees, so a batch whose every task was promoted is
//! the normal case - refused, it would eject good work to repairs as lane-42/43 did. Read after the done commits are carried (`carry_done` reads the dropped task's done ref too), before the
//! first pass; a task is ticked as the lane reads one (`l7r_shared::speckit::tasks::archived`), in the text the tick
//! reads (`l7r_shared::speckit::tasks::all_text`: tasks.md, tasks-done.md and its archive parts). WHY (477 T229,
//! ask:lane-ejects-develop-ticks): reading the root tasks.md and tasks-done.md alone missed boxes archived into
//! `archive/tasks-done/` parts, so a lane batch whose boxes stood ticked there was refused `<T> is already ticked` and ejected.
//! The lane's fix hold (`lane`'s `runner/run/snapshot/pending.rs`, `ticked`) reads a box by the same text, so the hold and this
//! pass agree on what is ticked (477 T227, f405).
//!
//! A LANE BATCH READS ITS SNAPSHOT'S TICKS TOO (477 T480): a box ticked at its promotion onto `develop` is ticked in the batch's
//! snapshot, which a candidate built on another base (an attempt after a fix-up, on the fix-up's ref) does not carry. WHY: lane-446's
//! third attempt (2026-12-13), on the fix-up ref r491 left, read 485 T17, 477 T453 and T455 open beside their unfilled plan stubs
//! (archived in the snapshot b32fbd18b4), refused their ticks and ejected all three to repairs r492, r493 and r496 whose reverts
//! could not be made, though its first attempt had dropped them as ticked.
// PROCESS: TASK_TICK_BRANCH.landing_ticks_nothing

use std::path::Path;

use super::Group;

/// The snapshot lane batch `batch`'s open `batch` line names (`carry_done::batch_line`), where it names one: the commit whose tasks
/// hold the boxes its promotion onto `develop` ticked (477 T480).
pub(super) fn snapshot_of(root: &Path, batch: &str) -> Option<String> {
    let line = super::carry_done::batch_line(root, batch)?;
    line["snapshot"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// `groups` less each task whose box is already ticked (a group left with none dropped whole), and one note a task dropped, naming
/// it as the landing's lines do. Where that would leave nothing to land, every group is kept with no task to tick, each note said -
/// the tickless landing, a hand landing's as a lane batch's (486 T07: a hand-in ticks its own box, so a landing of handed-in work
/// finds them all ticked).
/// A box ticked in `snapshot` (the git directory's root and a lane batch's snapshot, [`snapshot_of`]) is ticked too (477 T480).
pub(super) fn drop_ticked(
    groups: &[Group],
    snapshot: Option<(&Path, &str)>,
) -> (Vec<Group>, Vec<String>) {
    let mut kept = Vec::new();
    let mut notes = Vec::new();
    let mut at = snapshot.map(|(root, sha)| l7r_shared::speckit::tasks::TextsAt::new(root, sha));
    for g in groups {
        // the reader the tick uses: the open and archived text, archive parts included (477 T229)
        let mut text = l7r_shared::speckit::tasks::all_text(&g.d).unwrap_or_default();
        // and the batch's snapshot's, where a promotion onto develop ticked the box (477 T480)
        if let Some(at) = at.as_mut() {
            text.push('\n');
            text.push_str(at.get(&super::name_of(&g.d)));
        }
        let (ticked, open): (Vec<String>, Vec<String>) = g
            .tasks
            .iter()
            .cloned()
            .partition(|t| l7r_shared::speckit::tasks::archived(&text, t));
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
