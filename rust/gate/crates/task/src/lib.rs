// The task gate: the verbs that file, start, brief, hand out, tick and withdraw a task, and those that keep the builders' trees, queue
// and run list. The work is in the `karo_gate_task_*` crates; this one maps each verb to its function ([`cli`]) and names what a verb
// asks of the landing lane ([`lane_door`]).

pub mod lane_door;
mod project_add;

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_add::{task_add, task_tag, task_withdraw};
use karo_gate_task_base::{paperwork_tree, reply, toplevel_or_dot};
use karo_gate_task_brief::{builder_brief, builder_done, builder_queue, feature_rank, pool_hold};
use karo_gate_task_tick::{own_split, set_down, task_start, task_unstart, tick};
use karo_gate_task_tree::builder_tree;
use karo_os::listed::by_name;
use karo_project::listed::{file, TASKS};

// `karo-gate <verb> <args>` for a task verb, from `cwd`; a verb no other arm names is the project's own.
#[must_use]
pub fn cli(verb: &str, args: &[String], cwd: &Path) -> Reply {
    match verb {
        "builder-brief" => builder_brief::cli(args, cwd),
        "builder-done" => builder_done::cli(args, cwd),
        "builder-tree" => builder_tree::cli(args, cwd),
        "own-split" => own_split::cli(args),
        // a paperwork dispatch's own tree, made off staging's tip and dropped when it reports
        "paperwork-tree" => paperwork_tree::cli(args, cwd),
        "project-add" => project_add::cli(args, cwd, &karo_project::projects::LINK),
        "queue" | "builder-next" => builder_queue::cli(verb, args, cwd),
        "tick" => tick::cli(args, cwd),
        "task-start" => task_start::cli(args, cwd),
        "task-unstart" => task_unstart::cli(args, cwd),
        "task-withdraw" => {
            task_withdraw::cli(args, cwd, &std::env::var("TASK_WHY").unwrap_or_default())
        }
        "task-tag" => task_tag::cli(args, cwd),
        // a closing feature's open tasks carried into its successors
        "task-move" => task_add::task_move::cli(args, cwd),
        "task-add" => task_add::cli(args, cwd, &std::env::var("TASK_TITLE").unwrap_or_default()),
        "set-down" => set_down::cli(args, cwd),
        // the picks held for the GM's go, which the scheduling policy passes over
        "pool-hold" => pool_hold::cli(cwd),
        // the open tasks counted, and what waits by category
        "open-tasks" => pool_hold::category::open(cwd),
        // the pool's pause, under which the Stop hook that reports idle trees names no task to hand out and each filing is held as it is
        // filed
        // which feature ranks over the others, kept outside git
        "feature-rank" => feature_rank::cli(cwd),
        "pool-pause" => pool_hold::pause_cli(cwd),
        "pool-resume" => pool_hold::resume(cwd),
        // the run list, an allow-list the scheduling policy offers alone, in its order
        "pool-run" => pool_hold::run::cli(cwd),
        "designate" => pool_hold::designate::cli(cwd),
        // a task put first on the run list, what it waits on pulled ahead of it
        "prioritize" => pool_hold::run::prioritize::cli(cwd),
        _ => the_projects(verb, args, cwd),
    }
}

// `verb` answered by the program that the project lists under that name in `.settings/project/tasks.toml`, its answer handed on whole. One
// that gave no answer, or that the project lists nowhere, is an error said.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn the_projects(verb: &str, args: &[String], cwd: &Path) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = toplevel_or_dot(cwd)
        .and_then(|root| by_name((&root, cwd), (TASKS, verb), &words, ""))
        .and_then(|said| {
            said.ok_or_else(|| {
                format!(
                    "{verb}: this project lists no such command in {}",
                    file(TASKS)
                )
            })
        });
    match done {
        Ok(said) => reply(said.out, said.err, said.code),
        Err(why) => reply(String::new(), format!("{why}\n"), 2),
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
