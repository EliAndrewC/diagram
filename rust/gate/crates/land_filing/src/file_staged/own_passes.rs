// The session's own check passes, asked at its filing. A lane batch and a hand-in leave a pass tied to no open task to the session
// (`reviews`' `ledger_passes/left.rs`), and the session pushes nothing: its filing is the one stop it runs itself. So `make file-staged
// MSG=` in the coordinator's tree is refused, nothing committed, while such a pass has no ledger row.
//
// - Only a pass older than [`FILING_WAIT_DAYS`] refuses. A page session or a tier-cycle still at work writes its own passes' rows at its
//   end, and a row the session wrote before that would stand in the ledger twice.
// - It is asked after `plan_rows.rs` has written the recorded plan reviews' rows, and the rows that answer it are committed by the filing
//   itself, being the coordinator's own files.
// - A filing that commits nothing (`COMMITTED=1`), a tick, the pages queue and a paperwork dispatch's tree are not asked: the hand that
//   runs them does not know what was done about the session's passes.
// - The escape is the push's, `LEDGER_ROWS_OK="<reason>"` in the filing's environment, held to the reason floor and logged at each use,
//   accepted or not.

use std::path::Path;

use karo_gate_review_ledger::reviews::ledger_passes::{cli, Env};
use karo_os::log::Entry;

// The days a pass is left to whatever ran it before the session's filing refuses on it. The day is a GUESS.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
const FILING_WAIT_DAYS: u32 = 1;

// Why the filing of `tree` stops on the session's own passes, none where it does not; `escape` is `LEDGER_ROWS_OK`'s value and `log` the
// guard log's directory; the passes are priced from the transcripts under `home`.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
pub(super) fn refusal(tree: &Path, home: &str, escape: &str, log: &Path) -> Option<String> {
    if karo_gate_task_base::paperwork_tree::of(tree).is_some() {
        return None;
    }
    let before = days_ago(FILING_WAIT_DAYS);
    let owed = owed(tree, home, &before)?;
    if karo_base::escape::enough(escape) {
        // ESCAPE RECORDED HERE: LEDGER_ROWS_OK as filing
        record(log, "escaped", escape, "ledger-rows-ok");
        return None;
    }
    let mut why = format!("check passes tied to no open task, dated before {before}, have no ledger row - write them and file again, which commits the rows: make ledger-owed BEFORE={before} WRITE=\"<where you recorded what you did>\"\n{owed}");
    if escape.trim().is_empty() {
        record(log, "blocked", &before, "session-passes-owed");
    } else {
        record(log, "blocked", escape, "LEDGER_ROWS_OK-no-reason");
        why.push_str("LEDGER_ROWS_OK needs a REASON: two words and eight characters, saying why these passes are filed without their rows");
    }
    Some(why.trim_end().to_owned())
}

// What `ledger-owed` says of the session's passes dated before `before`, or why it could not be asked; none where none is owed.
fn owed(tree: &Path, home: &str, before: &str) -> Option<String> {
    let ledger = tree.join(karo_records::ledger::folder::DIR);
    let at = ledger.to_string_lossy();
    let args = [
        "--refuse", "--filing", "--brief", "--before", before, "--ledger", &at,
    ]
    .map(str::to_owned);
    let said = cli(&args, &Env::in_tree(tree, home));
    (said.code != 0).then_some(said.stderr)
}

// The local date `days` before today, as the pass log dates a pass.
fn days_ago(days: u32) -> String {
    let done = std::process::Command::new("date")
        .args(["-d", &format!("{days} days ago"), "+%F"])
        .output();
    done.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// One use of the stop in the guard log, `event` `blocked` or `escaped`.
fn record(log: &Path, event: &str, detail: &str, rule: &str) {
    let entry = Entry {
        guard: "file-staged",
        event,
        detail,
        rule,
        context: None,
        input: &serde_json::Value::Null,
        session_name: "",
    };
    let _ = karo_os::log::write_at(log, &entry, std::time::SystemTime::now());
}

#[cfg(test)]
mod tests;
