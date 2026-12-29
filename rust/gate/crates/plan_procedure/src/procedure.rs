// `karo-gate plan <verb> ...` as the binary answers it: the procedures' four verbs here, every other verb the plan gate's own command
// line ([`karo_gate_plan::plan::cli`]). What judges a task whose procedure replaces the plan review - the hold until its close-out
// row stands - is the plan gate's (`plan/src/plan/procedure.rs`); these verbs check the evidence and write that row. They stand above
// `plan` because they are edited more often than the rest of it and many crates are built on it, while nothing in it calls them.

mod apply;
mod close;
mod take;

pub use close::{ident_of, new_ground_run, scope_at_hand_in};

use std::path::Path;

use karo_gate_plan::plan;

// The reply to `words`, asked of the tree at `root`.
pub fn cli(words: &[String], root: &Path) -> crate::Reply {
    let (code, stdout) = match words.first().map(String::as_str) {
        // A procedure task's close-out: its evidence checked, its row written as the plan review's verdict is.
        Some("procedure-close") => {
            close::run(root, &words[1..], &karo_gate_core::record::repo::utc_now())
        }
        // The close-out's tree takes its task: staging's tip taken in where the tree lacks the task's hand-in.
        Some("procedure-take") => take::run(root, &words[1..]),
        // A last format run's findings sorted as the close-out's record classes them.
        Some("procedure-sort") => close::sort::run(root, &words[1..]),
        // The verdict-apply kind's opening check: the format verdict it applies and the ident's files.
        Some("procedure-apply") => apply::run(root, &words[1..]),
        _ => return plan::cli(words, root),
    };
    crate::Reply {
        stdout,
        stderr: String::new(),
        code,
    }
}

#[cfg(test)]
mod tests;
