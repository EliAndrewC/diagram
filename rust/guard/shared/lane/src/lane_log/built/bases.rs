// What a hand-in was built on, read from the commit its tree's base stood at (`base_at`, on its `done` line) and not from a list of
// commits: a commit's id names all of its history, and a list of it grows with every hand-in. Git is asked, for the hand-ins a reader
// looks at, which of the commits it cares about (`asked`: the ejected changes, their reverts, the lane's hand-ins) each base holds.
//
// WHY the whole history counts, and not only what `develop` lacks: 397 of the 481 times a hand-in's base held a change since ejected, the
// lane ejected it on the way from `develop` to main, so `develop` held it already (2026-12-24).
//
// Three git processes answer for every hand-in at once: which of the asked commits the repository has (one it lacks is held by no base),
// the ancestor all the bases share, and the commits past that ancestor with their parents. An asked commit not among the last is the
// shared ancestor's or older, so every base holds it; one among them is held by the bases it is reached from.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use super::{row_of, Rows};

// The field of a `done` line that names the commit its tree's base stood at.
pub const BASE_AT: &str = "base_at";

// The asked commits that each base holds, by the base's commit, in the order asked.
#[derive(Debug, Default)]
pub struct Bases<'a>(BTreeMap<String, Vec<&'a str>>);

impl<'a> Bases<'a> {
    // Which of `asked` the bases of the hand-ins `changes` hold, as the pool's log `pool` names the bases, read in the repository at
    // `repo`. No git is started where none of them names a base.
    //
    // # Errors
    //
    // A git that did not start or that failed, the base gone among them: never read as a hand-in built on nothing.
    pub fn read(
        repo: &Path,
        pool: &Rows,
        changes: &[String],
        asked: &[&'a str],
    ) -> Result<Self, String> {
        let bases: BTreeSet<&str> = changes.iter().filter_map(|c| base_at(pool, c)).collect();
        if bases.is_empty() || asked.is_empty() {
            return Ok(Self::default());
        }
        let bases: Vec<&str> = bases.into_iter().collect();
        let has = git(repo, &["rev-list", "--no-walk", "--ignore-missing"], asked)?;
        let has: Vec<&str> = has.lines().collect();
        let shared = git(repo, &["merge-base", "--octopus"], &bases)?;
        let not = format!("^{}", shared.trim());
        let tips: Vec<&str> = bases.iter().chain(&has).copied().collect();
        let said = git(repo, &["rev-list", "--parents", &not], &tips)?;
        let past: HashMap<&str, Vec<&str>> = said
            .lines()
            .filter_map(|l| {
                let mut words = l.split(' ');
                Some((words.next()?, words.collect()))
            })
            .collect();
        let known: HashSet<&str> = has.into_iter().collect();
        let of = |base: &str| {
            let reached = reached(&past, base);
            let held = |x: &&&str| {
                known.contains(**x) && (!past.contains_key(**x) || reached.contains(**x))
            };
            asked.iter().filter(held).copied().collect()
        };
        let held = bases.iter().map(|b| ((*b).to_owned(), of(b))).collect();
        Ok(Self(held))
    }

    // The asked commits that the base of the hand-in `change` holds; none where its line names no base, or it was not among those read.
    #[must_use]
    pub fn of(&self, pool: &Rows, change: &str) -> Vec<&'a str> {
        base_at(pool, change)
            .and_then(|b| self.0.get(b))
            .cloned()
            .unwrap_or_default()
    }
}

fn base_at<'p>(pool: &'p Rows, change: &str) -> Option<&'p str> {
    pool[row_of(pool, change)?][BASE_AT].as_str()
}

// The commits of `past` reached from `tip`, itself among them.
fn reached<'g>(past: &HashMap<&'g str, Vec<&'g str>>, tip: &str) -> HashSet<&'g str> {
    let mut out = HashSet::new();
    let mut next = vec![tip];
    while let Some(c) = next.pop() {
        if let Some((c, parents)) = past.get_key_value(c) {
            if out.insert(*c) {
                next.extend(parents);
            }
        }
    }
    out
}

// What `git <args> <commits>` says in `repo`.
fn git(repo: &Path, args: &[&str], commits: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(repo).args(args).args(commits);
    let failed = |why: String| {
        format!(
            "what the hand-ins were built on could not be read in {}: git {} {why}",
            repo.display(),
            args.join(" ")
        )
    };
    let o =
        l7r_base::spawn::output(&mut cmd).map_err(|e| failed(format!("did not start ({e})")))?;
    if o.status.success() {
        return Ok(String::from_utf8_lossy(&o.stdout).into_owned());
    }
    let why = String::from_utf8_lossy(&o.stderr);
    Err(failed(format!("failed: {}", why.trim())))
}

#[cfg(test)]
mod tests;
