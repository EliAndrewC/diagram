//! THE LANE'S LINT HEAD START (feature 468 T73): before the lane asks a fix-up builder for a batch's lint or format reds, it runs
//! `make lint-fix` over those crates in the batch's own tree - clippy's machine fixes, then the format - and keeps what they changed as
//! ONE commit on the batch as carried, at [`KEPT`]`<batch>` (the lane crate's `runner/run/fixup/head.rs`), with one [`EVENT`] line on
//! the lane's log. The fix-up's builder takes it first by `git cherry-pick -n <sha>` and is asked only for what is still red. WHY: the
//! GM ruled that builders do not lint (specs/462-efficiency-backlog/request.md lines 93 and 108), and every develop-to-main batch
//! from lane-84 to lane-93 went red on lint at attempt 1, each costing a fix-up builder 30 to 75 minutes.
//!
//! Read here for the brief (`make builder-brief KIND=fixup REPAIR=r<n>`), as 468 T60 reads a folded fix-up's commit: the last
//! [`EVENT`] line naming the fix-up, offered while the ref still holds its commit - the batch's end deletes it.

use std::path::Path;

use serde_json::Value;

/// The lane log's event of a lint head start made for a fix-up.
pub const EVENT: &str = "linted";
/// Where the head start is kept, its batch after it.
pub const KEPT: &str = "refs/l7r/fixup-lint/";

/// The lane's lint head start for a fix-up: the commit its builder takes first, and the crates it fixed.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Linted {
    /// The commit to cherry-pick, full.
    pub commit: String,
    /// The crates `make lint-fix` ran over, by directory.
    pub crates: Vec<String>,
}

impl Linted {
    /// The command its builder runs first in its tree.
    #[must_use]
    pub fn pick(&self) -> String {
        format!("git cherry-pick -n {}", self.commit)
    }
}

/// The head start made for fix-up `id` among the lane's `lines`, under the git common directory `common`: the last [`EVENT`] line
/// naming it whose ref still holds its commit; none where there is no such line or the ref moved or went.
#[must_use]
pub fn of(common: &Path, lines: &[Value], id: &str) -> Option<Linted> {
    let line = lines
        .iter()
        .rev()
        .find(|l| l["event"] == EVENT && l["repair"] == id)?;
    let commit = line["commit"].as_str()?;
    let batch = line["batch"].as_str()?;
    // its start retried (462 T647)
    let out = crate::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args([
                "rev-parse",
                "-q",
                "--verify",
                &format!("{KEPT}{batch}^{{commit}}"),
            ]),
    )
    .ok()?;
    (String::from_utf8_lossy(&out.stdout).trim() == commit).then(|| Linted {
        commit: commit.to_owned(),
        crates: line["crates"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
    })
}

#[cfg(test)]
mod tests;
