// WHAT WAITS (494 T35, moved down from `wake.rs` and `lane_watch/src/wake/promotion.rs`): the hand-ins on the lane no batch has taken, and the changes
// `staging` holds that `develop` does not.

use std::path::Path;

use crate::git::git;
use crate::log::{self, HandIn};

// The hand-ins on the lane of `common` that wait, read as `make lane` reads them (`lane.rs`'s `status`): the pool's log, the hand-in
// refs (a done ref or a task branch) and the lane's log, then `origin/main` asked only of the waiting ones (a hand-in it holds, or whose every task it ticks, has landed:
// `log::landed_on`, 461 T79), so a poll with
// nothing waiting walks no history.
#[must_use]
pub fn waiting_on(common: &Path) -> Vec<HandIn> {
    let pool = crate::log::pool(common);
    let all = log::hand_ins(&pool);
    if all.is_empty() {
        return all;
    }
    // kept by a done ref or a task branch (463 T156), a read that failed none as before
    let refs = l7r_shared::task_refs::commits(common).unwrap_or_default();
    // `origin/main` not yet asked: a hand-in it holds reads as waiting here, and is dropped below (the Stop rule's assembly, 461 T63)
    let lane = log::read(common);
    let waiting = l7r_shared::lane_log::waiting_unasked(&all, &refs, &lane);
    if waiting.is_empty() {
        return waiting;
    }
    let on_main = log::landed_on(common, "origin/main", &waiting, &lane);
    waiting
        .into_iter()
        .filter(|h| !on_main.contains(&h.commit))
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
