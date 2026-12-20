// A CARRY OR KNOWN DRIFT ON `staging` ANSWERS THE GATE (486 T25; plan D7, spec FR-008): the landing writes no tracked file onto main,
// so the carries and the known drifts its first pass and its claims wait record are filed onto `staging` (`land`'s
// `carry_filed.rs`), reaching main with the next batch. The claims gate the landing re-runs reads them there beside its own tree's:
// a carry's row in `staging`'s `claims-carried.jsonl` whose task `staging`'s tasks.md holds open, a known drift's row in any
// `gm-review.jsonl` of `staging`, as `reviews`' `ledger_passes/on_staging.rs` reads the ledger, else the wait re-met its own
// `carry:` refusal. A repository with no `staging` reads nothing here.

use std::path::Path;
use std::process::Command;

// The ref read.
const STAGING: &str = "refs/heads/staging";

// `staging`'s whole tasks.md (its rolled-over parts too) and carry record of the feature directory `d` names; "" for each it lacks.
pub(super) fn carried(d: &Path) -> (String, String) {
    let read = |rel: &str| {
        let text = git(d, &["show", &format!("{STAGING}:./{rel}")]);
        (!text.is_empty()).then_some(text)
    };
    let tasks = l7r_records::features::archive::tasks_parts::full_with(&read);
    (tasks, read(super::RECORD).unwrap_or_default())
}

// The text of each feature's `gm-review.jsonl` on `staging`, in either layout (498 T04), in the repository `root` stands in.
pub(super) fn gm_reviews(root: &Path) -> Vec<String> {
    git(
        root,
        &["ls-tree", "-r", "--name-only", STAGING, "--", "specs"],
    )
    .lines()
    .filter(|f| l7r_records::features::lookup::read(f).is_some_and(|r| r.file == "gm-review.jsonl"))
    .map(|f| git(root, &["show", &format!("{STAGING}:{f}")]))
    .collect()
}

// `git -C <at> <args>`'s stdout, "" where it fails.
fn git(at: &Path, args: &[&str]) -> String {
    Command::new("git")
        .arg("-C")
        .arg(at)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
