// The fix-ups that the lane's end carried onto `staging`, found by the record that the carry left in its own commit.
//
// When a batch ends without landing, the lane commits its fix-up's changes on `staging`'s tip under a subject of their own and a new
// author's time (`rust/gate/crates/lane_batch/src/fixup_carry.rs`). So the rule for any other carried commit ([`crate::held::held_by`]:
// author's time and subject) never matches the copy, and its patch-id differs too wherever `staging` has changed the lines around it.
//
// The copy's subject therefore names the commit it carries: `lane-end: batch <id>'s fix-up <r> (<short sha>) carried onto staging - ...`.
// [`mark`] builds that part for the writer and for this reader. The subject is read, and not the line that the lane logs, because it
// travels with the commit: a revision's history answers alone. A copy that was reverted on `staging` later still reads as carried, as any
// other reverted commit is still held by its history; the revert has a repair of its own.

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

// Of `commits`, those that the lane's end carried into `rev`'s history, each with its copy (`commit -> copy`). Empty where `rev` does not
// resolve.
#[must_use]
pub fn copies(clone: &Path, rev: &str, commits: &[String]) -> BTreeMap<String, String> {
    if commits.is_empty() {
        return BTreeMap::new();
    }
    let (kept, log);
    let subjects: Vec<(&str, &str)> = if let Some(text) = crate::history::of(clone, rev) {
        kept = text;
        crate::history::rows(&kept)
            .map(|r| (r.sha, r.subject))
            .collect()
    } else {
        let grep = format!("--grep={CARRIED}");
        let args = ["log", "--format=%H%x09%s", "-F", &grep, rev, "--"];
        log = crate::held::git(clone, &args).1;
        log.lines().filter_map(|l| l.split_once('\t')).collect()
    };
    let subjects: Vec<(&str, &str)> = subjects
        .into_iter()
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

// The fix-ups that the lane's end carried onto `clone`'s `staging` and that the batch at `at` does not hold, oldest first, as (commit,
// subject). Those of `batch` itself are left out. A batch's fix-up takes these first and runs the failing check again before it fixes
// anything: otherwise two batches mend one fault twice, and taking main into `staging` then conflicts on every file of it.
//
// A copy whose subject is in `at`'s history is held, since the batch may have it under another sha. How old the copy is does not matter:
// one made before the batch was cut, but missing from its base, collides the same way. Empty where `staging` or `at` does not resolve.
// PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.standing_fixup_taken_first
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
