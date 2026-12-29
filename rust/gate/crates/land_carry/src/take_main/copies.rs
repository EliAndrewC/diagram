// Takes main by steps where it holds copies of what the branch holds. A batch that ejects or holds out a change lands the rest as picks
// on `origin/main` (the lane's `hold_out`), so main holds under a second commit what `staging` and `develop` hold under the first. The
// branch goes on building on its own commit while the batch runs, and one merge of main would then meet lines that both sides changed
// and stop in files where nothing is in dispute.
//
// The steps ([`steps`]) are main's first-parent commits that the branch lacks, in order. A run of copies is joined with the branch's
// own tree kept whole. A run of main's own commits (a fix-up, the landing's rows) is merged by git and the carry's rules, its merge
// base the copy before it. The end is one merge commit of the two tips ([`super::merge_as`]).
//
// A copy is a commit whose every change the branch holds. A change is known by what a pick keeps: the author's time and the subject, by
// which `builder_done::held_by` knows a carried commit too, and here the author as well. A change the branch has reverted is held by
// its history alone and is no copy ([`reverted`]). An ejection does not by itself mean that: ejecting a change that `develop` holds
// reverts nothing, and a repair puts a reverted one back.
//
// Another way was set aside: landing `develop`'s own commits with a revert of the ejected one would bring that revert back with main
// and take the change off `develop`, where it is fixed on top. Taking main back the moment the batch lands, which the lane does, is not
// enough alone, since the branch has moved during the batch's run.

use std::collections::BTreeSet;
use std::path::Path;

use super::{common_dir, git, lines, short};

// A run of main's first-parent commits: its last, and how many of main's changes in it the branch holds as copies (0: main's own).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub to: String,
    pub copies: usize,
}

// The changes `span` (revisions git log takes) holds, each its sha and the key a pick keeps: the author, the author's time, the subject.
//
// PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.copy_known_by_pick
fn changes(tree: &Path, span: &[&str]) -> Result<Vec<(String, String)>, String> {
    let ask = [
        &["log", "--no-merges", "--format=%H%x09%at%x09%an%x09%s"],
        span,
    ]
    .concat();
    let out = git(tree, &ask)?.1;
    Ok(out
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(sha, key)| (sha.to_owned(), key.to_owned()))
        .collect())
}

// The changes that an ejection took out of `old`'s tree and nothing has put back: each that a `revert` line of the lane's log names
// (its `reverted`, and in `with` those built on it), where `old` holds the revert commit and holds no hand-in of the repair that was
// filed for it.
//
// PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.reverted_is_no_copy
fn reverted(tree: &Path, old: &str) -> Result<BTreeSet<String>, String> {
    let common = common_dir(tree)?;
    let log = karo_lane::lane_log::lines_of(&super::write::path(&common));
    let pool = karo_lane::lane_log::lines_of(&common.join(karo_text::names::POOL_LOG));
    let holds = |sha: &serde_json::Value| -> Result<bool, String> {
        let sha = sha.as_str().unwrap_or_default();
        Ok(git(tree, &["merge-base", "--is-ancestor", sha, old])?.0 == 0)
    };
    let mut out = BTreeSet::new();
    for r in log.iter().filter(|l| l["event"] == "revert") {
        if !holds(&r["to"])? {
            continue;
        }
        let filed = log
            .iter()
            .filter(|l| l["event"] == "eject" && l["change"] == r["reverted"]);
        let repairs: Vec<&str> = filed.filter_map(|l| l["repair"].as_str()).collect();
        let mut back = false;
        for d in pool.iter().filter(|d| d["event"] == "done") {
            let answers = d["repair_of"]
                .as_str()
                .is_some_and(|x| repairs.contains(&x));
            back = back || answers && holds(&d["commit"])?;
        }
        if !back {
            let with = r["with"].as_array().into_iter().flatten();
            let all = with.chain([&r["reverted"]]);
            out.extend(all.filter_map(|c| c.as_str()).map(str::to_owned));
        }
    }
    Ok(out)
}

// The steps by which `main` is taken onto `old`, where it holds a copy of a change `old` holds; none where it holds no copy, and one
// merge then does.
//
// PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.own_commits_merged
pub fn steps(tree: &Path, main: &str, old: &str) -> Result<Vec<Step>, String> {
    let ours = changes(tree, &[old, "--not", main])?;
    let keys: BTreeSet<&str> = ours.iter().map(|(_, k)| k.as_str()).collect();
    let theirs = changes(tree, &[main, "--not", old])?;
    if !theirs.iter().any(|(_, k)| keys.contains(k.as_str())) {
        return Ok(Vec::new());
    }
    let gone = reverted(tree, old)?;
    let held: BTreeSet<&str> = ours
        .iter()
        .filter(|(sha, _)| !gone.contains(sha))
        .map(|(_, k)| k.as_str())
        .collect();
    let chain = git(
        tree,
        &[
            "rev-list",
            "--first-parent",
            "--reverse",
            main,
            "--not",
            old,
        ],
    )?
    .1;
    let mut out: Vec<Step> = Vec::new();
    for c in chain.lines() {
        let new = changes(tree, &[c, "--not", old, &format!("{c}^1")])?;
        let all = new.iter().all(|(_, k)| held.contains(k.as_str()));
        let copies = if all { new.len() } else { 0 };
        match out.last_mut() {
            Some(s) if (s.copies > 0) == (copies > 0) => {
                c.clone_into(&mut s.to);
                s.copies += copies;
            }
            _ => out.push(Step {
                to: c.to_owned(),
                copies,
            }),
        }
    }
    if out.iter().all(|s| s.copies == 0) {
        out.clear();
    }
    Ok(out)
}

// Whether `main` holds a copy of a change `onto` holds, so that the two are merged by steps.
#[must_use]
pub fn any(tree: &Path, main: &str, onto: &str) -> bool {
    steps(tree, main, onto).is_ok_and(|s| !s.is_empty())
}

// A merge commit of `parents` holding `at`'s tree whole, made without the work tree: its sha.
//
// PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.branch_side_kept
pub fn joined(tree: &Path, at: &str, parents: [&str; 2], subject: &str) -> Result<String, String> {
    let whole = format!("{at}^{{tree}}");
    let [ours, theirs] = parents;
    let (rc, out) = git(
        tree,
        &[
            "commit-tree",
            &whole,
            "-p",
            ours,
            "-p",
            theirs,
            "-m",
            subject,
        ],
    )?;
    if rc != 0 {
        return Err(format!(
            "the merge's commit failed: {}",
            lines(&out).join(" | ")
        ));
    }
    Ok(out.trim().to_owned())
}

// What a run of copies ending at `to` is said as, beside the files the rules resolved.
#[must_use]
pub fn said(step: &Step, onto: &str) -> String {
    format!(
        "{} commit(s) {onto} holds as copies of main's ({} - its own side kept)",
        step.copies,
        short(&step.to)
    )
}
