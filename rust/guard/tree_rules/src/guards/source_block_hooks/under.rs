// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// A git write that names a directory, a stash or a patch does not name the files it takes, so git is asked for them, before the command
// runs. Where git cannot say (a revision, a stash or a patch that a variable names or the same command makes), every tracked file the
// write can reach is read as taken.

use std::path::Path;

use l7r_os::tool::{ask, ask_git_private, Said};
use l7r_tree_walk::tree::written::{conflict_side, git_operands, git_writes, source_of, GitWrite};

use super::{blocks, text_of};

// The first file holding a block that a git write of `cmd` may take under a directory, from its repository's top, or None.
pub(super) fn held_under(cmd: &str, cwd: &str, home: &str) -> Option<String> {
    git_writes(cmd, cwd, home).iter().find_map(|w| {
        let specs: Vec<String> = w.paths.iter().filter_map(|p| wide(p, &w.at)).collect();
        if specs.is_empty() {
            return None;
        }
        let top = ask(
            Path::new(&w.at),
            "git",
            &["rev-parse", "--show-toplevel"],
            "",
        );
        // outside a repository git writes nothing
        let top = Some(top).filter(Said::ok)?.out;
        first_held(&top, taken(w, &top, &specs))
    })
}

// The first of `files`, each from the repository's `top`, that holds a block.
pub(super) fn first_held(top: &str, files: Vec<String>) -> Option<String> {
    files
        .into_iter()
        .find(|f| text_of(&format!("{top}/{f}")).is_some_and(|t| !blocks(&t).is_empty()))
}

// A written path as the pathspec git is asked with, where it may be more than one file: a directory, a glob (which git, given it quoted,
// matches at any depth) or git's own pathspec magic (`:/docs`), told from where git runs, `at`. None for a file's own name.
fn wide(path: &str, at: &str) -> Option<String> {
    let own = path
        .strip_prefix(at)
        .map(|p| p.trim_start_matches('/'))
        .filter(|p| p.starts_with(':'));
    if let Some(magic) = own {
        return Some(magic.to_owned());
    }
    (path.contains(['*', '?', '[']) || Path::new(path).is_dir()).then(|| path.to_owned())
}

// The files `w` takes under `specs`, each from the repository's `top`.
fn taken(w: &GitWrite, top: &str, specs: &[String]) -> Vec<String> {
    match w.sub.as_str() {
        // a stash's files and a patch's are placed from the top, wherever git runs
        "stash" => stash(w, top).unwrap_or_else(|| holding(top, &[top.to_owned()], &[])),
        "apply" => holding(top, &[top.to_owned()], &[]),
        _ => of_revision(w, specs).unwrap_or_else(|| holding(&w.at, specs, &[])),
    }
}

// The files a git answer names, NUL between them; None where git refused.
fn files(said: Said) -> Option<Vec<String>> {
    Some(said).filter(Said::ok).map(|s| {
        s.out
            .split('\0')
            .filter(|f| !f.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

// The files of `specs` that a `checkout` or a `restore` changes: those that differ from the revision, or, for a side of a conflict, those
// unmerged and those whose conflict was resolved, which `-m` writes out again. A `checkout` leaves a file the revision lacks as it stands;
// a `restore`, and a `checkout --no-overlay`, removes it. None where git does not know the revision, or an earlier git command of the
// same command may change the answer.
fn of_revision(w: &GitWrite, specs: &[String]) -> Option<Vec<String>> {
    if w.unsettled {
        return None;
    }
    let of = |words: &[&str]| {
        let mut all = words.to_vec();
        all.push("--");
        all.extend(specs.iter().map(String::as_str));
        files(ask_git_private(Path::new(&w.at), &w.at, &all))
    };
    let diff = ["diff", "--name-only", "-z", "--no-renames"];
    if conflict_side(&w.args) {
        let mut found = of(&[&diff[..], &["--diff-filter=U"]].concat())?;
        let undo = of(&["ls-files", "--full-name", "--resolve-undo", "-z"])?;
        // each a mode, an object and a stage, then the path past a tab
        found.extend(
            undo.iter()
                .filter_map(|l| Some(l.split_once('\t')?.1.to_owned())),
        );
        return Some(found);
    }
    if w.sub == "restore" {
        return of(&[&diff[..], &[source_of(&w.args)?]].concat());
    }
    let (ops, flags) = git_operands(&w.args, &[]);
    let rev = ops.first()?;
    if flags.contains(&"--no-overlay") {
        return of(&[&diff[..], &[rev]].concat());
    }
    of(&[&diff[..], &["--diff-filter=a", rev]].concat())
}

// The files a `stash pop` or `stash apply` brings, or may bring. A bare one after the command's own stash brings back what that stash took,
// which changes nothing, or, where it took nothing, the stash that is newest now: only the second is judged, since what the first took is
// not known before it runs. After any other move of the stashes a number no longer names the stash it does now, so each one standing is
// read. None where a variable names the stash, or git knows none by that name.
fn stash(w: &GitWrite, top: &str) -> Option<Vec<String>> {
    let (ops, _) = git_operands(&w.args, &[]);
    let named = ops.get(1).copied();
    let brought = |which: &str| {
        let show = ["stash", "show", "--name-only", "-z", "--no-renames", which];
        files(ask(Path::new(top), "git", &show, ""))
    };
    let standing = || {
        let list = ask(Path::new(top), "git", &["stash", "list", "--format=%H"], "").out;
        list.lines().map(str::to_owned).collect::<Vec<_>>()
    };
    let numbered = |n: &str| n.contains("@{") || n.bytes().all(|b| b.is_ascii_digit());
    let own = w.stashes[..] == ["push"];
    match named {
        None if own => Some(
            standing()
                .first()
                .and_then(|s| brought(s))
                .unwrap_or_default(),
        ),
        None if w.stashes.is_empty() => brought("stash@{0}"),
        Some(name) if w.stashes.is_empty() || !numbered(name) => brought(name),
        _ => Some(
            standing()
                .iter()
                .filter_map(|s| brought(s))
                .flatten()
                .collect(),
        ),
    }
}

// The tracked files of `specs`, asked where `at` stands, that hold the marker's words; with `--untracked` in `also`, those git neither tracks nor
// ignores too.
pub(super) fn holding(at: &str, specs: &[String], also: &[&str]) -> Vec<String> {
    // the marker's words alone, which git finds eight times as fast as its pattern: whose they are is `blocks`' to say
    let how = ["grep", "--full-name", "-l", "-z", "-I", "-i", "-F", "-e"];
    let mut grep = [&how[..], &["SOURCE: GM NOTES"], also, &["--"]].concat();
    grep.extend(specs.iter().map(String::as_str));
    files(ask(Path::new(at), "git", &grep, "")).unwrap_or_default()
}

#[cfg(test)]
mod tests;
