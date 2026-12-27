// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The README a git command removes, renames or puts in place. The walk's target for such a command is the tree git runs in, so the
// files are read from its words, as `Walk.gits` gives them.

use l7r_tree_walk::tree::written::{discard, git_operands};
use l7r_tree_walk::tree::{normpath, GitRun};

use super::named;

// The pathspecs of the files `run` changes, as written, or None where it changes none: a dry run, a `restore` of the index alone, and a
// `checkout` or `restore` that puts the committed text back (`discard`) change nothing the GM wrote and committed; `discard_hooks`
// guards the uncommitted. A `checkout`'s branch is among them, since only the disk tells it from a file.
fn files(run: &GitRun) -> Option<Vec<&str>> {
    let mut valued = match run.sub.as_str() {
        "rm" => vec!["--pathspec-from-file"],
        "mv" => vec![],
        "clean" => vec!["-e", "--exclude"],
        "checkout" => vec!["-b", "-B", "--orphan", "--conflict", "--pathspec-from-file"],
        "restore" => vec!["-s", "--source", "--conflict", "--pathspec-from-file"],
        "merge-file" => vec!["-L", "--marker-size", "--diff-algorithm"],
        _ => return None,
    };
    if run.sub == "clean" {
        // a cluster that ends in `e` takes its pattern from the next word (`-fde p`)
        let ends = |a: &&str| {
            a.starts_with('-') && !a.starts_with("--") && a.find('e') == Some(a.len() - 1)
        };
        valued.extend(run.args.iter().map(String::as_str).filter(ends));
    }
    let (mut ops, flags) = git_operands(&run.args, &valued);
    // a flag by its long name, or by its letter alone or in a cluster (`-nfd`), whose `e` begins `clean`'s pattern
    let has = |long: &str, short: char| {
        flags.iter().any(|f| {
            *f == long
                || (!f.starts_with("--") && f.chars().take_while(|c| *c != 'e').any(|c| c == short))
        })
    };
    let spared = match run.sub.as_str() {
        "checkout" => discard(&run.sub, &run.args),
        "restore" => {
            discard(&run.sub, &run.args) || (has("--staged", 'S') && !has("--worktree", 'W'))
        }
        // the merge is written over its first file, the others read, unless it is printed
        "merge-file" => {
            ops.truncate(1);
            has("--stdout", 'p')
        }
        _ => has("--dry-run", 'n'),
    };
    (!spared).then_some(ops)
}

// The path of a git pathspec, its magic read past (`:/F`, `:(top)F`), taken from where git runs; None for one that excludes (`:!F`,
// `:^F`, `:(exclude)F`).
fn pathspec(word: &str) -> Option<&str> {
    if let Some((magic, path)) = word.strip_prefix(":(").and_then(|r| r.split_once(')')) {
        return (!magic.contains("exclude")).then_some(path);
    }
    if word.starts_with(":!") || word.starts_with(":^") {
        return None;
    }
    Some(word.strip_prefix(":/").unwrap_or(word))
}

// The README in the tree that `run` changes (`tree` says where it lies), or None.
pub(super) fn hit(run: &GitRun, tree: &dyn Fn(&str) -> bool) -> Option<String> {
    let files = files(run)?;
    let last = files.len().saturating_sub(1);
    let by_name = files.iter().enumerate().find_map(|(k, word)| {
        let file = pathspec(word)?;
        if !named(file) {
            return None;
        }
        // PROCESS: README_WRITTEN_BY_GM.unresolved_refused
        // a place only the shell can tell: an `mv`'s destination counts, failing closed, as a plain `mv`'s does
        if file.contains(['$', '`']) {
            return (run.sub == "mv" && k == last).then(|| file.to_owned());
        }
        let path = if file.starts_with('/') {
            normpath(file)
        } else {
            normpath(&format!("{}/{file}", run.at.as_deref()?))
        };
        tree(&path).then_some(path)
    });
    by_name.or_else(|| super::by_dir::by_git(run, &files, tree))
}
