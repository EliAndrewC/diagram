// The repair chains: the places of a candidate's chain of commits that a split must keep together. A repair is a hand-in of the
// batch that answers a repair entry (`repair_of`). Its chain is the repair itself and
//
// - each change the entry ejected, where the candidate holds it or a hold-out's copy of it;
// - each revert of one of those (a `revert` line's `to`);
// - each later commit, a merge none, that mends the repair ([`menders_in`]): one of the lines its diff takes out, in a file the
//   repair touched, is blamed on the repair.
//
// The first and last of these places, with the repair's own, are one of [`super::step::Desc::chains`], and the search cuts inside
// none (`step::cuts`). A prefix that ended inside one would be a state that no change handed in, such as a repair without the
// commit that mends it, and a check would refuse it for a fault of the cut. A red over a chain is read on the chain's changes, its
// repair first (`Replay::blamed`). A repair with no other place makes no chain.
//
// Deliberate deviation: only a repair has a chain, not every change. The same link taken over every change of a large candidate
// left no cut but the whole, since a hand-in rewrites its filing's lines and an archive roll rewrites other tasks' plan sections. A
// commit that mends a mender is not followed either; that was the easier route.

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
// PROCESS: RED_BATCH_SEARCH.cut_at_chain_ends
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

// [`menders_in`]'s menders, with `read` answering each git call's arguments: the files the commit touched (`diff-tree`), each later
// commit's taken-out lines in them (`diff -U0`, [`taken`]) and the blame of those lines in its parent (`blame --porcelain`,
// [`blamed`]).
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
