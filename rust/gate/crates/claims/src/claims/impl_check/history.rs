// The commits of a history, read once for every feature a closing check asks about. A walk of the whole history reads each commit's
// text (34,000 of them, 0.6 s alone and 2.4 s on a busy machine, 2026-12-25), and a filing that closed five features asked it 16
// times: for each on the commit `staging` would take, and for each again on every commit tried for `develop`.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;

// Each commit but the merges, its id and its subject.
pub(super) type Commits = Rc<Vec<(String, String)>>;

thread_local! {
    // The last history read, by the commit it was read from. A commit's id names all that is behind it, so nothing makes it stale.
    // PROCESS: NONE
    static LAST: RefCell<Option<(String, Commits)>> = const { RefCell::new(None) };
}

// The commits behind `root`'s HEAD, in no order a reader may count on; none where it has none.
pub(super) fn commits(root: &Path) -> Commits {
    let head = asked(root, &["rev-parse", "--verify", "-q", "HEAD"]).unwrap_or_default();
    let head = head.trim();
    let last = LAST.with_borrow(Clone::clone);
    let found = match last {
        Some((at, kept)) if at == head => return kept,
        Some((at, kept)) => since(root, &at, head, &kept),
        None => None,
    };
    let found = Rc::new(found.unwrap_or_else(|| walked(root, "HEAD").unwrap_or_default()));
    if !head.is_empty() {
        LAST.set(Some((head.to_owned(), Rc::clone(&found))));
    }
    found
}

// The commits behind `head`, told from those `kept` behind `at`: what `head` alone has added, what `at` alone had taken out. None where
// this repository does not hold `at`.
fn since(
    root: &Path,
    at: &str,
    head: &str,
    kept: &[(String, String)],
) -> Option<Vec<(String, String)>> {
    let mut all = walked(root, &format!("{at}..{head}"))?;
    let gone = walked(root, &format!("{head}..{at}"))?;
    let gone: BTreeSet<String> = gone.into_iter().map(|(id, _)| id).collect();
    all.extend(kept.iter().filter(|(id, _)| !gone.contains(id)).cloned());
    Some(all)
}

fn walked(root: &Path, range: &str) -> Option<Vec<(String, String)>> {
    let said = asked(root, &["log", "--no-merges", "--format=%H %s", range])?;
    let rows = said.lines().filter_map(|l| l.split_once(' '));
    Some(
        rows.map(|(id, subject)| (id.to_owned(), subject.to_owned()))
            .collect(),
    )
}

// What `git -C root args...` printed, or none where it failed.
pub(super) fn asked(root: &Path, args: &[&str]) -> Option<String> {
    let mut git = std::process::Command::new("git");
    let done = l7r_os::spawn::output(git.arg("-C").arg(root).args(args)).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).into_owned();
    done.status.success().then_some(said)
}

#[cfg(test)]
mod tests;
