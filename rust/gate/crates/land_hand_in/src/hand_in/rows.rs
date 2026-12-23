// THE HAND-IN WRITES ITS LEDGER ROWS (486 T09; plan D7, spec US2 scenario 1, FR-008): a task's plan-review row and the rows of the
// passes traced to it are written into the tree by its hand-in, before the first pass reads the ledger, and go into its one commit
// with the work (step 7's `git add -A`) - the two writes the landing made (`cheap.rs`'s `write_ledger`, since removed), asked of the
// tree with the hand-in's feature and tasks as the landing asked them of its own (`--landing <feature dir> --tasks "<ids>"`): its own
// tasks' plan reviews, open as they still are before the tick, and every pass traced to its feature that no other open task's landing
// owns (451 T231, T305, `reviews`' `ledger_passes/left.rs`). So the landing writes none, and an eject's revert keeps them as the record
// (SC-004, `eject_revert.rs`'s `kept`).
//
// A write that cannot run refuses nothing: its words are said in the reply, and the rows it owed stay owed - the landing's first pass,
// which writes none, refuses them as it always did.

use std::fmt::Write as _;
use std::path::Path;

// THE HAND-IN'S MARK (486 T09, plan D7's cutoff): the trailer a hand-in whose writes both ran puts in its commit's message, so the
// landing tells a hand-in that carried its rows from one made before this phase - or by a binary built before T09, as the
// coordinator's is until it takes T09 - whose owed rows it files onto `staging` (`rows_filed.rs`). Its words are the plan crate's, whose
// `make procedure-close` tells a hand-in from a session's commit by them (490 T79).
pub const MARK: &str = l7r_gate_plan::plan::HAND_IN_MARK;

// `message` with [`MARK`] as its last trailer where `wrote` (its writes all ran), else as it stands: on the trailer block where the
// message ends in one (`Co-Authored-By: ...`), else in a paragraph of its own.
pub fn stamped(message: &str, wrote: bool) -> String {
    if !wrote {
        return message.to_owned();
    }
    let body = message.trim_end();
    let last = body.lines().last().unwrap_or_default();
    // a subject line alone is never a trailer block, whatever its form (`Fix: x`): the mark would join the subject
    let trailer = body.contains("\n\n")
        && last.split_once(": ").is_some_and(|(key, _)| {
            !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });
    format!("{body}{}{MARK}\n", if trailer { "\n" } else { "\n\n" })
}

// The rows the hand-in of `tasks` under `feature` owes, written into `tree`'s ledger; "" where both writes ran, else one line a
// write that failed.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
pub fn written(tree: &Path, feature: &str, tasks: &[String]) -> String {
    let Some(dir) = l7r_gate_task_base::place::spec_dir(tree, feature) else {
        return String::new();
    };
    let name = super::super::name_of(&dir);
    let ledger = tree.join(l7r_records::ledger::folder::DIR);
    let ledger = ledger.to_string_lossy().into_owned();
    let ids = tasks.join(" ");
    // where the feature stands, either layout (498 T03)
    let home = l7r_records::features::lookup::place_of(&dir).1;
    let at = format!("{home}/ (the records its hand-in wrote; make builder-done)");
    let mut out = String::new();
    for first in [vec!["--write-plan-reviews"], vec!["--write", at.as_str()]] {
        let mut args: Vec<String> = first.iter().map(|a| (*a).to_owned()).collect();
        for a in ["--ledger", &ledger, "--landing", &name, "--tasks", &ids] {
            args.push(a.to_owned());
        }
        let said = ask(&args, tree);
        if said.code != 0 {
            let _ = writeln!(
                out,
                "hand-in: the ledger's rows could not be written ({}): {}",
                first[0],
                format!("{}{}", said.stdout, said.stderr).trim()
            );
        }
    }
    out
}

// `l7r-gate reviews ledger-owed <args>` in process, run from `tree` as the landing's `inproc::Real` asks it of its root.
fn ask(args: &[String], tree: &Path) -> l7r_gate_core::Reply {
    use l7r_gate_reviews::reviews::ledger_passes::{cli, Env};
    let mut env = Env::of_process();
    if std::env::var_os("L7R_GATE_TREE").is_none() {
        env.tree = tree.to_path_buf();
    }
    env.cwd = tree.to_path_buf();
    cli(args, &env)
}

#[cfg(test)]
mod tests;
