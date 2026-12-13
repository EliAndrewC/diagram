//! A SNAPSHOT THAT REVERTS WHAT `develop` HOLDS (477 T481): before the correctness tier moves `develop`, each lane eject on the
//! snapshot's chain (`eject: revert <feature> <tasks> (<sha>) of snapshot ...`, `land`'s `eject_revert.rs`) whose reverted hand-in
//! `develop` already holds - promoted, so its box ticked there (477 T198) - is asked whether it still stands: a file it changed
//! outside `specs/` that the snapshot holds as the revert left it, or with the hand-in's change undone though a
//! later commit edited it since (a line it added missing, a run it removed standing again with its neighbors), and `develop`
//! holds otherwise. Any such: the snapshot held red
//! (its `run` line's red unit and `owed` `why` [`REVERTS`]), one `owed` line naming each task and file, `develop` unmoved and nothing
//! ejected - as a task id on a second line is held (464 T131) - until a repair puts the files back on `staging`.
//!
//! WHY: on 2026-12-13 lane-446's ejects (63905205c0, 5b1c68dbb1, 517094d123, 8e010b714c) reverted on `staging` the code of 477
//! T461, T440, T464 and T459's record, all four ticked onto `develop` by check-2518's 8ebde2da3a; the next promotion would have
//! taken each off `develop`, its box still ticked, and a repair answered moot as already built (r492's form) left it so. The cause
//! of those ejects, the lane's tick refusing a task already ticked on develop, is 477 T480's.

use std::path::Path;

use l7r_gate_land::land::branches::short;

/// A snapshot's red where it reverts what `develop` holds: its `run` line's red unit and its `owed` line's `why`.
pub const REVERTS: &str = "reverts-develop";

/// An eject's subject read: its feature, its tasks and the short sha of the hand-in it reverts.
fn eject_of(subject: &str) -> Option<(&str, &str, &str)> {
    let rest = subject.strip_prefix("eject: revert ")?;
    let (head, tail) = rest.split_once(" (")?;
    let (sha, _) = tail.split_once(')')?;
    let (feature, tasks) = head.split_once(' ')?;
    Some((feature, tasks, sha))
}

/// The blob `rev` holds at `path`; none where it holds no such file.
fn blob(tree: &Path, rev: &str, path: &str) -> Option<String> {
    crate::lane::git(
        tree,
        &["rev-parse", "--verify", "-q", &format!("{rev}:{path}")],
    )
}

/// Each run of lines `diff` removed, with its neighbors on the old side (a context or removed line), trimmed - the hunk an eject
/// puts back.
fn removed_runs(diff: &str) -> Vec<Vec<&str>> {
    let mut runs = Vec::new();
    let mut pre: Vec<(&str, bool)> = Vec::new();
    for l in diff.lines().skip_while(|l| !l.starts_with("@@")) {
        if l.starts_with("@@") {
            runs_of(&pre, &mut runs);
            pre.clear();
        } else if let Some(r) = l.strip_prefix('-') {
            pre.push((r.trim(), true));
        } else if let Some(c) = l.strip_prefix(' ') {
            pre.push((c.trim(), false));
        }
    }
    runs_of(&pre, &mut runs);
    runs
}

/// The removed runs of one hunk's old side `pre`, each with the line before and after it where the hunk has one.
fn runs_of<'a>(pre: &[(&'a str, bool)], runs: &mut Vec<Vec<&'a str>>) {
    let mut i = 0;
    while i < pre.len() {
        if !pre[i].1 {
            i += 1;
            continue;
        }
        let start = i;
        while i < pre.len() && pre[i].1 {
            i += 1;
        }
        let window = &pre[start.saturating_sub(1)..(i + 1).min(pre.len())];
        runs.push(window.iter().map(|p| p.0).collect());
    }
}

/// Whether the hand-in `sha`'s change to `path` is undone at `s`, though a later commit edited the file the eject reverted (the
/// plan review of 477 T481, rounds 1 and 2): a line it added missing (blank lines aside), or a run of lines it removed standing
/// again with its neighbors.
fn undone(tree: &Path, sha: &str, s: &str, path: &str) -> bool {
    let diff =
        crate::lane::git(tree, &["diff", &format!("{sha}^"), sha, "--", path]).unwrap_or_default();
    let now = crate::lane::git(tree, &["show", &format!("{s}:{path}")]).unwrap_or_default();
    let lines: Vec<&str> = now.lines().map(str::trim).collect();
    let have: std::collections::HashSet<&str> = lines.iter().copied().collect();
    let lacks = diff
        .lines()
        .filter_map(|l| l.strip_prefix('+'))
        .filter(|l| !l.starts_with("++"))
        .map(str::trim)
        .any(|l| !l.is_empty() && !have.contains(l));
    lacks
        || removed_runs(&diff)
            .iter()
            .any(|run| lines.windows(run.len()).any(|w| w == run.as_slice()))
}

/// Each eject of `chain` (the snapshot `s`'s commits over `develop` `d`) still reverting, at `s`, a hand-in `d` holds - said as
/// `<feature> <tasks>, ejected by <eject> (reverting <sha>), still reverting (<file>, ...)`; none where no such eject stands.
pub(super) fn standing(tree: &Path, d: &str, s: &str, chain: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for c in chain {
        let subject = crate::lane::git(tree, &["log", "-1", "--format=%s", c]).unwrap_or_default();
        let Some((feature, tasks, sha)) = eject_of(subject.trim()) else {
            continue;
        };
        // develop holds the reverted hand-in (an unknown sha holds nothing)
        if crate::lane::git(tree, &["merge-base", "--is-ancestor", sha, d]).is_none() {
            continue;
        }
        let files = crate::lane::git(
            tree,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", c],
        )
        .unwrap_or_default();
        let still: Vec<&str> = files
            .lines()
            .filter(|f| !f.starts_with("specs/"))
            .filter(|f| {
                let at = blob(tree, s, f);
                (at == blob(tree, c, f) || undone(tree, sha, s, f)) && at != blob(tree, d, f)
            })
            .collect();
        if !still.is_empty() {
            out.push(format!(
                "{feature} {tasks}, ejected by {} (reverting {sha}), still reverting ({})",
                short(c),
                still.join(", ")
            ));
        }
    }
    out
}

/// The `owed` line's text of snapshot `id` (`s`, over `develop` `d`) reverting what `develop` holds, `standing` each eject.
pub(super) fn said(id: &str, s: &str, d: &str, standing: &[String]) -> String {
    format!(
        "lane: the correctness tier's snapshot {id} ({}) reverts on staging what develop holds - a lane eject of a hand-in develop already took, its box ticked there, would take it off develop: {} - develop stays at {}; put each file back as develop has it (`git checkout develop -- <its files>` in a repair's tree, any duplicate plan stub the eject left dropped; 477 T481) and hand it in",
        short(s),
        standing.join("; "),
        short(d)
    )
}
