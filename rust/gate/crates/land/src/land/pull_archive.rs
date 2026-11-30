//! A MERGE OF MAIN STOPPED ON A FEATURE'S ARCHIVE, FINISHED BY THE ARCHIVE'S MERGE RULE (464 T133; the rule is
//! `l7r_shared::speckit::archive::merge`): for the merges of main that git runs itself - the pulls of `scripts/sync-with-main.sh`
//! (sync-in's and the push's locked pull), `scripts/land-tooling.sh`'s merge of main, and the lane's bringing of a prefix onto main
//! (`l7r_gate_lane`'s `onto_main`). `l7r-gate land --merge-archive`, run in the stopped tree: each archive index and note resolved and
//! staged, and where nothing else stands unmerged the merge committed. The merges made by the taking's rules (the handout's base, the
//! take into `staging`, the filing, a carry) resolve the archive inside `carry::resolve_all` instead.
//!
//! WHY a step after the merge, not a merge driver: a driver sees one file, and the rule renames the stopped side's part files
//! (`git mv`), which a driver cannot do while git holds the index.

use std::path::Path;

use l7r_gate_core::Reply;

use super::unfinished::{git, lines};

/// The stopped merge in `root` finished: each archive path resolved, with its rule, and the merge committed - or why not (no merge
/// stopped, a path no rule here resolves, a side's index not JSON), the archive paths it could resolve left staged.
///
/// # Errors
/// The reasons above, one line.
pub fn finish(root: &Path) -> Result<Vec<String>, String> {
    let unmerged = lines(&git(root, &["diff", "--name-only", "--diff-filter=U"])?.1);
    if unmerged.is_empty() {
        return Err("no unmerged path - no merge stopped here".to_owned());
    }
    let done = l7r_shared::speckit::archive::merge::resolve(root, &unmerged)?;
    let rest: Vec<&String> = unmerged
        .iter()
        .filter(|p| !done.iter().any(|(d, _)| d == *p))
        .collect();
    if !rest.is_empty() {
        let rest: Vec<&str> = rest.iter().map(|p| p.as_str()).collect();
        return Err(format!(
            "left to the merge's own resolution: {}",
            rest.join(", ")
        ));
    }
    let (rc, out) = git(
        root,
        &["-c", "core.editor=true", "commit", "-q", "--no-edit"],
    )?;
    if rc != 0 {
        return Err(format!(
            "the merge's commit failed: {}",
            lines(&out).join(" | ")
        ));
    }
    Ok(done
        .into_iter()
        .map(|(p, rule)| format!("{p} ({rule})"))
        .collect())
}

/// `l7r-gate land --merge-archive`: exit 0, the merge committed and each path named; 1 where it is not (the merge left as it stands).
pub(super) fn cli(root: &Path) -> Reply {
    let (stderr, code) = match finish(root) {
        Ok(done) => (
            format!(
                "merge-archive: the merge committed; resolved {}\n",
                done.join(", ")
            ),
            0,
        ),
        Err(why) => (format!("merge-archive: not finished - {why}\n"), 1),
    };
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
