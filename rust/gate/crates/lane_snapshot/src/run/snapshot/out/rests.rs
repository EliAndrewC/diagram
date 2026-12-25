// A commit that rests on paths a held change made. A pick that stops shows that a commit is built on a held change, but not every
// such commit stops. Git makes a missing directory when a commit adds a file to it, and its rename detection lays an edit of a
// moved file at the file's old path. So where the held change split a crate in several, a later commit that adds a file to a new
// crate is picked clean and leaves a crate directory with no `Cargo.toml`: cargo refuses the whole workspace, a red that names no
// unit. A commit whose change touches a path a held change added, or a path under a directory it made, is therefore built on it and
// leaves with it. This is read from the held changes' own diffs before any pick.
//
// The batch's own fix-up is never read as built on, so its change on those paths is left out instead: it is taken hunk by hunk
// (`red::hunks::carry_leaving`), those paths left as the candidate has them, absent, and the rest of it compiled and committed. A
// bisection's prefix takes the fix-up the same way (`red::bisect::ride`), but leaves out what the prefix lacks ([`lacked`]) and not
// only what the held changes made, since a change later in the chain may have made directories that no prefix before it holds.

use std::collections::HashSet;
use std::path::Path;

use super::super::super::git;

// What the held changes made: each path one of them added and each directory it made. Renames are not read as such, so a moved
// file's new path is a path added.
#[derive(Debug, Default)]
pub(super) struct Made {
    paths: HashSet<String>,
    dirs: HashSet<String>,
}

// The directories above `path`, nearest first, the tree's root left out.
fn dirs_of(path: &str) -> impl Iterator<Item = &str> {
    path.char_indices()
        .filter(|(_, c)| *c == '/')
        .map(|(i, _)| &path[..i])
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
}

// What `held` made in `tree`'s repository, each against its first parent.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too
pub(super) fn made_by(tree: &Path, held: &[String]) -> Made {
    let mut made = Made::default();
    for h in held {
        made.add(tree, &format!("{h}^1"), h);
    }
    made
}

impl Made {
    // Adds what commit `to` holds and commit `from` lacks: its paths and its directories.
    fn add(&mut self, tree: &Path, from: &str, to: &str) {
        let before: HashSet<String> = git(tree, &["ls-tree", "-r", "-d", "--name-only", from])
            .1
            .lines()
            .map(str::to_owned)
            .collect();
        for p in changed(tree, from, to, Some("A")) {
            self.dirs.extend(
                dirs_of(&p)
                    .filter(|d| !before.contains(*d))
                    .map(str::to_owned),
            );
            self.paths.insert(p);
        }
    }
}

// The paths of the batch's fix-up `fix` that rest on what `tree`'s HEAD lacks of the tree the fix-up was made on: a path that its
// parent holds and HEAD does not, or one under such a directory. None where HEAD holds all its parent does.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too
pub(in crate::run) fn lacked(tree: &Path, fix: &str) -> Vec<String> {
    let mut made = Made::default();
    made.add(tree, "HEAD", &format!("{fix}^1"));
    under(tree, fix, &made)
}

// The paths commit `to` changes against `from`, renames not read as such; only those of the status `filter` where it is given.
fn changed(tree: &Path, from: &str, to: &str, filter: Option<&str>) -> Vec<String> {
    let only = filter.map(|f| format!("--diff-filter={f}"));
    let mut args = vec!["diff", "--no-renames", "--name-only"];
    args.extend(only.as_deref());
    args.extend([from, to]);
    git(tree, &args).1.lines().map(str::to_owned).collect()
}

// Whether commit `c` touches, against its first parent, a path `made` holds or one under a directory it made.
// PROCESS: RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too
pub(super) fn rests_on(tree: &Path, c: &str, made: &Made) -> bool {
    !under(tree, c, made).is_empty()
}

// The paths commit `c` changes against its first parent that `made` holds or that lie under a directory it made.
pub(super) fn under(tree: &Path, c: &str, made: &Made) -> Vec<String> {
    if made.paths.is_empty() {
        return Vec::new();
    }
    changed(tree, &format!("{c}^1"), c, None)
        .into_iter()
        .filter(|p| made.paths.contains(p) || dirs_of(p).any(|d| made.dirs.contains(d)))
        .collect()
}
