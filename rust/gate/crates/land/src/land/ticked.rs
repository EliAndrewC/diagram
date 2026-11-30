//! A TASK ALREADY TICKED IS DROPPED FROM THE LANDING'S TICK, NEVER REFUSED (461 T254). WHY: lane-43 (2026-11-30) ejected the whole
//! hand-in 73dcd0e28c (461 T243, T198, T202) because the first pass refused `T198 is already ticked` and `T202 is already ticked` -
//! boxes a wrong auto-tick (336b688000) had ticked before the change landed - so a change with work in it (T243's) was reverted and
//! re-handed as a repair (r79) for nothing a builder could fix. A ticked box needs no tick: the landing drops it, says so on its
//! output (the lane's attempt log), and lands the rest.
//!
//! A decision: where EVERY task of the landing is ticked nothing is dropped and the first pass refuses as before - a landing that
//! ticks nothing is a landing run again by mistake, and the lane never sends one (`lane::log::landed_on`, 461 T79, reads such a
//! hand-in as landed). Read after the done commits are carried (`carry_done` reads the dropped task's done ref too), before the
//! first pass; a task is ticked as the lane reads one (`l7r_shared::speckit::tasks::archived`), in tasks.md or tasks-done.md.

use super::Group;

/// `groups` less each task whose box is already ticked (a group left with none dropped whole), and one note a task dropped, naming
/// it as the landing's lines do; `groups` unchanged and no note where that would leave nothing to land.
pub(super) fn drop_ticked(groups: &[Group]) -> (Vec<Group>, Vec<String>) {
    let mut kept = Vec::new();
    let mut notes = Vec::new();
    for g in groups {
        let text = ["tasks.md", "tasks-done.md"]
            .map(|f| std::fs::read_to_string(g.d.join(f)).unwrap_or_default())
            .join("\n");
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
        return (groups.to_vec(), Vec::new());
    }
    (kept, notes)
}
