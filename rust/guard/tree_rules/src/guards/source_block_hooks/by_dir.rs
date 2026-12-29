// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// A file holding a block that a command takes away or replaces through its directory, which the command's words do not name: one under a
// directory an `rm` or an `mv` takes, one a copy or a move lands on in the directory it names, and what a `git rm` or a `git mv` takes.
//
// Git says what lies under a directory: what it ignores and what another checkout there holds are left out, and outside a work tree
// (a scratch directory) nothing is held. A whole checkout goes freely, since its repository keeps the text, but not the one whose `.git`
// the other work trees stand on.

use std::path::Path;

use karo_os::tool::{ask, Said};
use karo_tree_walk::tree::written::git_operands;
use karo_tree_walk::tree::{reach, walk_judged, GitRun, Reach};

use super::under::{first_held, holding};
use super::{blocks, named, text_of};

// The first file holding a block that `cmd` takes or replaces so, or None.
pub(super) fn held_by_dir(cmd: &str, cwd: &str, home: &str) -> Option<String> {
    let walk = walk_judged(cmd, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let by_tool = walk.targets.iter().find_map(|t| {
        // a directory the command itself makes holds no file yet
        let Reach { taken, put } = reach(t, &|_| false);
        let dirs = taken.filter(|(_, deep)| *deep).map(|(p, _)| named(&p));
        let under = dirs.into_iter().flatten().find_map(|d| under_dir(&d));
        under.or_else(|| {
            put.iter()
                .flat_map(|(from, to)| landing(from, to, t.at.as_deref()))
                .find(|f| holds(f))
        })
    });
    by_tool.or_else(|| walk.gits.iter().find_map(by_git))
}

fn holds(path: &str) -> bool {
    text_of(path).is_some_and(|t| !blocks(&t).is_empty())
}

// The files a source written `from` becomes at `to`, in the directory it is put into: a glob's are those it matches from `at`.
fn landing(from: &str, to: &str, at: Option<&str>) -> Vec<String> {
    let from = if from.starts_with('/') {
        from.to_owned()
    } else {
        format!("{}/{from}", at.unwrap_or_default())
    };
    let Some((dir, _)) = to
        .rsplit_once('/')
        .filter(|(_, name)| name.contains(['*', '?', '[']))
    else {
        return vec![to.to_owned()];
    };
    let names = named(&from);
    let names = names.iter().filter_map(|f| f.rsplit('/').next());
    names.map(|name| format!("{dir}/{name}")).collect()
}

// The first file with a block under `dir`, a directory taken whole. A link is taken alone.
fn under_dir(dir: &str) -> Option<String> {
    let path = Path::new(dir);
    let git = path.join(".git");
    let spared = git.exists() && !git.join("worktrees").is_dir();
    if !path.is_dir() || path.is_symlink() || spared {
        return None;
    }
    taken(dir, &[".".to_owned()], &["--untracked"])
}

// The first file with a block among those git finds for `specs` where `at` stands.
fn taken(at: &str, specs: &[String], also: &[&str]) -> Option<String> {
    let top = ask(Path::new(at), "git", &["rev-parse", "--show-toplevel"], "");
    let top = Some(top).filter(Said::ok)?.out;
    first_held(&top, holding(at, specs, also))
}

// The first file with a block that a `git rm` or a `git mv` takes. One of the index alone (`--cached`) and a dry run take none.
fn by_git(run: &GitRun) -> Option<String> {
    let at = run.at.as_deref()?;
    let (mut ops, flags) = git_operands(&run.args, &["--pathspec-from-file"]);
    let dry = |f: &&str| *f == "--dry-run" || (!f.starts_with("--") && f.contains('n'));
    if flags.iter().any(dry) || flags.contains(&"--cached") {
        return None;
    }
    let also: &[&str] = match run.sub.as_str() {
        "rm" => &[],
        // a directory moved takes its untracked files too; the last word is where it goes
        "mv" => {
            ops.pop();
            &["--untracked"]
        }
        _ => return None,
    };
    // with nothing named git would search every file
    let specs: Vec<String> = ops.into_iter().map(str::to_owned).collect();
    (!specs.is_empty())
        .then(|| taken(at, &specs, also))
        .flatten()
}

#[cfg(test)]
mod tests;
