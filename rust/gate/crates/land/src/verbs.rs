// `l7r-gate land`'s verbs that are not a landing (477 T89, split out of `land.rs`'s `cli_held` at the 1,000-line bar): what stands
// unfinished in a tree, asked by the push's scripts, a builder's commit carried into this one (451 T292), the hand-in, git's merge
// drivers, the two branches, the filings onto `staging`, the taking of main and a builder's base. None is recorded as a landing.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_land_base::{branches, unfinished};
use l7r_gate_land_carry::{carry, keep, pull_archive, take_main};
use l7r_gate_land_filing::file_staged;
use l7r_gate_land_hand_in::hand_in;
use l7r_gate_land_run::HandHold;

// The reply of the verb `args` names, or `None` where `args` names none of these and so a landing (or `--stop`).
pub fn dispatch(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Option<Reply> {
    arm(args).map(|run| run(args, cwd, hold))
}

// Whether `args` names one of these verbs, not a landing (499 T38): the land program runs a verb itself and hands a landing, which
// runs under the lane's hold, to `l7r-gate`.
#[must_use]
pub fn is_verb(args: &[String]) -> bool {
    arm(args).is_some()
}

// A verb's arm: its reply to the whole command line `args` from `cwd`, the hold handed to a hand-in.
type Arm = fn(&[String], &Path, &dyn HandHold) -> Reply;

// The repository `cwd` is in.
fn root(cwd: &Path) -> std::path::PathBuf {
    l7r_gate_task_base::place::repo_root(cwd)
}

// The arm of the verb `args` names; `None` for a landing.
fn arm(args: &[String]) -> Option<Arm> {
    let n = args.len();
    let run: Arm = match args.first().map(String::as_str) {
        Some("--unfinished") if n <= 2 => |a, cwd, _| {
            let tree = a.get(1).map_or(cwd, |t| Path::new(t));
            unfinished::cli(&root(tree))
        },
        Some("--carry") => |a, cwd, _| carry::cli(&a[1..], &root(cwd)),
        Some("--hand-in") => |a, cwd, hold| hand_in::cli(&a[1..], cwd, hold),
        // git's union driver for the pulls of main (461 T187): the review ledger by row, every other union file git's union
        Some("--merge-union") => |a, _, _| carry::ledger::driver(&a[1..]),
        // git's tasks driver for the pulls of main (461 T240): a tasks.md by the carry's rules
        Some("--merge-tasks") => |a, _, _| carry::pull_tasks::driver(&a[1..]),
        // after a pull of main merged (468 T74): each plan.md's stale stub of a task a side closed, dropped and committed
        Some("--pull-stubs") if n == 2 => |a, cwd, _| carry::pull_stubs::cli(&root(cwd), &a[1]),
        // a merge of main git stopped on a feature's archive, finished by the archive's rule (464 T133)
        Some("--merge-archive") if n == 1 => |_, cwd, _| pull_archive::cli(&root(cwd)),
        // the two branches made, and main taken into `staging` (461 T131)
        Some("--tiers-init") if n == 1 => |_, cwd, _| branches::init_cli(cwd),
        // the coordinator's filing onto `staging` under the tiers (464 T61), or the pages tree's at its queue's end (477 T88)
        Some("--file-staged" | "--file-pages") if n == 1 => {
            |a, cwd, _| file_staged::cli(&a[0], &root(cwd))
        }
        // PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
        // `make tick`: at `staged` in the coordinator's tree, the tick committed and filed onto `staging` (486 T03)
        Some("--tick") => |a, cwd, _| file_staged::tick::cli(&a[1..], cwd),
        // the clone's sync merge filed onto `staging` from a handout's held tree (464 T130)
        Some("--file-onto-staging") if n == 2 => {
            |a, cwd, _| file_staged::file_from(&root(cwd), &a[1])
        }
        Some("--take-main") if n == 1 => {
            |_, cwd, _| take_main::cli(&root(cwd), &l7r_gate_core::record::repo::utc_now())
        }
        // a staged integrate repair's handout (464 T03): main merged, or a change reverted, uncommitted, its conflict kept
        Some("--keep") if n == 3 => |a, cwd, _| keep::cli(&root(cwd), &a[1], &a[2]),
        _ => return None,
    };
    Some(run)
}

#[cfg(test)]
mod tests;
