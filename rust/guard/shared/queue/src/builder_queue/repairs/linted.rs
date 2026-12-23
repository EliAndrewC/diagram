// THE LANE'S LINT HEAD START: before the lane asks a fix-up builder for a batch's lint or format reds, it runs `make lint-fix` over
// those crates in the batch's own tree - clippy's machine fixes, then the format - and keeps what they changed as ONE commit on the
// batch as carried, at [`KEPT`]`<batch>` (the lane crate's `lane_batch/src/run/fixup/head.rs`), with one [`EVENT`] line on the
// lane's log. The fix-up's builder takes it first by `git cherry-pick -n <sha>` and is asked only for what is still red. Builders
// run no lint before they hand in, so a batch is often red on lint, and most of that a machine can fix.
//
// Read here for the brief (`make builder-brief KIND=fixup REPAIR=r<n>`): the last [`EVENT`] line naming the fix-up, offered while
// the ref still holds its commit - the batch's end deletes it.

use std::path::Path;

use serde_json::Value;

pub use l7r_lane::repair_type::Linted;

// The lane log's event of a lint head start made for a fix-up.
pub const EVENT: &str = "linted";
// Where the head start is kept, its batch after it.
pub const KEPT: &str = "refs/l7r/fixup-lint/";

// The head start made for fix-up `id` among the lane's `lines`, under the git common directory `common`: the last [`EVENT`] line
// naming it whose ref still holds its commit; none where there is no such line or the ref moved or went.
#[must_use]
pub fn of(common: &Path, lines: &[Value], id: &str) -> Option<Linted> {
    let line = lines
        .iter()
        .rev()
        .find(|l| l["event"] == EVENT && l["repair"] == id)?;
    let commit = line["commit"].as_str()?;
    let batch = line["batch"].as_str()?;
    // `l7r_base::spawn` tries a failed start again
    let out = l7r_base::spawn::output(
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
