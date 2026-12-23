// The base against which the promotion's merge reads a conflicted plan file (`carry/sections/known.rs`). It is git's own base, but a
// section in it is taken from one side where that side's words equal a copy the merge knows, since that side then left the section
// unchanged. The copies known are the file's text at every real merge base, where the two commits have more than one (git's stage 1 is
// then a merge of them), and, for a section one side holds and the other does not, the copy in another plan file of the other side: a
// roll-over part or an archive part.

use std::path::Path;

use super::super::super::carry::{feature_dir, sections};
use super::super::super::unfinished::{git, lines};

// The heading lines `text` holds, a plan's `### T<n> ...`.
fn heads(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| l.starts_with("### T"))
        .map(str::trim_end)
        .collect()
}

// The texts of the plan parts and archive parts under `dir` at `commit`, `path` aside, that hold `head` as a line.
//
// # Errors
// A git call that fails.
fn holding(
    tree: &Path,
    commit: &str,
    dir: &str,
    path: &str,
    head: &str,
) -> Result<Vec<String>, String> {
    let (rc, out) = git(tree, &["grep", "-l", "-F", "-e", head, commit, "--", dir])?;
    match rc {
        0 => {}
        1 => return Ok(Vec::new()),
        _ => return Err(format!("git grep at {commit} failed: {}", out.trim())),
    }
    let prefix = format!("{commit}:");
    let mut texts = Vec::new();
    for file in lines(&out) {
        let file = file.strip_prefix(&prefix).unwrap_or(&file).to_owned();
        // a roll-over part (`plan/<nn>-...md`) or an archive part, never the file merged
        let part = file.starts_with(&format!("{dir}plan/")) || file.contains("plan-done");
        if file != path && part {
            let text = git(tree, &["show", &format!("{commit}:{file}")])?.1;
            // the grep also finds a longer heading that begins with `head`
            if text.lines().any(|l| l.trim_end() == head) {
                texts.push(text);
            }
        }
    }
    Ok(texts)
}

// The texts of `path` at each real merge base of `commits`, where they have more than one (a criss-cross); none where they have one,
// git's stage 1 being that base. A base that lacks the file is left out.
//
// # Errors
// A git call that cannot be started.
pub(super) fn real_bases(
    tree: &Path,
    path: &str,
    commits: [&str; 2],
) -> Result<Vec<String>, String> {
    let mut bases = Vec::new();
    let all = lines(&git(tree, &["merge-base", "--all", commits[0], commits[1]])?.1);
    if all.len() > 1 {
        for b in &all {
            let (rc, text) = git(tree, &["show", &format!("{b}:{path}")])?;
            if rc == 0 {
                bases.push(text);
            }
        }
    }
    Ok(bases)
}

// `base` (git's stage 1 of the plan file `path`) as the section rule is to read it, `sides` each side's commit and text (the file's
// opening comment).
//
// # Errors
// A git call that cannot be started.
pub(super) fn base(
    tree: &Path,
    path: &str,
    base: &str,
    sides: [(&str, &str); 2],
) -> Result<String, String> {
    let [(our_commit, ours), (their_commit, theirs)] = sides;
    let bases = real_bases(tree, path, [our_commit, their_commit])?;
    // a section one side holds and the other not: the other's copy in another of its plan files
    let dir = feature_dir(path);
    let mut copies = Vec::new();
    for (text, other, at) in [(ours, theirs, their_commit), (theirs, ours, our_commit)] {
        let held = heads(other);
        for head in heads(text).into_iter().filter(|h| !held.contains(h)) {
            for copy in holding(tree, at, &dir, path, head)? {
                if !copies.contains(&copy) {
                    copies.push(copy);
                }
            }
        }
    }
    Ok(sections::known::based(base, &bases, &copies, ours, theirs))
}

#[cfg(test)]
mod tests;
