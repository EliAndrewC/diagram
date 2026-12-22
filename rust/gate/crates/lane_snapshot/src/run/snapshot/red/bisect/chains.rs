// THE REPAIR CHAINS (499 T35; the GM's words of lane-628, "a batch is split only at a chain's ends", and its task line's "a split
// keeps a change with its own repairs and the commits that mend it"): each hand-in of the batch that answers a repair entry
// (`repair_of`), read on the candidate's chain with
//
// - each change the entry ejected, where the chain holds it or a hold-out's copy of it;
// - each revert of one of those on the chain (a `revert` line's `to`);
// - each later commit of the chain, a merge none, that rewrites a line the repair wrote: the lines its diff takes out, over the files
//   the repair touched, blamed in its parent ([`menders_in`]) - the commits that mend it.
//
// Its first and last place, with the repair's own, are one of [`super::step::Desc::chains`], and the search cuts inside none
// (`step::cuts`), a red over it read on the chain's changes, its repair first (`Replay::blamed`, 499 T43); a lone repair cuts nothing. WHY: lane-628 (2026-12-20) cut its first half at staging 0c350f4286, inside the chain from 495 T77 (4f0b059323),
// through its revert cf4392820c and its repair r663 (fa63228f1e, which laid 495's T78 and T79 plan stubs back) to 770b8aab7c (495
// T83), which took them out again: spec-lint refused a state no change handed in.
//
// SCOPED TO REPAIRS (deliberate deviation from a chain of every change): the same link over every change of lane-628's candidate (206
// commits, measured 2026-12-20 by a script over `git blame` of each commit's taken-out lines in its first parent) left no cut but the
// whole - filings' lines rewritten by their hand-ins, archive rolls rewriting plan stubs - so a chain is a repaired change's alone, as
// the task line names it. One level: a commit that mends a mender is not followed (the easier route).

use std::path::Path;

use serde_json::Value;

use super::step::{Chain, Point};
use crate::log::{self, HandIn};
use crate::run::git;

// What the chains are read from: the lane log's lines, the repair entries, the batch's changes, and the later places that mend the
// commit at a place of the chain ([`menders_in`] in the run).
pub(in crate::run) struct Links<'a> {
    pub lane: &'a [Value],
    pub entries: &'a [Value],
    pub todo: &'a [&'a HandIn],
    pub mends: &'a dyn Fn(&[Point], usize) -> Vec<usize>,
}

// Each repair chain of `chain` (its commits read as `origin`, a hold-out's copy as the change it was picked from): its first and last
// place, where they differ, and the repair's.
pub(in crate::run) fn of(chain: &[Point], origin: &[String], links: &Links) -> Vec<Chain> {
    let at = |sha: &str| {
        (0..chain.len()).find(|&k| log::names(&chain[k].sha, sha) || log::names(&origin[k], sha))
    };
    let mut out = Vec::new();
    for (p, point) in chain.iter().enumerate() {
        let of_change = |h: &&&HandIn| point.change.as_deref() == Some(h.commit.as_str());
        let Some(id) = links
            .todo
            .iter()
            .find(of_change)
            .and_then(|h| h.repair_of.as_deref())
        else {
            continue;
        };
        let ejected: Vec<&str> = links
            .entries
            .iter()
            .filter(|e| e["repair"] == id)
            .filter_map(|e| e["ejected"].as_array())
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let reverts = links
            .lane
            .iter()
            .filter(|x| x["event"] == "revert")
            .filter(|x| x["reverted"].as_str().is_some_and(|r| ejected.contains(&r)))
            .filter_map(|x| x["to"].as_str());
        let mut places: Vec<usize> = ejected
            .iter()
            .copied()
            .chain(reverts)
            .filter_map(at)
            .collect();
        places.push(p);
        places.extend((links.mends)(chain, p));
        // `p` is among them, so the chain has a first and a last place
        let first = places.iter().copied().min().unwrap_or(p);
        let last = places.iter().copied().max().unwrap_or(p);
        if first < last {
            out.push(Chain {
                first,
                repair: p,
                last,
            });
        }
    }
    out
}

// The later places of `chain` in `tree` whose commit, a merge none, rewrites a line the commit at place `p` wrote, over the files that
// commit touched: [`mended_by`] over git's answers in `tree`, the [`Links::mends`] a run hands in.
pub(in crate::run) fn menders_in(tree: &Path) -> impl Fn(&[Point], usize) -> Vec<usize> + '_ {
    move |chain, p| mended_by(chain, p, &|args| git(tree, args).1)
}

// [`menders_in`]'s menders on what `read` answers for each git call's arguments (491 T18: the repository's reading the caller's) -
// the files the commit touched (`diff-tree`), each later commit's taken-out lines over them (`diff -U0`, [`taken`]) and their blame
// in its parent (`blame --porcelain`, [`blamed`]).
fn mended_by(chain: &[Point], p: usize, read: &dyn Fn(&[&str]) -> String) -> Vec<usize> {
    let wrote = chain[p].sha.as_str();
    let listed = read(&["diff-tree", "--no-commit-id", "--name-only", "-r", wrote]);
    let files: Vec<&str> = listed.lines().filter(|f| !f.is_empty()).collect();
    if files.is_empty() {
        return Vec::new();
    }
    let rewrites = |sha: &str| {
        let parent = format!("{sha}^");
        let mut args = vec!["diff", "-U0", "--no-renames", parent.as_str(), sha, "--"];
        args.extend(&files);
        taken(&read(&args)).iter().any(|(file, first, last)| {
            let range = format!("{first},{last}");
            let args = ["blame", "--porcelain", "-L", &range, &parent, "--", file];
            blamed(&read(&args)).contains(&wrote)
        })
    };
    (p + 1..chain.len())
        .filter(|&j| !chain[j].merge && rewrites(&chain[j].sha))
        .collect()
}

// The lines each hunk of `git diff -U0`'s `diff` takes out: its file, first and last line in the old side.
fn taken(diff: &str) -> Vec<(String, usize, usize)> {
    let mut file = None;
    let mut out = Vec::new();
    for line in diff.lines() {
        if let Some(old) = line.strip_prefix("--- ") {
            file = old.strip_prefix("a/").map(str::to_owned);
            continue;
        }
        let Some(hunk) = line.strip_prefix("@@ -") else {
            continue;
        };
        let old = hunk.split(' ').next().unwrap_or_default();
        let (start, count) = old.split_once(',').unwrap_or((old, "1"));
        let (Ok(start), Ok(count)) = (start.parse::<usize>(), count.parse::<usize>()) else {
            continue;
        };
        if let Some(f) = file.as_ref().filter(|_| count > 0) {
            out.push((f.clone(), start, start + count - 1));
        }
    }
    out
}

// The commits `git blame --porcelain`'s `porcelain` names, each a line's: a header line opening with a full sha.
fn blamed(porcelain: &str) -> Vec<&str> {
    let header = |l: &&str| {
        let sha = l.split(' ').next().unwrap_or_default();
        sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()) && l.split(' ').count() >= 3
    };
    porcelain
        .lines()
        .filter(header)
        .filter_map(|l| l.split(' ').next())
        .collect()
}

#[cfg(test)]
mod tests;
