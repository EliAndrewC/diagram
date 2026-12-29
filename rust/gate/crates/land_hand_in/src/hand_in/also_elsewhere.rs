// Two kinds of task that a hand-in may not name as built inside it (`ALSO=`, a `Built here:` line), refused before anything is done.
//
// 1. A TASK ANOTHER BUILDER'S TREE HOLDS. Its box would be ticked under that builder, who is told nothing and builds it a second time:
// 485 T92's went on for 13 minutes after 485 T94's hand-in had named it, and was then refused at its own (S962). `make decide`
// refuses such a line in a plan section (`plan/inside.rs`), and never sees `ALSO=`, nor a tree handed out since. The builder cannot stop
// another one, so the refusal gives it the line for its report's FOR THE SESSION field, which wakes the session that can.
// Asked of a build half too, whose hand-in gives such a task its done ref; not of a batch's fix-up or an integrate repair, which name
// tasks handed in already.
//
// 2. A task of ANOTHER feature that this hand-in names (`make builder-done ALSO=511:T87`) whose tick would be refused for
// its unfilled plan stub, refused at once and with the way out named. The refusal of the tick, met after the whole apply, advises a
// `Built here:` line in the host's section, which the tick reads for a task of the same feature alone (526 T18, 2026-12-25). What closes
// such a task is `make task-withdraw` in the builder's own tree: its box and its stub go in the hand-in's one commit.
//
// Asked only where the tick would ask that section: not of a build half, a batch's fix-up or an integrate repair, nor of a task that is
// ticked, was briefed past review-tier `builder`, or whose procedure replaces the plan review. A section somebody filled is left to the tick.
// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_plan::plan::{filed, replaces_plan_review, template::without_stub};
use karo_gate_task_brief::builder_done::Found;
use karo_gate_task_tick::tick;
use karo_queue::builder_queue::policy::on_main;
use karo_records::features::{archive::plan_parts, tasks};
use karo_text::{builder_pool, layout, names::own};

use super::{fixup, integrate, said, staged};

// The refusal of `f`, every such task named with what to do; None where it names none.
pub fn refused(f: &Found) -> Option<Reply> {
    if fixup::is(f) || integrate::is(f) {
        return None;
    }
    let inside = on_main::inside(f.feature(), &f.message());
    if inside.is_empty() {
        return None;
    }
    let by = format!("{} {}", f.feature(), f.tasks().join(" "));
    held(f, &inside, &by).or_else(|| unworked(f, &inside, &by))
}

// The refusal of each task of `inside` that another builder's tree holds, `by` the hand-in's own tasks.
// PROCESS: TASK_TICK_BRANCH.held_elsewhere_refused
fn held(f: &Found, inside: &[(String, String, String)], by: &str) -> Option<Reply> {
    let common = layout::common_dir(f.tree())?;
    let holder = |feature: &str, task: &str| builder_pool::holding(&common, feature, task);
    let ours: Vec<PathBuf> = f
        .tasks()
        .iter()
        .filter_map(|t| {
            let (feature, id) = own(f.feature(), t);
            holder(feature, id)
        })
        .collect();
    let mut lines = String::new();
    for (feature, task, _) in inside {
        if let Some(tree) = holder(feature, task).filter(|t| !ours.contains(t)) {
            let _ = write!(
                lines,
                "\n  {feature} {task}, held by {}, is built in full by {by}: make run-stop T={task} F={feature} REASON=\"built in full by {by}\" ON=session, then withdraw it once staging holds {by}",
                tree.display()
            );
        }
    }
    (!lines.is_empty()).then(|| {
        said(format!("hand-in: refused - nothing done: ALSO= or a `Built here:` line names a task another builder's tree holds, and that builder, told nothing, would build it a second time. Run this again without it there, and put its line in your report's FOR THE SESSION field:{lines}\n"), 2)
    })
}

// The refusal of each task of `inside` of another feature whose section nobody has worked on, `by` the hand-in's own tasks.
fn unworked(f: &Found, inside: &[(String, String, String)], by: &str) -> Option<Reply> {
    if staged::build_half(f) {
        return None;
    }
    let hosts = f.tasks().iter().map(|t| own(f.feature(), t).0);
    let hosts: Vec<&str> = hosts.collect();
    let mut lines = String::new();
    for (feature, task, _) in inside {
        if !hosts.contains(&feature.as_str()) && stub_asked(f.tree(), feature, task) {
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
