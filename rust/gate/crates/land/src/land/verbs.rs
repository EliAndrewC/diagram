//! `l7r-gate land`'s verbs that are not a landing (477 T89, split out of `land.rs`'s `cli_held` at the 1,000-line bar): what stands
//! unfinished in a tree, asked by the push's scripts, a builder's commit carried into this one (451 T292), the hand-in, git's merge
//! drivers, the two branches, the filings onto `staging`, the taking of main and a builder's base. None is recorded as a landing.

use std::path::Path;

use super::{
    branches, carry, file_staged, hand_in, keep, pull_archive, take_main, unfinished, HandHold,
};
use crate::Reply;

/// The reply of the verb `args` names, or `None` where `args` names none of these and so a landing (or `--stop`).
pub(super) fn dispatch(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Option<Reply> {
    let root = || l7r_gate_task::tick::repo_root(cwd);
    Some(match args.first().map(String::as_str) {
        Some("--unfinished") if args.len() <= 2 => {
            let tree = args.get(1).map_or(cwd, |t| Path::new(t));
            unfinished::cli(&l7r_gate_task::tick::repo_root(tree))
        }
        Some("--carry") => carry::cli(&args[1..], &root()),
        Some("--hand-in") => hand_in::cli(&args[1..], cwd, hold),
        // git's union driver for the pulls of main (461 T187): the review ledger by row, every other union file git's union
        Some("--merge-union") => carry::ledger::driver(&args[1..]),
        // git's tasks driver for the pulls of main (461 T240): a tasks.md by the carry's rules
        Some("--merge-tasks") => carry::pull_tasks::driver(&args[1..]),
        // after a pull of main merged (468 T74): each plan.md's stale stub of a task a side closed, dropped and committed
        Some("--pull-stubs") if args.len() == 2 => carry::pull_stubs::cli(&root(), &args[1]),
        // a merge of main git stopped on a feature's archive, finished by the archive's rule (464 T133)
        Some("--merge-archive") if args.len() == 1 => pull_archive::cli(&root()),
        // the two branches made, and main taken into `staging` (461 T131)
        Some("--tiers-init") if args.len() == 1 => branches::init_cli(cwd),
        // the coordinator's filing onto `staging` under the tiers (464 T61), or the pages tree's at its queue's end (477 T88)
        Some(verb @ ("--file-staged" | "--file-pages")) if args.len() == 1 => {
            file_staged::cli(verb, &root())
        }
        // PROCESS: TASK_TICK_BRANCH.tick_filed_to_staging
        // `make tick`: at `staged` in the coordinator's tree, the tick committed and filed onto `staging` (486 T03)
        Some("--tick") => file_staged::tick::cli(&args[1..], cwd),
        // the clone's sync merge filed onto `staging` from a handout's held tree (464 T130)
        Some("--file-onto-staging") if args.len() == 2 => file_staged::file_from(&root(), &args[1]),
        Some("--take-main") if args.len() == 1 => {
            take_main::cli(&root(), &l7r_gate_core::record::repo::utc_now())
        }
        // a builder's own base at start-base develop (461 T134): origin/main merged onto develop's tip, no branch moved
        // a staged integrate repair's handout (464 T03): main merged, or a change reverted, uncommitted, its conflict kept
        Some("--keep") if args.len() == 3 => keep::cli(&root(), &args[1], &args[2]),
        Some("--merge-main") if args.len() == 2 => take_main::base::cli(&root(), &args[1]),
        _ => return None,
    })
}
