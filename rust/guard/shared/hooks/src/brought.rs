// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
// PROCESS: README_WRITTEN_BY_GM.readme_refused
// The files a git write brings that its words do not name, asked of git before the command runs: what a stash holds, for the guard of the
// GM's source blocks and the README guard.

use std::path::Path;

use karo_os::tool::{ask, Said};
use karo_tree_walk::tree::written::{git_operands, GitWrite};

// The files a git answer names, NUL between them; None where git refused.
#[must_use]
pub fn files(said: Said) -> Option<Vec<String>> {
    Some(said).filter(Said::ok).map(|s| {
        s.out
            .split('\0')
            .filter(|f| !f.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

// The files a `stash pop` or `stash apply` brings, or may bring, from the repository's `top`, one it held untracked among them. A bare one after the command's own stash brings back what that stash took,
// which changes nothing, or, where it took nothing, the stash that is newest now: only the second is judged, since what the first took is
// not known before it runs. After any other move of the stashes a number no longer names the stash it does now, so each one standing is
// read. None where a variable names the stash, or git knows none by that name.
#[must_use]
pub fn stash(w: &GitWrite, top: &str) -> Option<Vec<String>> {
    let (ops, _) = git_operands(&w.args, &[]);
    let named = ops.get(1).copied();
    let brought = |which: &str| {
        let show = [
            "stash",
            "show",
            "--include-untracked",
            "--name-only",
            "-z",
            "--no-renames",
            which,
        ];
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

#[cfg(test)]
mod tests;
