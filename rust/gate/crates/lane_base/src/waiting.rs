// What waits: the hand-ins on the lane that no batch has taken, and the changes `staging` holds that `develop` does not.

use std::path::Path;

use crate::git::git;
use crate::log::{self, HandIn};

// The hand-ins on the lane of `common` that wait, read as `make lane` reads them. `origin/main` is asked only of those the logs
// and refs already read as waiting, so a poll with nothing waiting walks no history.
// NAMES MAIN: the validation tier, which lands develop on main
#[must_use]
pub fn waiting_on(common: &Path) -> Vec<HandIn> {
    // the Stop's own reading, which keeps the hand-ins folded and parses only the lane's lines that its rules read: the wait asks this
    // at every poll, and both logs parsed whole took over 200 MB each time
    let r = karo_lane::lane_wake::Reading::new(common.to_path_buf());
    // `origin/main` is not asked yet: a hand-in it holds reads as waiting here, and is dropped below
    let waiting = r.waiting();
    if waiting.is_empty() {
        return Vec::new();
    }
    let on_main = log::landed_on(common, "origin/main", waiting, r.lane());
    waiting
        .iter()
        .filter(|h| !on_main.contains(&h.commit))
        .cloned()
        .collect()
}

// A change `staging` holds that `develop` does not: its sha, commit time (seconds) and subject.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub sha: String,
    pub at: f64,
    pub subject: String,
}

// `develop`'s tip and the first-parent chain `develop..staging` under `common`, oldest first; none where either branch is missing.
#[must_use]
pub fn ahead(common: &Path) -> Option<(String, Vec<Change>)> {
    let develop = git(
        common,
        &["rev-parse", "-q", "--verify", "refs/heads/develop^{commit}"],
    )?;
    let range = "refs/heads/develop..refs/heads/staging";
    let chain = git(
        common,
        &[
            "log",
            "--first-parent",
            "--reverse",
            "--format=%H%x09%ct%x09%s",
            range,
            "--",
        ],
    )?;
    let changes = chain
        .lines()
        .filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            let (sha, at, subject) = (
                f.next()?,
                f.next()?.parse().ok()?,
                f.next().unwrap_or_default(),
            );
            Some(Change {
                sha: sha.to_owned(),
                at,
                subject: subject.to_owned(),
            })
        })
        .collect();
    Some((develop.trim().to_owned(), changes))
}

#[cfg(test)]
mod tests;
