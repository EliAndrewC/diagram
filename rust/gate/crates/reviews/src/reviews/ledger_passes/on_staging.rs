// A row on `staging` answers a landing's refusal. A landing writes no ledger row onto main: a hand-in carries its own rows, and the
// landing files onto `staging` only the rows of a task whose hand-in wrote none, from where they reach main with the next batch. So
// a `--refuse` that is a landing's (`--landing <feature dir>`) or the lane's (`left/lane.rs`) counts a pass as written where its
// row stands in the ledger of `staging`'s tip: the row is in the record, on its way to main. A push that is not the lane's names no
// landing, and is refused on what its own tree's ledger lacks.

use std::path::Path;
use std::process::Command;

use super::{settle, Pass};

// The ref whose ledger is read.
const STAGING: &str = "refs/heads/staging";

// The passes of `owed` still owed once `staging`'s ledger in `repo` is read; `owed` itself where `repo` has no `staging`.
//
// # Errors
//
// A pass with no `wall` or `tokens`, as in [`settle::unanswered`].
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.staging_row_counts
pub fn still_owed(owed: Vec<Pass>, repo: &Path) -> Result<Vec<Pass>, String> {
    if owed.is_empty() {
        return Ok(owed);
    }
    let dir = l7r_records::ledger::folder::DIR;
    let names = git(
        repo,
        &["ls-tree", "--name-only", STAGING, &format!("{dir}/")],
    );
    let text: String = names
        .lines()
        .filter(|f| l7r_records::ledger::folder::is_ledger(f))
        .map(|f| git(repo, &["show", &format!("{STAGING}:{f}")]))
        .collect::<Vec<_>>()
        .join("\n");
    if text.is_empty() {
        return Ok(owed);
    }
    settle::unanswered(&owed, &text)
}

// `git -C <repo> <args>`'s stdout, "" where it fails.
fn git(repo: &Path, args: &[&str]) -> String {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
