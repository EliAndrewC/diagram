//! AN INTEGRATE REPAIR'S REST (461 T102): where a change before the last stops its handout in conflict, the changes after it are
//! not applied - `git cherry-pick -n` picks nothing over unmerged paths - but named, one command a line in the tree's git
//! directory, for the builder to run in order once the conflict is resolved and added, each `--stacked` over what the earlier left
//! staged. The block names the file (`make builder-brief`'s repair line); every handout that builds clears it first, so a stale one
//! never names another repair's changes.
//!
//! THE HAND-IN ASKS IT (461 T193): every change of the rest is logged `builds-on`, so the one done supersedes its ref whether or not
//! the builder ran its line - a builder who resolved the first conflict and skipped the rest handed in a commit that dropped those
//! changes and deleted their done refs. So while the file stands, a change it names one of whose files outside `specs/` the tree
//! leaves unchanged against HEAD refuses the hand-in ([`unapplied`]); a change left out on purpose is the file removed, said in MSG.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_shared::builder_queue::repairs;

use crate::builder_tree;

/// The file's name in the tree's git directory.
const REST: &str = "l7r-rest";

/// Where `tree`'s rest is written.
///
/// # Errors
///
/// Git could not name the tree's git directory ([`builder_tree::tree_git_dir`]).
pub(crate) fn path(tree: &Path) -> Result<PathBuf, String> {
    Ok(builder_tree::tree_git_dir(tree)?.join(REST))
}

/// `tree`'s rest removed, where one stands.
pub(super) fn clear(tree: &Path) {
    if let Ok(at) = path(tree) {
        let _ = std::fs::remove_file(at);
    }
}

/// The refusal of a hand-in from `tree` while its rest stands and a change it names is not in the tree (the module's doc):
/// `changed`, the tree's paths against HEAD. None where no rest stands or every change is there.
pub(super) fn unapplied(tree: &Path, changed: &[(String, String)]) -> Option<String> {
    // no git directory named: the hand-in's own ask of it (`unfit`) has refused already
    let at = path(tree).ok()?;
    let lines = std::fs::read_to_string(&at).ok()?;
    let held = |f: &str| changed.iter().any(|(_, p)| p == f);
    for line in lines.lines().filter(|l| !l.trim().is_empty()) {
        let sha = line.rsplit_once("COMMIT=").map_or(line, |(_, s)| s).trim();
        let (_, files, _) = super::git(
            tree,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", sha],
        );
        let missing: Vec<&str> = files
            .lines()
            .filter(|f| !f.is_empty() && !f.starts_with("specs/") && !held(f))
            .collect();
        if !missing.is_empty() {
            return Some(format!("builder-done: refused - nothing done: the integrate repair's rest {} stands and its change {} is not in the tree ({} unchanged): its done would supersede the change's ref and drop it. Run each line of the file in {} in order (`{line}`), resolve and `git add`, then run this again; a change left out on purpose: remove the file and say why in MSG's Decisions\n", at.display(), sha.get(..10).unwrap_or(sha), missing.join(", "), tree.display()));
        }
    }
    None
}

/// The `rest` of `shas` written for `tree`, one `make carry-stacked` line a change (`repairs::rest_line`: the no-commit carry's
/// door, stacked, through make - the binary's own line is refused by the make-only guard); what to say of it.
pub(crate) fn write(tree: &Path, rest: &[String]) -> String {
    let lines = rest.iter().fold(String::new(), |mut all, sha| {
        let _ = writeln!(all, "{}", repairs::rest_line(sha));
        all
    });
    let short: Vec<&str> = rest.iter().map(|s| s.get(..10).unwrap_or(s)).collect();
    let mut said = String::new();
    let at = match path(tree) {
        Ok(at) => at,
        Err(e) => {
            let _ = writeln!(said, "builder-tree: not applied yet, and not written ({e}) - once the conflict is resolved and added, run in the tree in order:\n{lines}", );
            return said;
        }
    };
    let _ = std::fs::write(&at, lines);
    let _ = writeln!(said, "builder-tree: not applied yet, to apply stacked once the conflict is resolved and added: {} ({}) - one line a change, run in the tree in order", at.display(), short.join(" "));
    said
}
