// A branch's history kept between runs: each commit's sha, its author's and its committer's time and its subject, the newest first. Many
// steps ask which of a few commits a branch holds by author's time and subject, or which it holds a carried copy of (`held.rs`,
// `carried.rs`), and one old commit that waits made git read the last month's messages again for each such ask, 1 to 2 s of it.
//
// It is `<common>/l7r-cache/history-<branch>.tsv`, its first line the commit it was read at. A reading asks git for what the branch has
// gained since and puts it in front, so it costs what a push adds. Where the branch no longer holds that commit, or the file is missing
// or torn, the whole history is read again. It is written beside and renamed over, so of two runs one's reading stands, never a mix.
//
// Kept for the shared branches and the coordinator's HEAD alone, which are a few files of some megabytes: a builder's tree asks after its
// own few commits, and one file for each of the trees would hold the same history over again.

use std::path::{Path, PathBuf};

use crate::held::git;

// The branches kept, as their readers name them.
const BRANCHES: [&str; 6] = [
    "refs/heads/staging",
    "refs/heads/develop",
    "origin/main",
    "refs/remotes/origin/main",
    "staging",
    "develop",
];

const FORMAT: &str = "--format=%H%x09%at%x09%ct%x09%s";

// One commit of a history, borrowed from its text.
pub struct Row<'a> {
    pub sha: &'a str,
    // The author's time, a tab and the subject: what a carry keeps of a commit.
    pub at: &'a str,
    pub committed: u64,
    pub subject: &'a str,
}

// The rows of `text`, a line of any other form passed over.
pub fn rows(text: &str) -> impl Iterator<Item = Row<'_>> {
    text.lines().filter_map(|l| {
        let mut parts = l.splitn(4, '\t');
        Some(Row {
            sha: parts.next()?,
            at: parts.next()?,
            committed: parts.next()?.parse().ok()?,
            subject: parts.next()?,
        })
    })
}

// The kept file for `rev` as `clone` asks it; none where its history is not kept.
fn file(clone: &Path, rev: &str) -> Option<PathBuf> {
    let common = l7r_base::layout::common_dir(clone)?;
    let name = if rev == "HEAD" {
        let own = l7r_base::layout::Layout::from_common(&common).coordinator();
        (own.canonicalize().ok()? == clone.canonicalize().ok()?).then_some("coordinator")?
    } else {
        BRANCHES.contains(&rev).then_some(rev)?
    };
    let name = format!("history-{}.tsv", name.replace('/', "-"));
    Some(common.join(l7r_base::kept_file::CACHE).join(name))
}

// The whole history of `rev` as [`rows`] reads it, from the kept file and what the branch gained since; none where it is not one of those
// kept or git cannot say, and the caller then asks git itself.
#[must_use]
pub fn of(clone: &Path, rev: &str) -> Option<String> {
    let file = file(clone, rev)?;
    let (ok, now, _) = git(clone, &["rev-parse", "-q", "--verify", rev]);
    let now = now.trim();
    if !ok || now.is_empty() {
        return None;
    }
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    let (at, old) = kept.split_once('\n').unwrap_or_default();
    if at == now {
        return Some(old.to_owned());
    }
    let grown = !at.is_empty() && git(clone, &["merge-base", "--is-ancestor", at, now]).0;
    let (range, old) = if grown {
        (format!("{at}..{now}"), old)
    } else {
        (now.to_owned(), "")
    };
    let (ok, new, _) = git(clone, &["log", FORMAT, &range, "--"]);
    if !ok {
        return None;
    }
    let text = new + old;
    // a file that cannot be written costs the next run its speed, never its answer
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let _ = file.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(&tmp, format!("{now}\n{text}"));
    let _ = std::fs::rename(&tmp, &file);
    Some(text)
}

#[cfg(test)]
mod tests;
