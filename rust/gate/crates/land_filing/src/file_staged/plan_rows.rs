// THE SESSION'S PLAN REVIEWS' ROWS RIDE IN ITS FILING (486 T09; plan D7, FR-008): the push wrote every recorded plan review's ledger
// row and committed it onto main (`scripts/sync-with-main.sh`'s `push_cmd`, `ledger-owed --write-plan-reviews`, 385 T72) - a write of
// the push's own, which D7 takes off it. A builder's plan reviews ride in its hand-in (`hand_in/rows.rs`); the session's own - a block
// review, a ticked or withdrawn task's - are written here, by `make file-staged` before step 2 gathers the clone's changes, so the
// ledger's rows go into the filing's commit as a session's hand-written rows do. The write is the push's form exactly (no landing
// named): an open task's plan review is left to its own hand-in (451 T231, `reviews`' `ledger_passes/left.rs`). A write that cannot run
// files nothing less: its words are said, and the rows stay owed to the next filing.

use std::path::Path;

// The recorded plan reviews' rows no hand-in owns written into `tree`'s ledger; "" where the write ran, else its line.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
pub fn written(tree: &Path) -> String {
    use l7r_gate_reviews::reviews::ledger_passes::{cli, Env};
    let ledger = tree.join(l7r_records::ledger::folder::DIR);
    let args = [
        "--write-plan-reviews".to_owned(),
        "--ledger".to_owned(),
        ledger.to_string_lossy().into_owned(),
    ];
    let mut env = Env::of_process();
    if std::env::var_os("L7R_GATE_TREE").is_none() {
        env.tree = tree.to_path_buf();
    }
    env.cwd = tree.to_path_buf();
    let said = cli(&args, &env);
    if said.code == 0 {
        return String::new();
    }
    format!(
        "file-staged: the plan reviews' ledger rows could not be written: {}\n",
        format!("{}{}", said.stdout, said.stderr).trim()
    )
}

// THE LANDING FILES BY THE FILING'S OWN ROUTE (486 T09; plan D7, FR-008's "the normal filing route"): the commit `head`, made in the
// scratch tree `scratch` on `staging`'s tip by `land`'s `rows_filed.rs` (the rows owed for hand-ins made before T09), brought
// under `staging` by steps 3 and 4 - [`super::filed_aside`]'s md-size bar, merge, task-id and coverage stops, its swap and its one
// retry constant `TAKE_TRIES` - never a ref the landing moves itself. `None` where `staging` took it whole, else the stop's words.
// A HOLD-BACK IS A STOP (486 T26): a directory [`super::held`] holds back (468 T13: no FAITHFUL spec, what closing owes) is named,
// with the rest `staging` took where it moved - `staging` holds nothing of the held part, and the scratch tree that held it is
// removed with its kept ref, so a `None` there said the rows filed and lost them.
pub fn file_rows(scratch: &Path, head: &str) -> Result<Option<String>, String> {
    let (done, _) = super::filed_aside(scratch, head, None, super::Door::Clone)?;
    Ok(match done {
        Err(stop) => Some(stop.said().join("; ")),
        Ok(d) if d.held.is_empty() => None,
        Ok(d) => Some(format!(
            "held back: {} - {}",
            super::held::Held::said_all(&d.held),
            if d.from == d.to {
                "staging took nothing of it".to_owned()
            } else {
                format!(
                    "staging took nothing of it, the rest filed onto staging {}",
                    super::short(&d.to)
                )
            }
        )),
    })
}

#[cfg(test)]
mod tests;
