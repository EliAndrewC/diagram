// The ledger rows of the session's plan reviews, written by its filing. A builder's plan reviews ride in its hand-in (`hand_in/rows.rs`).
// The session's own - a block review, a ticked or withdrawn task's - have no hand-in, so `make file-staged` writes them here before
// step 2 gathers the clone's changes, and they go into the filing's commit as a session's hand-written rows do. An open task's plan
// review is left to its own hand-in (`reviews`' `ledger_passes/left.rs`). A write that cannot run does not stop the filing: its words
// are said, and the rows stay owed to the next one.

use std::path::Path;

use super::super::branches::STAGING;
use super::super::must;
use super::super::process_refs::refreshed;

// The recorded plan reviews' rows no hand-in owns written into `tree`'s ledger; "" where the write ran, else its line; the
// passes are priced from the transcripts under `home`.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
pub fn written(tree: &Path, home: &str) -> String {
    use karo_gate_review_ledger::reviews::ledger_passes::{cli, Env};
    let ledger = tree.join(karo_records::ledger::folder::DIR);
    let args = [
        "--write-plan-reviews".to_owned(),
        "--ledger".to_owned(),
        ledger.to_string_lossy().into_owned(),
    ];
    let said = cli(&args, &Env::in_tree(tree, home));
    if said.code == 0 {
        return String::new();
    }
    format!(
        "file-staged: the plan reviews' ledger rows could not be written: {}\n",
        format!("{}{}", said.stdout, said.stderr).trim()
    )
}

// The commit `head`, made in the scratch tree `scratch` on `staging`'s tip by a landing (`land_run`'s `rows_filed.rs`, `pool_filed.rs`
// and `carry_filed.rs`), brought under `staging` by steps 3 and 4: the landing files by the filing's own route, with its stops and its
// swap ([`super::filed_aside`]), and never moves the ref itself. `None` where `staging` took it whole, else the stop's words.
//
// A directory [`super::held`] holds back is a stop too, named with what `staging` took of the rest. `staging` has nothing of the held
// part, and the scratch tree that holds it is removed, so a `None` there would say that the rows were filed and lose them.
//
// The lists of the decisions the commit touches are written again first, in a commit atop it: a ledger row may name one.
// PROCESS: LANDING_WRITES_NO_TRACKED_FILE.landing_tree_put_back
pub fn file_rows(scratch: &Path, head: &str) -> Result<Option<String>, String> {
    must(scratch, &["checkout", "-q", "--detach", head])?;
    refreshed(scratch, STAGING, "by the landing's filing")?;
    let head = must(scratch, &["rev-parse", "HEAD"])?;
    let (done, _) = super::filed_aside(scratch, &head, None, super::Door::Clone)?;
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
pub mod tests;
