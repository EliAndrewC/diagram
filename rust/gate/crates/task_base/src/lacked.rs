// What `staging` lacks of the coordinator's clone, by content: the clone's commits whose change is not on `staging`.
//
// That is far fewer than `staging..HEAD` lists. While a feature's directory is held back from filing
// (`rust/gate/crates/land_filing/src/file_staged/held.rs`), `staging` takes a copy of each filing and the clone keeps its own commits
// beside it, so the list grows with every filing until that directory is filed, to hundreds of commits of which a few are lacked. Three
// commands need the true count: `make file-staged`, for its reply ([`lacked`]); the handout of a builder's tree that starts at `develop`,
// which the full list would always refuse ([`lacking`], in `rust/gate/crates/task_tree/src/builder_tree/settled.rs`); and `make
// paperwork-tree-drop`, which keeps a tree that holds an unfiled commit ([`crate::paperwork_tree`]).
//
// THE RULE. A commit's change is what it changed from its first parent; for a merge, what it brought onto that parent. `staging` holds
// the change where, for every path in it, the clone agreed with `staging` at that commit or at a later one. The clone is compared at each
// of its commits that has a parent `staging` holds, against that parent - the merge that keeps a filing's copy beside the clone's
// commits, a merge of `staging` or of main, the first commit made on top of `staging` - and at its HEAD, against `staging`'s tip. The tip
// alone would not do: where `staging` has changed a file again since (a task ticked in a `tasks.md`), the clone's earlier change, already
// filed, would read as lacked.
// PROCESS: GUESS - a change the clone itself undid later reads as held: nothing of it is left for `staging` to lack.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::Path;
use std::process::Stdio;

use l7r_base::tempdir::TempDir;

// The branch the clone files onto.
const STAGING: &str = "refs/heads/staging";

// A commit of `staging..head` and its parents, full shas.
struct Listed {
    sha: String,
    parents: Vec<String>,
}

// A commit of the clone whose change `staging` lacks: its full sha, whether it is a merge, and the paths of its change lacked.
#[derive(Debug, PartialEq, Eq)]
pub struct Lacked {
    pub sha: String,
    pub merge: bool,
    pub paths: Vec<String>,
}

// How many of the commits `staging..head` lists change something `staging` lacks by content (the module's rule).
//
// # Errors
//
// Where a `git` call fails: its own words.
pub fn lacked(tree: &Path, head: &str) -> Result<usize, String> {
    lacking(tree, STAGING, head).map(|l| l.len())
}

// The commits of `tip..head` whose change `tip` lacks by content (the module's rule, `tip` standing for `staging`), in
// `git rev-list`'s order.
//
// # Errors
//
// Where a `git` call fails: its own words.
pub fn lacking(tree: &Path, tip: &str, head: &str) -> Result<Vec<Lacked>, String> {
    let tip = must(tree, &["rev-parse", tip])?;
    let listed: Vec<Listed> = must(tree, &["rev-list", "--parents", &format!("{tip}..{head}")])?
        .lines()
        .filter_map(|l| {
            let mut shas = l.split_whitespace().map(str::to_owned);
            Some(Listed {
                sha: shas.next()?,
                parents: shas.collect(),
            })
        })
        .collect();
    let ours: HashSet<&str> = listed.iter().map(|c| c.sha.as_str()).collect();
    // each commit's own change, then each pair of a commit and a parent outside the list, then the HEAD with staging's tip
    let mut asked: Vec<(String, Option<String>)> = listed
        .iter()
        .map(|c| (c.sha.clone(), c.parents.first().cloned()))
        .collect();
    let own = asked.len();
    for c in &listed {
        let outside = c.parents.iter().filter(|p| !ours.contains(p.as_str()));
        asked.extend(outside.map(|p| (c.sha.clone(), Some(p.clone()))));
    }
    asked.push((must(tree, &["rev-parse", head])?, Some(tip)));
    let diffs = diffs(tree, &asked)?;
    let parents: HashMap<&str, &[String]> = listed
        .iter()
        .map(|c| (c.sha.as_str(), c.parents.as_slice()))
        .collect();
    let mut left: HashMap<&str, HashSet<&str>> = listed
        .iter()
        .zip(&diffs)
        .map(|(c, paths)| (c.sha.as_str(), paths.iter().map(String::as_str).collect()))
        .collect();
    for ((at, _), differ) in asked.iter().zip(&diffs).skip(own) {
        let differ: HashSet<&str> = differ.iter().map(String::as_str).collect();
        for c in under(at, &parents) {
            if let Some(paths) = left.get_mut(c) {
                paths.retain(|p| differ.contains(*p));
            }
        }
    }
    Ok(listed
        .iter()
        .filter_map(|c| {
            let mut paths: Vec<String> = left
                .get(c.sha.as_str())?
                .iter()
                .map(|p| (*p).to_owned())
                .collect();
            paths.sort();
            (!paths.is_empty()).then(|| Lacked {
                sha: c.sha.clone(),
                merge: c.parents.len() > 1,
                paths,
            })
        })
        .collect())
}

// A git call in `tree` that must succeed: its stdout trimmed, else git's failure or why git did not start.
fn must(tree: &Path, args: &[&str]) -> Result<String, String> {
    let out = crate::git_out(tree, args).map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

// `at` and every commit of the list below it, by the parents the list gives.
fn under<'a>(at: &'a str, parents: &HashMap<&'a str, &'a [String]>) -> HashSet<&'a str> {
    let mut seen = HashSet::new();
    let mut next = vec![at];
    while let Some(c) = next.pop() {
        if let Some(ps) = parents.get(c).filter(|_| seen.insert(c)) {
            next.extend(ps.iter().map(String::as_str));
        }
    }
    seen
}

// The paths each asked commit changes from the commit beside it (a root commit from nothing), in the order asked: one
// `git diff-tree --stdin` for them all, its input a file so no pipe fills while the other is written.
fn diffs(tree: &Path, asked: &[(String, Option<String>)]) -> Result<Vec<Vec<String>>, String> {
    let scratch = TempDir::new("file-staged-lacked");
    let input = scratch.path().join("asked");
    let lines: String = asked
        .iter()
        .map(|(c, p)| {
            p.as_ref()
                .map_or_else(|| format!("{c}\n"), |p| format!("{c} {p}\n"))
        })
        .collect();
    // its input written and opened, git started and waited on: one error path, naming the input file
    let out = std::fs::write(&input, lines)
        .and_then(|()| File::open(&input))
        .and_then(|stdin| {
            l7r_base::spawn::spawn(
                crate::git_command()
                    .arg("-C")
                    .arg(tree)
                    .args([
                        "diff-tree",
                        "--stdin",
                        "--root",
                        "-r",
                        "-z",
                        "--name-only",
                        "--always",
                        "--no-renames",
                    ])
                    .stdin(Stdio::from(stdin))
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped()),
            )
        })
        .and_then(std::process::Child::wait_with_output)
        .map_err(|e| format!("git diff-tree --stdin (its input {}): {e}", input.display()))?;
    if !out.status.success() {
        return Err(format!(
            "git diff-tree --stdin failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(split(&String::from_utf8_lossy(&out.stdout), asked))
}

// `git diff-tree --stdin -z --always`'s output cut at each asked commit's header line, in order: the paths after each.
fn split(out: &str, asked: &[(String, Option<String>)]) -> Vec<Vec<String>> {
    let mut words = out.split('\0').filter(|w| !w.is_empty()).peekable();
    asked
        .iter()
        .enumerate()
        .map(|(i, (c, _))| {
            words.next_if_eq(&c.as_str());
            let next = asked.get(i + 1).map(|(n, _)| n.as_str());
            let mut paths = Vec::new();
            while let Some(p) = words.next_if(|w| Some(*w) != next) {
                paths.push(p.to_owned());
            }
            paths
        })
        .collect()
}

#[cfg(test)]
mod tests;
