//! A CLOSING HELD WHERE IT IS FILED (477 T34): a feature directory the filing would put on `staging` reading closed (its tasks all
//! ticked, or a closing status word) while it owes what closing owes (feature 375: its report, a carried measurement, its
//! implementation check, an open arbiter tooling fix). On 2026-12-07 449's closing report (5ddc212fa2) went spec-only through
//! `make file-staged` and onto `develop`, and the closing check was first asked by lane-254's push (`push-checks`' `closing` row),
//! which refused the whole batch, nothing ejected, the lane stopped - "a row naming no change of the batch".
//!
//! The judgment is the push's own: `cohort`'s [`closing_owed`], the state and reasons `close-check --push` asks, the implementation
//! check the claims crate's. It is asked only of a touched directory that reads closed in the filing's scratch copy (a directory
//! that reads closed only by the GM-box arm reads so only where its close check passes, so it owes nothing), and then in a
//! detached worktree of the commit `staging` would move to - the implementation check reads the code's claims and the feature's
//! commits, which the scratch copy of the spec directories does not hold. The worktree is made and removed here, a closing filing's
//! cost alone (3.4 s to add one on the repository of 2026-12-06, 23,403 files).

use std::path::{Path, PathBuf};

use l7r_gate_cohort::close_check::closing_owed;
use l7r_shared::speckit::state_given_vocabulary;

use super::super::super::take_main::common_dir;
use super::super::super::unfinished::git;
use super::super::must;
use super::Held;

/// Each of `dirs` (`specs/<feature>`, written under `scratch` as `to` has them) that reads closed and owes what closing owes,
/// judged in a worktree of `to`, with the push's reasons.
pub(super) fn held(
    tree: &Path,
    to: &str,
    scratch: &Path,
    dirs: &[String],
) -> Result<Vec<Held>, String> {
    let mut closed = Vec::new();
    for dir in dirs {
        if state_given_vocabulary(&scratch.join(dir))? == "closed" {
            closed.push(dir.clone());
        }
    }
    if closed.is_empty() {
        return Ok(Vec::new());
    }
    let at = common_dir(tree)?.join(format!("l7r-file-staged-closing-{}", std::process::id()));
    let place = at.to_string_lossy().into_owned();
    must(tree, &["worktree", "add", "-q", "--detach", &place, to])?;
    let found = closing_owed(
        &at,
        &closed.iter().map(|d| at.join(d)).collect::<Vec<PathBuf>>(),
        l7r_gate_claims::claims::impl_check::missing_each,
    );
    let _ = git(tree, &["worktree", "remove", "--force", &place]);
    Ok(found?
        .into_iter()
        .map(|(d, reasons)| Held {
            dir: d
                .strip_prefix(&at)
                .unwrap_or(&d)
                .to_string_lossy()
                .into_owned(),
            why: format!(
                "what closing owes (feature 375), as the push would refuse it: {}",
                reasons.join("; ")
            ),
        })
        .collect())
}
