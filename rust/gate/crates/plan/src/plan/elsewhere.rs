// The tree that holds a reviewed text. A reviewer that records its verdict from the session clone, where a worktree task's section is still
// the template, is refused on a digest mismatch. The refusal looks in the clone's other trees (`git worktree list` names the clone and
// every worktree made from it) and names the one whose plan holds the reviewed text, with the command to record it there. It runs only on a
// refusal, so a recording that matches costs nothing more.

use std::path::{Path, PathBuf};
use std::process::Command;

use karo_records::features::review_record::PLAN_REVIEW;

use super::record::REVIEWER;

// Every tree `git worktree list` names from `root`, `root` itself and a tool's own trees left out.
pub(super) fn trees(root: &Path) -> Vec<PathBuf> {
    let here = std::fs::canonicalize(root).ok();
    let mut asked = Command::new("git");
    asked
        .arg("-C")
        .arg(root)
        .args(["worktree", "list", "--porcelain"]);
    let listed = karo_os::spawn::output(&mut asked)
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    listed
        .lines()
        .filter_map(|l| l.strip_prefix("worktree "))
        .map(PathBuf::from)
        .filter(|t| std::fs::canonicalize(t).ok() != here)
        // a tool's own tree under a git directory (a filing's standing one, 511 T29) is nobody's to record in
        .filter(|t| !t.components().any(|c| c.as_os_str() == ".git"))
        .collect()
}

// The first of `trees` whose plan of `feature`, in either specs layout, answers `holds`.
pub(super) fn holding(
    trees: &[PathBuf],
    feature: &str,
    holds: &dyn Fn(&str) -> bool,
) -> Option<PathBuf> {
    trees.iter().find_map(|t| {
        // The whole plan, its rolled-over parts too.
        let dir = karo_records::features::lookup::dir_named(t, feature)?;
        super::once::read(&dir.join("plan.md"))
            .filter(|p| holds(p))
            .map(|_| t.clone())
    })
}

// What a digest refusal adds: the tree that holds the reviewed text and the command to record there (`form`: `TASK=T07`,
// `BLOCKS=1`), or nothing where no other tree holds it.
pub(super) fn hint(spec_dir: &Path, form: &str, holds: &dyn Fn(&str) -> bool) -> String {
    let feature = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let root = &karo_records::features::lookup::place_of(spec_dir).0;
    let n = feature.split('-').next().unwrap_or("");
    let by = if form.starts_with("TASK=") {
        PLAN_REVIEW
    } else {
        REVIEWER
    };
    holding(&trees(root), &feature, holds).map_or_else(String::new, |t| {
        format!(
            "; the text reviewed is in {} - record it there: make -C {} plan-verdict F={n} {form} FILE=<the same file> AS={by} (451 T257)",
            t.display(),
            t.display()
        )
    })
}

#[cfg(test)]
mod tests;
