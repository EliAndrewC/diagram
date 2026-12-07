//! A FIX-UP THE LANE'S END CARRIED, FOUND BY THE CARRY'S OWN RECORD (feature 477 T40; lane-254's r299, 2026-12-07). `make lane-end`
//! carried r299's 00a315b30e onto `staging` as bdebc2702d (its `owed` line said so), yet 477 T39's hand-in named 00a315b30e "its
//! batch lane-254 has ended, so none carries it" and owed `make repair-moot`, and the runner's routine moot left it to the session.
//! The lane's end commits the fix-up's DELTA on `staging`'s tip under a subject of its own and a new author's time (the lane crate's
//! `end::carry::put`), so the carried rule ([`super::held_by`]: author's time and subject) never meets the copy, and its patch-id
//! differs too wherever `staging` moved in the fix-up's context (r299's 40e04f4db9 against its copy's 2fa34a4553).
//!
//! So the carry is read where the lane recorded it, in the copy's own subject: `lane-end: batch <id>'s fix-up <r> (<short sha>)
//! carried onto staging - ...`, its mark [`mark`] the one form the writer and this reader share. A DECISION (over the `owed` line's
//! words, the other record): the subject travels with the commit, so a revision's history answers it alone, and a copy the
//! correctness tier later ejected still reads as carried - its revert is that tier's own repair's (r299's copy, r300), as an
//! ordinary hand-in reverted on `staging` is still held by its history.

use std::collections::BTreeMap;
use std::path::Path;

/// The words after the carried commit's short sha in the lane-end carry's subject.
const CARRIED: &str = "carried onto staging";
/// How the lane's end opens the subject of the commit it carries a fix-up as.
const LANE_END: &str = "lane-end: batch ";
/// The width of the short sha the mark names.
const SHORT: usize = 10;

/// The mark the lane-end carry of `commit` writes in its copy's subject, and [`copies`] reads: `(<short sha>) carried onto staging`.
#[must_use]
pub fn mark(commit: &str) -> String {
    format!("({}) {CARRIED}", &commit[..commit.len().min(SHORT)])
}

/// Of `commits`, each a lane-end carry onto `rev`'s history copied, with its copy (`commit -> copy`): one `git log` of `rev`'s lane-end
/// subjects; none where `rev` does not resolve or no commit is asked.
#[must_use]
pub fn copies(clone: &Path, rev: &str, commits: &[String]) -> BTreeMap<String, String> {
    if commits.is_empty() {
        return BTreeMap::new();
    }
    let grep = format!("--grep={CARRIED}");
    let (_, log, _) = super::git(clone, &["log", "--format=%H%x09%s", "-F", &grep, rev, "--"]);
    let subjects: Vec<(&str, &str)> = log
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(_, s)| s.starts_with(LANE_END))
        .collect();
    commits
        .iter()
        .filter_map(|c| {
            let m = mark(c);
            subjects
                .iter()
                .find(|(_, s)| s.contains(&m))
                .map(|(copy, _)| (c.clone(), (*copy).to_owned()))
        })
        .collect()
}
