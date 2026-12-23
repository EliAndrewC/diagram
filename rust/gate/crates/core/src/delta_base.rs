// THE BASE A DELTA IS READ FROM. A check that works out its own delta reads it from the merge base of HEAD with origin/main. At
// a builder's hand-in, or a filing, that base is too far back: the tree stands on `staging`'s commits, ahead of origin/main by
// every batch not yet pushed, so the check would judge all of them with the work and could refuse it for another task's owed
// record or claim. So the caller hands the base its work stands on in [`VAR`] to the gates it runs, and each such check reads
// its delta from that commit where one is named.
//
// A hand-in, a filing and `make builder-checks` narrow a delta so, by the variable for a child process or by [`with`] in their
// own. The landing's own pass hands it empty, so a stray export never narrows what a landing judges.

use std::path::Path;

use crate::record::repo::git;

// The variable a caller names the base in.
pub const VAR: &str = "L7R_DELTA_BASE";

// The commit [`VAR`] names, resolved at `root`; None where it is unset, empty or names no commit there. A base that cannot be read
// never narrows what a check judges: the check falls back to its own merge base.
#[must_use]
pub fn named(root: &Path) -> Option<String> {
    let given = env().filter(|g| !g.trim().is_empty())?;
    let spec = format!("{}^{{commit}}", given.trim());
    Some(
        git(root, &["rev-parse", "--verify", "-q", &spec])
            .trim()
            .to_owned(),
    )
    .filter(|s| !s.is_empty())
}

// THE ONE PLACE THAT SAYS A DELTA'S BASE: the commit [`VAR`] names, else the merge base of HEAD with origin/main, which is
// validation's whole look; empty where there is neither. A check that works out its delta asks here, or asks [`named`] first
// where its own fallback differs, never git alone: a check that did would never read the base handed to it, and would judge
// every commit main lacks for a filing's few lines.
#[must_use]
pub fn of(root: &Path) -> String {
    named(root).unwrap_or_else(|| {
        git(root, &["merge-base", "HEAD", "origin/main"])
            .trim()
            .to_owned()
    })
}

// THE BASE OF WORK NOT YET CHECKED, which a filing hands its checks in [`VAR`]: the base already named, else HEAD's merge base
// with `staging`, since what stands there was checked as it was handed in or filed; None where the repository holds no
// `staging`, and its checks then read [`of`]'s. Validation never asks this: it judges everything main lacks.
#[must_use]
pub fn unchecked(root: &Path) -> Option<String> {
    named(root).or_else(|| {
        let at = git(root, &["merge-base", "HEAD", STAGING]);
        Some(at.trim().to_owned()).filter(|b| !b.is_empty())
    })
}

// `land_base`'s `branches::STAGING`, a crate above this one.
const STAGING: &str = "refs/heads/staging";

// A base GIVEN on this thread, in place of the process's variable: `make land` asks the claims in its own process, which never
// sees the variable it hands its child processes, so the claims door takes the base as an argument and gives it here. An empty
// value given is a base given as none - a landing's own ask - so a stray export never narrows what an in-process call judges.
thread_local! {
    static GIVEN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

fn env() -> Option<String> {
    GIVEN.with(|g| g.borrow().clone()).or_else(process)
}

#[cfg(not(any(test, feature = "testkit")))]
fn process() -> Option<String> {
    std::env::var(VAR).ok()
}

// a test build reads no process variable: each test names its base on its own thread
#[cfg(any(test, feature = "testkit"))]
fn process() -> Option<String> {
    None
}

// `f` run with the base given as `base` on this thread only, in place of [`VAR`]: for the claims door's in-process call and for
// a test. The base given before is restored after, so a call given one inside another leaves the outer one standing.
pub fn with<R>(base: &str, f: impl FnOnce() -> R) -> R {
    let prior = GIVEN.with(|g| g.borrow_mut().replace(base.to_owned()));
    let out = f();
    GIVEN.with(|g| *g.borrow_mut() = prior);
    out
}

#[cfg(test)]
mod tests {
    use super::{named, of, unchecked, with};
    use crate::ci::fixtures::{git, repo};

    #[test]
    fn a_named_commit_is_the_base_and_anything_else_is_none() {
        let dir = repo("delta-base");
        let root: &std::path::Path = &dir;
        let head = git(root, &["rev-parse", "HEAD"]);
        assert_eq!(named(root), None);
        assert_eq!(with("HEAD", || named(root)), Some(head.clone()));
        assert_eq!(with(&format!(" {head}\n"), || named(root)), Some(head));
        assert_eq!(with("  ", || named(root)), None);
        assert_eq!(with("no-such-rev", || named(root)), None);
        // set for the call alone, and an inner base given leaves the outer one standing after it
        assert_eq!(named(root), None);
        let outer = with("HEAD", || (with("", || named(root)), named(root)));
        assert_eq!(outer, (None, Some(git(root, &["rev-parse", "HEAD"]))));
    }
    // main two commits behind, `staging` one: a filing's base is `staging`'s, validation's stays main's, a named one is both.
    #[test]
    fn a_filing_s_base_is_staging_s_and_validation_s_is_main_s() {
        let dir = repo("delta-base-of");
        let root: &std::path::Path = &dir;
        let commit = || {
            git(root, &["commit", "-q", "--allow-empty", "-m", "more"]);
            git(root, &["rev-parse", "HEAD"])
        };
        let main = git(root, &["rev-parse", "origin/main"]);
        assert_eq!(unchecked(root), None);
        let staging = commit();
        git(root, &["update-ref", "refs/heads/staging", "HEAD"]);
        let head = commit();
        assert_eq!((of(root), unchecked(root)), (main, Some(staging)));
        let named = with(&head, || (of(root), unchecked(root)));
        assert_eq!(named, (head.clone(), Some(head)));
        git(root, &["update-ref", "-d", "refs/remotes/origin/main"]);
        assert_eq!(of(root), "");
    }
}
