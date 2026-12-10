//! A FIX-UP'S HEAD START (feature 468 T60): the superseded fix-ups the lane FOLDED into it (468 T58, the lane's
//! `runner/run/fixup/fold.rs`; the land crate's `land::folded`), each with the commit it was answered with, which the fix-up's builder
//! takes first by `git cherry-pick -n <sha>`. Until T60 only the lane's `owed` line named it, so the session had to relay it by hand;
//! the brief (`make builder-brief KIND=fixup REPAIR=r<n>`) now prints it from these.
//!
//! Read from the lane's log alone: each [`EVENT`] line whose `into` is the fix-up. Its commit is a head start where the fold PARKED
//! it (`parked` names the done refs it moved) - a commit no done ref held at the fold was carried already, its work on `develop` or
//! on its way, and picking it again would only conflict. A fold made while its builder still worked has no commit; that builder's
//! later hand-in is parked at [`KEPT`]`<batch>` (the land crate's `hand_in/fixup/ended.rs`), so the ref is read instead.

use std::path::Path;

use serde_json::Value;

/// The lane log's event of a fix-up folded into the next one (a copy of the land crate's `land::folded::EVENT`: this crate is under
/// it; the lane crate's `repairs/tests.rs` pins the two equal).
pub const EVENT: &str = "folded";
/// Where a folded fix-up's commit is parked, its batch after it (a copy of the land crate's `land::folded::KEPT`, pinned alike).
pub const KEPT: &str = "refs/l7r/fixup-ended/";

/// One superseded fix-up folded into a fix-up, and the commit its builder takes first.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Folded {
    /// The superseded fix-up's id, `r<n>`.
    pub repair: String,
    /// Its batch, the lane ended as superseded.
    pub batch: String,
    /// The commit to cherry-pick, full.
    pub commit: String,
}

impl Folded {
    /// The command its builder runs first in its tree.
    #[must_use]
    pub fn pick(&self) -> String {
        format!("git cherry-pick -n {}", self.commit)
    }
}

/// The fix-ups folded into fix-up `id` among the lane's `lines`, under the git common directory `common`, in the order folded, each
/// with a commit to take (the module's doc); one with none to take is left out.
#[must_use]
pub fn into(common: &Path, lines: &[Value], id: &str) -> Vec<Folded> {
    lines
        .iter()
        .filter(|l| l["event"] == EVENT && l["into"] == id)
        .filter_map(|l| {
            let batch = l["batch"].as_str()?;
            let parked = l["parked"].as_array().is_some_and(|p| !p.is_empty());
            let commit = match l["commit"].as_str() {
                Some(c) => parked.then(|| c.to_owned())?,
                None => kept(common, batch)?,
            };
            Some(Folded {
                repair: l["repair"].as_str().unwrap_or_default().to_owned(),
                batch: batch.to_owned(),
                commit,
            })
        })
        .collect()
}

/// The commit a late hand-in of `batch`'s folded fix-up was parked at, none where no such ref stands.
fn kept(common: &Path, batch: &str) -> Option<String> {
    // its start retried (462 T647)
    let out = crate::spawn::output(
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
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !sha.is_empty()).then_some(sha)
}

#[cfg(test)]
mod tests;
