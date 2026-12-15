//! A SNAPSHOT THAT REVERTS WHAT `develop` HOLDS (477 T481): before the correctness tier moves `develop`, each lane eject on the
//! snapshot's chain (`eject: revert <feature> <tasks> (<sha>) of snapshot ...`, `land`'s `eject_revert.rs`) whose reverted hand-in
//! `develop` already holds - promoted, so its box ticked there (477 T198) - is asked whether it still stands: a file it changed
//! outside `specs/` that the snapshot holds as the revert left it, or with the hand-in's change undone though a
//! later commit edited it since (a line it added missing, a run it removed standing again with its neighbors), and `develop`
//! holds otherwise. Any such: the snapshot held red
//! (its `run` line's red unit and `owed` `why` [`REVERTS`]), one `owed` line naming each task and file, `develop` unmoved and nothing
//! ejected - as a task id on a second line is held (464 T131) - until a repair puts the files back on `staging`.
//!
//! AN EJECT A LATER REPAIR CANCELS (477 T551): where the chain holds, after the eject, a repair's hand-in of one of its tasks
//! (`<key> <tasks> ... repair r<n>`) that no later eject reverts, the eject does not refuse: the net change against `develop` of
//! the files it still reverts is written to the attempt as information. WHY: on 2026-12-15 lane-484's eject of 486 T12
//! (afc8c82b28) and r526's re-apply with its mend (b9a5d2b6e2) held the tier from 03:04Z to past 04:32Z, two arbiter asks
//! (ask:tier-reverts-r526, -2) and a `make tier-carry` - the mend read as the hand-in undone. A DECISION of T551 (the record
//! silent): the repair is read from its subject, so a repair hand-in whose subject names no `repair r<n>` cancels nothing.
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

/// The task ids a list names (`T12`, `T12,T13`, `T12 T13`).
fn ids(tasks: &str) -> Vec<&str> {
    tasks
        .split([',', ' '])
        .filter(|t| t.starts_with('T'))
        .collect()
}

/// Whether `subject` is a repair's hand-in of a task of `tasks` in feature `key` (`486 T12 repair r526: ...`, `483 T59 (fix round
/// 1, repair r488): ...`): its leading task list sharing one, the words `repair r` and a digit after it.
fn repairs(subject: &str, key: &str, tasks: &[&str]) -> bool {
    let Some(rest) = subject.strip_prefix(key).and_then(|r| r.strip_prefix(' ')) else {
        return false;
    };
    let head = rest.split([' ', ':', '(']).next().unwrap_or_default();
    let shares = ids(head).iter().any(|t| tasks.contains(t));
    let numbered = subject
        .split("repair r")
        .skip(1)
        .any(|r| r.starts_with(|ch: char| ch.is_ascii_digit()));
    shares && numbered
}

/// A REPAIR THAT CANCELS AN EJECT (477 T551): the later commit of `subjects` (the chain's, oldest first, with their commits) after
/// the eject at `at` of `feature`'s `tasks`, that is a repair of one of them and that no later eject reverts; none where none is.
fn cancelled_by<'a>(
    subjects: &'a [(String, String)],
    at: usize,
    feature: &str,
    tasks: &str,
) -> Option<&'a str> {
    let key = feature.split('-').next().unwrap_or(feature);
    let tasks = ids(tasks);
    let later = subjects.get(at + 1..).unwrap_or_default();
    later
        .iter()
        .enumerate()
        .filter(|(_, (_, subject))| repairs(subject, key, &tasks))
        .filter(|(k, (c, _))| {
            !later[k + 1..]
                .iter()
                .filter_map(|(_, s)| eject_of(s))
                .any(|(_, _, sha)| l7r_shared::lane_log::names(c, sha))
        })
        .map(|(_, (c, _))| c.as_str())
        .next_back()
}

/// What [`standing`] reads of a snapshot's ejects: those still reverting a hand-in `develop` holds (held), and those a later repair
/// of the same task cancels (information alone).
#[derive(Default)]
pub(super) struct Reading {
    /// `<feature> <tasks>, ejected by <eject> (reverting <sha>), still reverting (<file>, ...)` each.
    pub held: Vec<String>,
    /// `<feature> <tasks>, ejected by <eject> (reverting <sha>), cancelled by <repair>; net against develop:` and the diff, each.
    pub repaired: Vec<String>,
}

/// Each eject of `chain` (the snapshot `s`'s commits over `develop` `d`) still reverting, at `s`, a hand-in `d` holds - but one a
/// later repair of the same task cancels (477 T551: lane-484's eject of 486 T12 and r526's re-apply held the tier 90 minutes), whose
/// net change against `d` of its files is said as information.
pub(super) fn standing(tree: &Path, d: &str, s: &str, chain: &[String]) -> Reading {
    let mut out = Reading::default();
    let subjects: Vec<(String, String)> = chain
        .iter()
        .map(|c| {
            let subject =
                crate::lane::git(tree, &["log", "-1", "--format=%s", c]).unwrap_or_default();
            (c.clone(), subject.trim().to_owned())
        })
        .collect();
    for (at, (c, subject)) in subjects.iter().enumerate() {
        let Some((feature, tasks, sha)) = eject_of(subject) else {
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
        if still.is_empty() {
            continue;
        }
        if let Some(repair) = cancelled_by(&subjects, at, feature, tasks) {
            let mut args = vec!["diff", d, s, "--"];
            args.extend(&still);
            let net = crate::lane::git(tree, &args).unwrap_or_default();
            out.repaired.push(format!(
                "{feature} {tasks}, ejected by {} (reverting {sha}), cancelled by {}; net against develop:\n{}",
                short(c),
                short(repair),
                net.trim_end()
            ));
        } else {
            out.held.push(format!(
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
