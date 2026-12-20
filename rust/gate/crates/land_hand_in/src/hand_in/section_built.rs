// WHAT A HAND-IN'S PLAN SECTIONS SAY WAS BUILT INSIDE THEM (494 T79; the GM 2026-12-19: "our tooling should kind of already know"): each
// open task a `Built here: T<n> - <what>` line names in the CLEAR section of a task this hand-in completes is the hand-in's too, as one
// `make builder-done ALSO=` names is (`builder_done/also.rs`), so its tick rides in the one commit (`own_tick.rs`). WHY: the tick read
// the message's lines alone, and at review-tier `builder` the line is in the section, so 496 T25 (built in T31, 0f8776f15a, 2026-12-19
// 07:38Z) stood open until a session ticked it at 13:04Z, and 490 T99 (in T93, 51c4afc42a) was left too.
//
// Read once, in the tree as its builder left it, before the apply. Nothing is added for:
// - a section with no current CLEAR verdict: nobody has ruled on its line, and the tick refuses its host at review-tier `builder`;
// - a task its message leaves open (`Leaves open:`): its tick waits, and what it names waits with it;
// - a build half, whose closing half hands the same section in with the tick; a batch's fix-up and an integrate repair, which tick no
//   task's section;
// - a task already ticked, the section decided again for a repair.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use l7r_base::names::own;
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tick::tick;
use l7r_queue::builder_queue::policy::{completes, on_main};

use super::{fixup, integrate, staged};

// Each such task of `f` added to it ([`Found::builds`]).
pub fn named(f: &mut Found) {
    if staged::build_half(f) || fixup::is(f) || integrate::is(f) {
        return;
    }
    let mut built = Vec::new();
    for host in completes::ticked(f.feature(), f.tasks(), &f.message()) {
        let (feature, id) = own(f.feature(), &host);
        let Some(dir) = tick::spec_dir(f.tree(), feature) else {
            continue;
        };
        let tasks = l7r_records::features::tasks::all_text(&dir).unwrap_or_default();
        let other = Some(feature).filter(|k| *k != f.feature());
        for task in l7r_gate_plan::plan::builds(&dir, id) {
            if !l7r_records::features::tasks::archived(&tasks, &task) {
                built.push((on_main::written(other, &task), host.clone()));
            }
        }
    }
    f.builds(&built);
}
