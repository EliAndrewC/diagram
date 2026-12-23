// The hand-in writes its ledger rows: a task's plan-review row and the rows of the passes traced to it are written into the tree
// before the first pass reads the ledger, and go into its one commit with the work. They are asked with the hand-in's feature and
// tasks (`--landing <feature dir> --tasks "<ids>"`): its own tasks' plan reviews, still open before the tick, and every pass traced
// to its feature that no other open task's landing owns (`reviews`' `ledger_passes/left.rs`). So the landing writes none for it,
// and an eject's revert keeps them as the record (`eject_revert.rs`'s `kept`).
//
// A write that cannot run refuses nothing: its words are said in the reply, and the rows it owed stay owed to the landing, which
// finds the commit without the mark below ([`MARK`]).

use std::fmt::Write as _;
use std::path::Path;

// The hand-in's mark: the trailer put in the commit's message unless a write of the rows failed, by which the landing tells a
// hand-in that carried its rows from one that did not, whose owed rows it files onto `staging` (`rows_filed.rs`). Its words are the
// plan crate's, whose `make procedure-close` tells a hand-in from a session's commit by them.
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

// The rows the hand-in of `tasks` under `feature` owes, written into `tree`'s ledger; one line for each write that failed, "" where
// none did or where the tree holds no spec directory of the feature, which owes no row.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
pub fn written(tree: &Path, feature: &str, tasks: &[String]) -> String {
    let Some(dir) = l7r_gate_task_base::place::spec_dir(tree, feature) else {
        return String::new();
    };
    let name = super::super::name_of(&dir);
    let ledger = tree.join(l7r_records::ledger::folder::DIR);
    let ledger = ledger.to_string_lossy().into_owned();
    let ids = tasks.join(" ");
    // where the feature stands, whichever layout of `specs/` that is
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
