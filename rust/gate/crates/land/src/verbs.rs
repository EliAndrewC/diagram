// `karo-gate land`'s verbs that are not a landing: what stands unfinished in a tree, which the push's scripts ask, a builder's commit
// carried into this one, the hand-in, git's merge drivers, the making of the two branches, the filings onto `staging`, the tick's
// among them, the taking of main, and the handout of an integrate repair. None is recorded as a landing.

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_land_base::{branches, unfinished};
use karo_gate_land_carry::{carry, keep, pull_archive, take_main};
use karo_gate_land_filing::{file_staged, step_judged};
use karo_gate_land_hand_in::hand_in;
use karo_gate_land_run::HandHold;

// The reply of the verb `args` names, or `None` where `args` names none of these and so a landing (or `--stop`).
pub fn dispatch(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Option<Reply> {
    arm(args).map(|run| run(args, cwd, hold))
}

// Whether `args` names one of these verbs and not a landing: the land program runs a verb itself, and hands a landing, which runs
// under the lane's hold, to the lane program.
#[must_use]
pub fn is_verb(args: &[String]) -> bool {
    arm(args).is_some()
}

// A verb's arm: its reply to the whole command line `args` from `cwd`, the hold handed to a hand-in.
type Arm = fn(&[String], &Path, &dyn HandHold) -> Reply;

fn root(cwd: &Path) -> std::path::PathBuf {
    karo_gate_task_base::place::repo_root(cwd)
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
        // git's union driver for the pulls of main: the review ledger by row, every other union file as git's own union
        Some("--merge-union") => |a, _, _| carry::ledger::driver(&a[1..]),
        // git's tasks driver for the pulls of main: a tasks.md by the carry's rules
        Some("--merge-tasks") => |a, _, _| carry::pull_tasks::driver(&a[1..]),
        // git's plan driver for every `git merge`: a plan.md by the carry's section rule
        Some("--merge-plan") => |a, cwd, _| {
            let mut env = std::env::vars_os().filter_map(|(name, _)| name.into_string().ok());
            carry::pull_plan::driver(&a[1..], &root(cwd), &mut env)
        },
        // git's keyed driver for every `git merge`: a file of records under keys, by key
        Some("--merge-keyed") => |a, _, _| carry::keyed::driver(&a[1..]),
        // after a pull of main merged: in each plan.md, the stub of a task that a side closed is dropped, and the drop committed
        Some("--pull-stubs") if n == 2 => |a, cwd, _| carry::pull_stubs::cli(&root(cwd), &a[1]),
        // a merge of main that git stopped on a feature's archive, finished by the archive's rule
        Some("--merge-archive") if n == 1 => |_, cwd, _| pull_archive::cli(&root(cwd)),
        // the two branches made, and main taken into `staging`
        Some("--tiers-init") if n == 1 => |_, cwd, _| branches::init_cli(cwd),
        // the coordinator's filing onto `staging`, or that of a tree the project files by its own command
        Some("--file-staged" | "--file-own") if n == 1 => {
            |a, cwd, _| file_staged::cli(&a[0], &root(cwd))
        }
        // PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
        // `make tick`: in the coordinator's tree the tick is committed and filed onto `staging`
        Some("--tick") => |a, cwd, _| file_staged::tick::cli(&a[1..], cwd),
        // a tree's own commits filed onto `staging` from that tree
        Some("--file-onto-staging") if n == 2 => {
            |a, cwd, _| file_staged::file_from(&root(cwd), &a[1])
        }
        // `make builder-step-judged`: a reader's verdict on a builder's step, filed onto `staging`
        Some("--step-judged") if n == 5 => |a, cwd, _| step_judged::cli(&root(cwd), &a[1..]),
        // the clone's HEAD filed onto `staging` beside a handout, from a scratch tree of its own
        Some("--file-beside") if n == 2 => |a, cwd, _| file_staged::file_beside(&root(cwd), &a[1]),
        Some("--take-main") if n == 1 => {
            |_, cwd, _| take_main::cli(&root(cwd), &karo_gate_core::record::repo::utc_now())
        }
        // the handout of a staged integrate repair: main merged, or a change reverted, uncommitted, its conflict kept
        Some("--keep") if n == 3 => |a, cwd, _| keep::cli(&root(cwd), &a[1], &a[2]),
        _ => return None,
    };
    Some(run)
}

#[cfg(test)]
mod tests;
