// The fix-ups that `staging` was given - carried by the lane's end, or merged by the builder who wrote them ([`merged`]) - found by the
// record left in the subject of the commit that brought each.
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
// How a builder opens the subject of the merge that takes their fix-up into `staging`.
const MERGED: &str = "take fix-up: batch ";
// The width of the short sha the mark and the merge name.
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

// The subject of the merge by which `repair`'s builder takes the fix-up `commit` of `batch` into `staging` at `tip`: written by
// `rust/gate/crates/land_hand_in/src/hand_in/fixup/merge.rs`, and read by [`lacked`].
#[must_use]
pub fn merged(batch: &str, repair: &str, commit: &str, tip: &str) -> String {
    let [commit, tip] = [commit, tip].map(|sha| &sha[..sha.len().min(SHORT)]);
    format!("{MERGED}{batch}'s {repair} {commit} merged into staging {tip}")
}

// A commit that brought a fix-up to the history it stands in.
struct Brought {
    sha: String,
    // Its second parent, where it is a merge.
    second: Option<String>,
    subject: String,
}

impl Brought {
    // The commit to take for the fix-up: a lane-end copy itself, or the second parent of a builder's merge, since the merge holds the
    // whole batch and that parent the fix alone. None for a merge copied as a commit of one parent: `staging` holds the merge too.
    fn fix(&self) -> Option<&String> {
        if self.subject.starts_with(LANE_END) {
            Some(&self.sha)
        } else {
            self.second.as_ref()
        }
    }
}

// The commits of `range` that brought a fix-up, oldest first. None where git cannot read `range`.
fn brought(clone: &Path, range: &str) -> Option<Vec<Brought>> {
    let greps = [CARRIED, MERGED].map(|words| format!("--grep={words}"));
    let args = [
        "log",
        "--reverse",
        "--format=%H%x09%P%x09%s",
        "-F",
        &greps[0],
        &greps[1],
        range,
        "--",
    ];
    let (ok, out, _) = crate::held::git(clone, &args);
    let row = |line: &str| {
        let (sha, rest) = line.split_once('\t')?;
        let (parents, subject) = rest.split_once('\t')?;
        let brings = subject.starts_with(LANE_END) || subject.starts_with(MERGED);
        brings.then(|| Brought {
            sha: sha.to_owned(),
            second: parents.split(' ').nth(1).map(str::to_owned),
            subject: subject.to_owned(),
        })
    };
    ok.then(|| out.lines().filter_map(row).collect())
}

// The fix-ups that `clone`'s `staging` was given, by the lane's end or by their builder's merge, and that the batch at `at` does not
// hold, oldest first, as (the commit to take, the subject of the commit that brought it). Those of `batch` itself are left out. A
// batch's fix-up takes these first and runs the failing check again before it fixes anything: otherwise two batches mend one fault
// twice, and taking main into `staging` then conflicts on every file of it.
//
// A fix-up is held where the subject that brought it is in `at`'s history, since the batch may have it under another sha, or where the
// fix itself is there: a batch that landed brings its fix-up to main without the merge that brought it to `staging`. How old a fix-up
// is does not matter: one made before the batch was cut, but missing from its base, collides the same way. Empty where `staging` or
// `at` does not resolve.
// PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.standing_fixup_taken_first
#[must_use]
pub fn lacked(clone: &Path, at: &str, batch: &str) -> Vec<(String, String)> {
    let new = brought(clone, &format!("{at}..refs/heads/staging"));
    let (Some(held), Some(new)) = (brought(clone, at), new) else {
        return Vec::new();
    };
    let own = [LANE_END, MERGED].map(|opening| format!("{opening}{batch}'s "));
    let other = |b: &Brought| {
        !own.iter().any(|o| b.subject.starts_with(o))
            && !held.iter().any(|h| h.subject == b.subject)
    };
    let rows: Vec<(String, String)> = new
        .into_iter()
        .filter(other)
        .filter_map(|b| Some((b.fix()?.clone(), b.subject)))
        .collect();
    let fixes: Vec<String> = rows.iter().map(|(fix, _)| fix.clone()).collect();
    // the fixes `at` holds, then each one named: a fix-up merged twice is named once
    let mut past = crate::held::held_by(clone, at, &fixes);
    rows.into_iter()
        .filter(|(fix, _)| past.insert(fix.clone()))
        .collect()
}
