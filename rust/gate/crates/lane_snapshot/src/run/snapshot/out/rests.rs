// A COMMIT THAT RESTS ON A HELD CHANGE'S NEW PATHS (repair r674, batch lane-628 on 2026-12-20): git's pick reads "built on" only
// where it stops, and a pick does not stop on a file added into a directory the held change made - git makes the directory - nor on an
// edit its rename detection lays on a moved file's old path. lane-628 held out 497 T92, the gate crates' split (`e669a92ae9`), and
// picked the merge on it (`6fe654eb50`, fix-up r670 taken into `staging` after the split) as what it changes against its first parent:
// the pick went through and left `land_filing/src/fast_track/spec_files/rolled_parts/tests.rs` alone in a crate directory with no
// `Cargo.toml`, every cargo call of the lane's gate refused for the workspace's `gate/crates/*` member, a red that names no unit. So a
// commit whose change touches a path a held change added, or a path under a directory it made, is BUILT ON it and leaves with it, as a
// stopped pick's does - read before any pick, from the held changes' own diffs.
//
// THE BATCH'S OWN FIX-UP IS NEVER BUILT ON (468 T176), so its change on those paths is left out instead (499 T59; lane-628's fix-up
// r671, e94df64aaa, touched 13 crates of 497 T92's split): a fix-up whose change touches them is never picked whole but taken hunk by
// hunk (`red::hunks::carry_leaving`), those paths left as the candidate has them - absent - and the rest of it compiled and committed.
// A bisection's prefix takes it the same way (501 T29, `red::bisect::ride`), but by what the PREFIX lacks ([`lacked`]), not by the held
// changes alone: a change later in the chain made its directories as a held one did, and no prefix before it holds them.

use std::collections::HashSet;
use std::path::Path;

use super::super::super::git;

// What the held changes made: each path one of them added and each directory it made, read without renames (a moved file's new path
// is a path added).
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
pub(super) fn made_by(tree: &Path, held: &[String]) -> Made {
    let mut made = Made::default();
    for h in held {
        made.add(tree, &format!("{h}^1"), h);
    }
    made
}

impl Made {
    // What commit `to` holds that commit `from` lacks, added: its paths and its directories.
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

// The paths of the batch's fix-up `fix` that rest on what `tree`'s HEAD lacks of the tree the fix-up was made on: a path its parent
// holds and HEAD does not, or one under a directory so (501 T29). None where HEAD holds all its parent does.
pub(in crate::run) fn lacked(tree: &Path, fix: &str) -> Vec<String> {
    let mut made = Made::default();
    made.add(tree, "HEAD", &format!("{fix}^1"));
    under(tree, fix, &made)
}

// The paths commit `to` changes against `from`, without renames, those of `filter`'s status alone where it is given.
fn changed(tree: &Path, from: &str, to: &str, filter: Option<&str>) -> Vec<String> {
    let only = filter.map(|f| format!("--diff-filter={f}"));
    let mut args = vec!["diff", "--no-renames", "--name-only"];
    args.extend(only.as_deref());
    args.extend([from, to]);
    git(tree, &args).1.lines().map(str::to_owned).collect()
}

// Whether commit `c` touches, against its first parent, a path `made` holds or one under a directory it made.
pub(super) fn rests_on(tree: &Path, c: &str, made: &Made) -> bool {
    !under(tree, c, made).is_empty()
}

// The paths commit `c` changes against its first parent that `made` holds or that lie under a directory it made (499 T59: the batch's
// fix-up takes its change without them).
pub(super) fn under(tree: &Path, c: &str, made: &Made) -> Vec<String> {
    if made.paths.is_empty() {
        return Vec::new();
    }
    changed(tree, &format!("{c}^1"), c, None)
        .into_iter()
        .filter(|p| made.paths.contains(p) || dirs_of(p).any(|d| made.dirs.contains(d)))
        .collect()
}
