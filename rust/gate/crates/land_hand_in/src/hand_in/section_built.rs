// What a hand-in's plan sections say was built inside them. Each open task that a `Built here: T<n> - <what>` line names in the
// section of a task this hand-in completes, CLEAR or owing no plan review, is the hand-in's too, as one `make builder-done ALSO=` names is
// (`builder_done/also.rs`), so its tick rides in the one commit (`own_tick.rs`). At review-tier `builder` the line stands in the
// section and not in the message, so a tick that read the message alone would leave the built task open until a session noticed.
//
// It is read once, in the tree as its builder left it, before the apply. Nothing is added for:
// - a section that owes a CLEAR verdict and has no current one: nobody has ruled on its line, and the tick refuses its host at review-tier `builder`;
// - a task its message leaves open (`Leaves open:`): its tick waits, and what it names waits with it;
// - a build half, whose closing half hands the same section in with the tick; a batch's fix-up and an integrate repair, which tick
//   no task's section;
// - a task already ticked, the section decided again for a repair.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use karo_gate_task_brief::builder_done::Found;
use karo_gate_task_tick::tick;
use karo_queue::builder_queue::policy::{completes, on_main};
use karo_text::names::{own, STANDALONE};

use super::{fixup, integrate, staged};

// Each such task of `f` added to it ([`Found::builds`]).
pub fn named(f: &mut Found) {
    if staged::build_half(f) || fixup::is(f) || integrate::is(f) {
        return;
    }
    if !may_build(f) {
        return;
    }
    // the open tasks' files are listed once for all it asks: nothing here writes
    let built = karo_base::held::held(|| built_in(f));
    f.builds(&built);
}

// Whether a section of `f`'s tasks may name a task built inside it. No only where every task is a standalone one and its own file names
// none, which is most hand-ins: the thousands of standalone tasks are then not read.
fn may_build(f: &Found) -> bool {
    let hosts = completes::ticked(f.feature(), f.tasks(), &f.message());
    let owned: Vec<(&str, &str)> = hosts.iter().map(|h| own(f.feature(), h)).collect();
    if owned.iter().any(|(feature, _)| *feature != STANDALONE) {
        return true;
    }
    let ids: Vec<&str> = owned.iter().map(|(_, id)| *id).collect();
    tick::spec_dir(f.tree(), STANDALONE)
        .is_some_and(|home| karo_gate_plan::plan::standalone_builds(&home, &ids))
}

// The tasks the sections of the tasks of `f` name as built inside them and still open, each with its host.
fn built_in(f: &Found) -> Vec<(String, String)> {
    let mut built = Vec::new();
    for host in completes::ticked(f.feature(), f.tasks(), &f.message()) {
        let (feature, id) = own(f.feature(), &host);
        let Some(dir) = tick::spec_dir(f.tree(), feature) else {
            continue;
        };
        let tasks = karo_records::features::tasks::all_text(&dir).unwrap_or_default();
        let other = Some(feature).filter(|k| *k != f.feature());
        for task in karo_gate_plan::plan::builds(&dir, id) {
            if !karo_records::features::tasks::archived(&tasks, &task) {
                built.push((on_main::written(other, &task), host.clone()));
            }
        }
    }
    built
}
