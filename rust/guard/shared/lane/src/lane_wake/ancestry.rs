// Which commits (the waiting hand-ins', an open batch's changes) a ref already holds, asked in two spawns however many they are:
// asked by one `git merge-base --is-ancestor` a commit, hundreds of waiting hand-ins took up half of a pool-idle Stop. The waiting
// hand-ins' answers are kept in the Stop's one reading ([`super::Reading::on_main`], [`super::Reading::on_develop`]):
//
// - `git cat-file --batch-check` resolves each commit as written to its object, and says which are missing or no commit: one of
//   those is not held;
// - `git rev-list --stdin ^<main>` lists every commit the resolved ones reach that main does not: a commit is main's ancestor
//   exactly when it is not listed (it reaches itself). One walk, from the hand-ins down to main, for all of them.
//
// A git that cannot be started or fails holds none.

use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

// `git -C common <args>` fed `ask` on its stdin: its stdout where it started and succeeded, else none.
fn piped(common: &Path, args: &[&str], ask: String) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(common).args(args);
    l7r_base::spawn::fed(&mut cmd, ask)
        .ok()
        .filter(|d| d.status.success())
        .map(|d| String::from_utf8_lossy(&d.stdout).into_owned())
}

// Of `commits` (as written), those the ref `main` of the repository at `common` contains by ancestry; no git spawned for none.
#[must_use]
pub fn contained<'a>(
    common: &Path,
    commits: impl IntoIterator<Item = &'a str>,
    main: &str,
) -> HashSet<String> {
    let asked: Vec<&str> = commits.into_iter().collect();
    held(common, &asked, main)
}

// [`contained`]'s work over the commits collected, outside its generic body: a closure there is one function a caller's type,
// and the coverage run counts a line no test runs in any one of them as unreached.
fn held(common: &Path, asked: &[&str], main: &str) -> HashSet<String> {
    if asked.is_empty() {
        return HashSet::new();
    }
    let ask: String = asked.iter().flat_map(|c| [*c, "\n"]).collect();
    let check = ["cat-file", "--batch-check=%(objectname) %(objecttype)"];
    let Some(kinds) = piped(common, &check, ask) else {
        return HashSet::new();
    };
    // one reply line an ask, in order: `<oid> commit`, else `<name> missing` (or `ambiguous`, or another kind)
    let resolved: Vec<(&str, &str)> = asked
        .iter()
        .zip(kinds.lines())
        .filter_map(|(c, l)| {
            l.split_once(' ')
                .filter(|(_, kind)| *kind == "commit")
                .map(|(oid, _)| (*c, oid))
        })
        .collect();
    if resolved.is_empty() {
        return HashSet::new();
    }
    let walk: String = resolved.iter().flat_map(|(_, oid)| [*oid, "\n"]).collect();
    let Some(off) = piped(common, &["rev-list", "--stdin", &format!("^{main}")], walk) else {
        return HashSet::new();
    };
    let off: HashSet<&str> = off.lines().collect();
    resolved
        .into_iter()
        .filter(|(_, oid)| !off.contains(oid))
        .map(|(c, _)| c.to_owned())
        .collect()
}

#[cfg(test)]
mod tests;
