// A task of ANOTHER feature that this hand-in names built inside it (`make builder-done ALSO=511:T87`) whose tick would be refused for
// its unfilled plan stub, refused at once and with the way out named. The refusal of the tick, met after the whole apply, advises a
// `Built here:` line in the host's section, which the tick reads for a task of the same feature alone (526 T18, 2026-12-25). What closes
// such a task is `make task-withdraw` in the builder's own tree: its box and its stub go in the hand-in's one commit.
//
// Asked only where the tick would ask that section: not of a build half, a batch's fix-up or an integrate repair, nor of a task that is
// ticked, was briefed past review-tier `builder`, or whose procedure replaces the plan review. A section somebody filled is left to the tick.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_plan::plan::{filed, replaces_plan_review, template::without_stub};
use l7r_gate_task_brief::builder_done::Found;
use l7r_gate_task_tick::tick;
use l7r_queue::builder_queue::policy::on_main;
use l7r_records::features::{archive::plan_parts, tasks};
use l7r_text::names::own;

use super::{fixup, integrate, said, staged};

// The refusal of `f`, every such task named with its command; None where it names none.
pub fn refused(f: &Found) -> Option<Reply> {
    if staged::build_half(f) || fixup::is(f) || integrate::is(f) {
        return None;
    }
    let hosts = f.tasks().iter().map(|t| own(f.feature(), t).0);
    let hosts: Vec<&str> = hosts.collect();
    let by = format!("{} {}", f.feature(), f.tasks().join(" "));
    let mut lines = String::new();
    for (feature, task, _) in on_main::inside(f.feature(), &f.message()) {
        if !hosts.contains(&feature.as_str()) && stub_asked(f.tree(), &feature, &task) {
            let _ = write!(
                lines,
                "\n  make task-withdraw F={feature} T={task} WHY=\"built in full by {by}\""
            );
        }
    }
    (!lines.is_empty()).then(|| {
        said(format!("hand-in: refused - nothing done: ALSO= names a task of another feature whose plan section nobody has worked on, and no tick closes it. Close it in this tree, then run this again without it in ALSO= or a `Built here:` line:{lines}\n"), 2)
    })
}

// Whether the tick of `task` of `feature` in `tree` would ask its plan section, and that is its unfilled stub or the text its filing wrote.
fn stub_asked(tree: &Path, feature: &str, task: &str) -> bool {
    let Some(dir) = tick::spec_dir(tree, feature) else {
        return false; // the tick says that it holds no box of it
    };
    let text = tasks::all_text(&dir).unwrap_or_default();
    !tasks::archived(&text, task)
        && (matches!(without_stub(&plan_parts::full(&dir), task), Ok(Some(_)))
            || filed::unchanged(&dir, task))
        && !replaces_plan_review(&dir, task)
        && tick::briefed::of(tree, feature, &[task.to_owned()]).at_builder()
}
