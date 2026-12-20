// A FIX-UP THE LANE'S END CARRIED, FOUND BY THE CARRY'S OWN RECORD (feature 477 T40; lane-254's r299, 2026-12-07). `make lane-end`
// carried r299's 00a315b30e onto `staging` as bdebc2702d (its `owed` line said so), yet 477 T39's hand-in named 00a315b30e "its
// batch lane-254 has ended, so none carries it" and owed `make repair-moot`, and the runner's routine moot left it to the session.
// The lane's end commits the fix-up's DELTA on `staging`'s tip under a subject of its own and a new author's time (the lane crate's
// `lane_batch::fixup_carry::put`), so the carried rule ([`super::held_by`]: author's time and subject) never meets the copy, and its patch-id
// differs too wherever `staging` moved in the fix-up's context (r299's 40e04f4db9 against its copy's 2fa34a4553).
//
// So the carry is read where the lane recorded it, in the copy's own subject: `lane-end: batch <id>'s fix-up <r> (<short sha>)
// carried onto staging - ...`, its mark [`mark`] the one form the writer and this reader share. A DECISION (over the `owed` line's
// words, the other record): the subject travels with the commit, so a revision's history answers it alone, and a copy the
// correctness tier later ejected still reads as carried - its revert is that tier's own repair's (r299's copy, r300), as an
// ordinary hand-in reverted on `staging` is still held by its history.

use std::collections::BTreeMap;
use std::path::Path;

// The words after the carried commit's short sha in the lane-end carry's subject.
const CARRIED: &str = "carried onto staging";
// How the lane's end opens the subject of the commit it carries a fix-up as.
const LANE_END: &str = "lane-end: batch ";
// The width of the short sha the mark names.
const SHORT: usize = 10;

// The mark the lane-end carry of `commit` writes in its copy's subject, and [`copies`] reads: `(<short sha>) carried onto staging`.
#[must_use]
pub fn mark(commit: &str) -> String {
    format!("({}) {CARRIED}", &commit[..commit.len().min(SHORT)])
}

// Of `commits`, each a lane-end carry onto `rev`'s history copied, with its copy (`commit -> copy`): one `git log` of `rev`'s lane-end
// subjects; none where `rev` does not resolve or no commit is asked.
#[must_use]
pub fn copies(clone: &Path, rev: &str, commits: &[String]) -> BTreeMap<String, String> {
    if commits.is_empty() {
        return BTreeMap::new();
    }
    let grep = format!("--grep={CARRIED}");
    let (_, log, _) =
        crate::held::git(clone, &["log", "--format=%H%x09%s", "-F", &grep, rev, "--"]);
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

// THE FIX-UPS ALREADY CARRIED ONTO STAGING THAT A BATCH LACKS (477 T599 (a)): lane-529's fix-up r557 was carried onto `staging` (as
// 50d88131fa) while lane-530's batch, cut from main without it, went red on the same lints; lane-530's fix-up r558 made the same
// fix over again, landed it on main, and taking main into `staging` stopped on all five files (integrate repair r560, 2026-12-16).
// So a batch's fix-up takes these first and runs the red again before it fixes anything.
//
// Of `clone`'s `staging`, each lane-end carry the batch at `at` does not hold, oldest first, as (commit, subject): in `at..staging`,
// its subject not already in `at`'s history (a copy the batch holds by another sha), and not batch `batch`'s own. A label: "since
// its batch was cut" read as "not held by the batch" - a copy older than the cut that the batch's base lacks collides the same way.
// None where `staging` or `at` does not resolve.
#[must_use]
pub fn lacked(clone: &Path, at: &str, batch: &str) -> Vec<(String, String)> {
    let grep = format!("--grep={CARRIED}");
    let log = |range: &str| {
        let args = [
            "log",
            "--reverse",
            "--format=%H%x09%s",
            "-F",
            &grep,
            range,
            "--",
        ];
        let (ok, out, _) = crate::held::git(clone, &args);
        let rows: Vec<(String, String)> = out
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter(|(_, s)| s.starts_with(LANE_END))
            .map(|(c, s)| (c.to_owned(), s.to_owned()))
            .collect();
        ok.then_some(rows)
    };
    let (Some(held), Some(new)) = (log(at), log(&format!("{at}..refs/heads/staging"))) else {
        return Vec::new();
    };
    let own = format!("{LANE_END}{batch}'s ");
    new.into_iter()
        .filter(|(_, s)| !s.starts_with(&own) && !held.iter().any(|(_, h)| h == s))
        .collect()
}
