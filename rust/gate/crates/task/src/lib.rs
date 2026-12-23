// The task gate (feature 449 T131, `ask:449-phase3-remainder` Q2 task A, one cut with no door, FR-003): `l7r-gate tick` - `make tick`,
// and `make land`'s first pass and its ticks, which ask [`tick::land_check`] and [`tick::tick`] in process where they ran
// `scripts/tick-task.py` by path; `l7r-gate task-start` (`make task-start`, `scripts/task_start.py` with `gates/plan_hold.py`); and
// `l7r-gate phase-read` (`make phase-read`, `gates/phase_sources.py`). `gates/wording.py`, the wording-only check the tick asks, is
// [`wording`]. What the Python reached through `scripts/plan_door.py`, the closing check, the reviews' checkpoint and the work budget's
// sources by command is asked in process, each the function its command runs. `l7r-gate task-add` (`make task-add`, [`task_add`]) and
// `l7r-gate set-down` (`make set-down`, [`set_down`]) are `scripts/task-add.py` and `set-down.py`, ported whole by T135. `l7r-gate builder-tree` ([`builder_tree`], 451 T285) is the builder
// pool, and `l7r-gate builder-brief` ([`builder_brief`], 451 T334) the standing block of a builder's brief, sized, on a pool tree.
// `l7r-gate task-withdraw` ([`task_withdraw`]) and `l7r-gate task-unstart` ([`task_unstart`]) are the two ways back out of a task (451
// T359): a filed task closed as withdrawn, and a start undone. `l7r-gate queue`, `queue-add` and `builder-next` ([`builder_queue`], 451
// T313) list the builders' queue with each entry's state computed, append an entry and name the next task to hand out. `l7r-gate closing-split`
// ([`closing_split`], 451 T311) splits the clone's uncommitted files between `make closing-checks T=`'s task and another's; `l7r-gate own-split`
// ([`own_split`], 461 T36) names a bundle's own, for `make verify`'s review commit.

pub mod lane_door;

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_task_add::{task_add, task_tag, task_withdraw};
use l7r_gate_task_base::paperwork_tree;
use l7r_gate_task_brief::{builder_brief, builder_done, builder_queue, pool_hold};
use l7r_gate_task_tick::{
    closing_split, own_split, phase_sources, set_down, task_start, task_unstart, tick,
};
use l7r_gate_task_tree::builder_tree;

// `l7r-gate tick|task-start|task-unstart|task-withdraw|task-add|task-tag|task-move|set-down|phase-read|builder-tree|paperwork-tree|builder-brief|builder-done|queue|queue-add|builder-next|closing-split|own-split|pool-hold|pool-pause|pool-resume|pool-run|prioritize <args>` from `cwd`, as the binary dispatches them.
#[must_use]
pub fn cli(verb: &str, args: &[String], cwd: &Path) -> Reply {
    match verb {
        "builder-brief" => builder_brief::cli(args, cwd),
        "builder-done" => builder_done::cli(args, cwd),
        "builder-tree" => builder_tree::cli(args, cwd),
        "closing-split" => closing_split::cli(args),
        "own-split" => own_split::cli(args),
        // 477 T656: a paperwork dispatch's own tree, made off staging's tip and dropped when it reports
        "paperwork-tree" => paperwork_tree::cli(args, cwd),
        "queue" | "queue-add" | "builder-next" => builder_queue::cli(verb, args, cwd),
        "tick" => tick::cli(args, cwd),
        "task-start" => task_start::cli(args, cwd),
        "task-unstart" => task_unstart::cli(args, cwd),
        "task-withdraw" => {
            task_withdraw::cli(args, cwd, &std::env::var("TASK_WHY").unwrap_or_default())
        }
        "task-tag" => task_tag::cli(args, cwd),
        // 489 T05: a closing feature's open tasks carried into its successors
        "task-move" => task_add::task_move::cli(args, cwd),
        "task-add" => task_add::cli(args, cwd, &std::env::var("TASK_TITLE").unwrap_or_default()),
        "set-down" => set_down::cli(args, cwd),
        // 468 T130: the picks held for the GM's go, which the scheduling policy passes over
        "pool-hold" => pool_hold::cli(cwd),
        // 468 T140: the pool's pause, under which the pool-idle Stop names no handout and each filing is held as it is filed
        "pool-pause" => pool_hold::pause_cli(cwd),
        "pool-resume" => pool_hold::resume(cwd),
        // 477 T344: the run list, an allow-list the scheduling policy offers alone, in its order
        "pool-run" => pool_hold::run::cli(cwd),
        // 477 T436: a task put first on the run list, what it waits on pulled ahead of it
        "prioritize" => pool_hold::run::prioritize::cli(cwd),
        _ => phase_sources::cli(args, cwd),
    }
}

#[cfg(test)]
mod tests;
