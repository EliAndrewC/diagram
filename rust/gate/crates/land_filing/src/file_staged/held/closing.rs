// A closing held where it is filed: a feature directory the filing would put on `staging` reading closed (its tasks all ticked, or a
// closing status word) while it owes what closing owes (its report, a carried measurement, its implementation check, an open arbiter
// tooling fix). A closing report is spec-only, so it would reach `develop` unasked, and the closing check would first be asked by the
// lane's push, which refuses the whole batch with nothing to eject.
//
// The judgment is the push's own: `cohort`'s [`closing_owed`], the state and reasons `close-check --push` asks, with the claims crate's
// implementation check. It is asked only of a touched directory that reads closed in the filing's scratch copy. One that reads closed
// only by its box for the GM's review reads so only where its close check passes, so it owes nothing. The judgment is made in a detached
// worktree of the commit `staging` would move to, since the implementation check reads the code's claims and the feature's commits, which
// the scratch copy of the spec directories does not hold. Adding a worktree of the whole repository takes seconds (3.4 s measured), and
// only a filing that closes a feature pays it.
// PROCESS: LANDING_TAKES_FINISHED_WORK.filing_holds_back

use std::path::{Path, PathBuf};

use l7r_gate_cohort::close_check::closing_owed;
use l7r_records::features::state_given_vocabulary;

use super::super::super::common_dir;
use super::super::must;
use super::Held;

// Each of `dirs` (`specs/<feature>`, written under `scratch` as `to` has them) that reads closed and owes what closing owes,
// judged in a worktree of `to`, with the push's reasons.
pub fn held(tree: &Path, to: &str, scratch: &Path, dirs: &[String]) -> Result<Vec<Held>, String> {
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
    super::super::super::scratch_tree::gone(tree, &at);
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
