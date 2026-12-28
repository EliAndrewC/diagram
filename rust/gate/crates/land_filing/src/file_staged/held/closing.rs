// A closing held where it is filed: a feature directory the filing would put on `staging` reading closed (its tasks all ticked, or a
// closing status word) while it owes what closing owes (its report, a carried measurement, its implementation check, an open arbiter
// tooling fix). Unasked here, it would hold the promotion or, laid straight onto `develop`, the lane's push, which
// refuses the whole batch with nothing to eject. A closing no filing brought (a hand-in's, by a status line) is asked by the promotion
// ([`turned`]).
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

use super::{stood_at, touched, written_before, Held, TempDir};

// Each of `dirs` (`specs/open/features/<feature>`, written under `scratch` as `to` has them) that reads closed and owes what closing owes,
// judged in a worktree of `to`, with the push's reasons.
pub fn held(tree: &Path, to: &str, scratch: &Path, dirs: &[String]) -> Result<Vec<Held>, String> {
    let mut closed = Vec::new();
    for dir in dirs {
        if state_given_vocabulary(&scratch.join(dir))? == "closed" {
            closed.push(dir.clone());
        }
    }
    // a feature `to` has in the other folder is not at `dir` there, and the check would find nothing to ask
    let stood = stood_at(tree, to, &closed);
    closed.retain(|d| stood.contains(d));
    Ok(owing(tree, to, &closed)?
        .into_iter()
        .map(|(dir, reasons)| Held {
            dir,
            why: format!(
                "what closing owes (feature 375), as the push would refuse it: {}",
                reasons.join("; ")
            ),
        })
        .collect())
}

// Each of `closed` (directories that read closed at `to`) that owes, with the push's reasons, judged in a worktree of `to`; no worktree
// is taken where none is named.
fn owing(tree: &Path, to: &str, closed: &[String]) -> Result<Vec<(String, Vec<String>)>, String> {
    if closed.is_empty() {
        return Ok(Vec::new());
    }
    let aside = super::super::super::scratch_tree::standing(tree, to)?;
    let at = aside.at();
    let found = closing_owed(
        at,
        &closed.iter().map(|d| at.join(d)).collect::<Vec<PathBuf>>(),
        l7r_gate_claims::claims::impl_check::missing_each_committed,
    );
    Ok(found?
        .into_iter()
        .map(|(d, reasons)| {
            let dir = d.strip_prefix(at).unwrap_or(&d);
            (dir.to_string_lossy().into_owned(), reasons)
        })
        .collect())
}

// A feature a batch turned to closed that owes what closing owes.
#[derive(Debug, PartialEq, Eq)]
pub struct Turned {
    // Its directory, `specs/open/features/<feature>`.
    pub dir: String,
    // The commit of the batch that closed it.
    pub change: String,
    // The push's reasons.
    pub reasons: Vec<String>,
}

// Each feature directory that reads closed at `to`, did not at `from`, and owes what closing owes. `chain` is the batch's commits after
// `from`, oldest first, `to` the last. The change named is the first of the commits up to `to` at which the directory reads closed
// without a break, so a feature closed, reopened and closed again names its last closing.
//
// # Errors
//
// Where git cannot read a commit, or what the check raised.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks
pub fn turned(tree: &Path, from: &str, to: &str, chain: &[String]) -> Result<Vec<Turned>, String> {
    // a feature moved between the two folders is touched in both, and is asked where it stands
    let mut dirs = touched(tree, from, to)?;
    let stood = stood_at(tree, to, &dirs);
    dirs.retain(|d| stood.contains(d));
    let now = closed_at(tree, to, &dirs)?;
    let was = closed_at(tree, from, &now)?;
    let new: Vec<String> = now.into_iter().filter(|d| !was.contains(d)).collect();
    let mut out = Vec::new();
    for (dir, reasons) in owing(tree, to, &new)? {
        let mut change = to;
        for c in chain.iter().rev() {
            if closed_at(tree, c, std::slice::from_ref(&dir))?.is_empty() {
                break;
            }
            change = c;
        }
        out.push(Turned {
            change: change.to_owned(),
            dir,
            reasons,
        });
    }
    Ok(out)
}

// Those of `dirs` that read closed at the commit `at`, one that stood in the other folder there read from it.
fn closed_at(tree: &Path, at: &str, dirs: &[String]) -> Result<Vec<String>, String> {
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let scratch = TempDir::new("closed-at");
    let root = scratch.path();
    written_before(tree, at, dirs, &[], root)?;
    let mut closed = Vec::new();
    for dir in dirs {
        let d = root.join(dir);
        if d.is_dir() && state_given_vocabulary(&d)? == "closed" {
            closed.push(dir.clone());
        }
    }
    Ok(closed)
}
