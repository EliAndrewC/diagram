//! A change APPLIED AGAIN files no task line the base already holds (464 T134): after the no-commit form's pick ([`super::apply`]),
//! and before the commit form commits (464 T137, [`picked`]),
//! a `specs/*/tasks.md` the applied commit changes loses each task box the pick ADDED (against HEAD) whose id HEAD already holds
//! with the same words - the box ticked or open alike - with the lines under it the pick added beside it, so the id stands once.
//!
//! WHY: an eject's revert keeps `specs/` (`land/eject_revert.rs`), so a repair that re-applies the ejected change meets the task
//! lines it filed already standing; git's text merge of the pick placed the box again where its hunk's context matched - repair
//! r70's re-application of bc9b5655b5 (393e7566a1, a clean pick) filed 464 T126's box a second time after T128 while the first stood
//! (develop's snapshot 8ec3d29d88, lines 26 and 30), caught only by the landing gate's spec-lint. 461 T240's merge driver runs on
//! the pulls of main alone, so no merge rule saw it.
//!
//! A box under an id HEAD holds with OTHER words is another task, not this one again: kept, for spec-lint's duplicate-id check to
//! name (464 T131) - dropping it would lose a task silently. A box the change ticked is no second line: the id's count does not grow.

use std::collections::HashMap;
use std::path::Path;

use super::super::unfinished::{git, index_paths, lines};
use super::ledger::NO_UNION;
use super::{spec_file, NO_DRIVER};

/// A task box's id and its words: `- [ ] T126 words` or `- [x] T126 words` as `("T126", "words")`.
fn task(line: &str) -> Option<(&str, &str)> {
    let rest = ["- [ ] ", "- [x] ", "- [X] "]
        .iter()
        .find_map(|b| line.strip_prefix(b))?;
    let (id, words) = rest.split_once(' ').unwrap_or((rest, ""));
    let digits = id.strip_prefix('T')?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then_some((id, words.trim_end()))
}

/// Each id's boxes in `text`: their words.
fn boxes(text: &str) -> HashMap<&str, Vec<&str>> {
    let mut out: HashMap<&str, Vec<&str>> = HashMap::new();
    for (id, words) in text.lines().filter_map(task) {
        out.entry(id).or_default().push(words);
    }
    out
}

/// The line numbers (1-based) of the new side a `git diff -U0` adds.
fn added(diff: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut at = 0;
    for line in diff.lines() {
        if let Some(head) = line.strip_prefix("@@ ") {
            // `-a[,b] +c[,d] @@`: the new side opens at c
            at = head
                .split(' ')
                .find_map(|w| w.strip_prefix('+'))
                .and_then(|w| w.split(',').next()?.parse().ok())
                .unwrap_or(0);
        } else if line.starts_with('+') && !line.starts_with("+++") {
            out.push(at);
            at += 1;
        }
    }
    out
}

/// `merged` without each box at an `added` line whose id `base` holds with its words and that `merged` holds more often than `base`,
/// with the added lines under it; the ids dropped.
fn dropped(base: &str, merged: &str, added: &[usize]) -> (String, Vec<String>) {
    let (held, now) = (boxes(base), boxes(merged));
    let mut extra: HashMap<&str, usize> = now
        .iter()
        .filter_map(|(id, all)| {
            let was = held.get(id)?.len();
            (all.len() > was).then(|| (*id, all.len() - was))
        })
        .collect();
    let (mut out, mut ids) = (String::new(), Vec::new());
    let mut dropping = false;
    for (n, line) in merged.split_inclusive('\n').enumerate() {
        let fresh = added.contains(&(n + 1));
        let under = line.starts_with([' ', '\t']) && !line.trim().is_empty();
        dropping &= fresh && under;
        if let Some((id, words)) = task(line).filter(|_| fresh) {
            let left = extra.get_mut(id).filter(|left| **left > 0);
            if let Some(left) = left.filter(|_| held[id].contains(&words)) {
                *left -= 1;
                dropping = true;
                ids.push(id.to_owned());
                continue;
            }
        }
        if !dropping {
            out.push_str(line);
        }
    }
    (out, ids)
}

/// Each `specs/*/tasks.md` `sha` changes, in `root`'s working tree, without the boxes the apply filed again (the module's doc),
/// staged; each file so changed with the ids dropped.
pub(super) fn again(root: &Path, sha: &str) -> Result<Vec<String>, String> {
    let names = lines(
        &git(
            root,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", sha],
        )?
        .1,
    );
    let mut said = Vec::new();
    for path in names.iter().filter(|p| spec_file(p, "tasks.md")) {
        let (rc, base) = git(root, &["show", &format!("HEAD:{path}")])?;
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        let (held, now) = (boxes(&base), boxes(&text));
        let grew = now
            .iter()
            .any(|(id, all)| held.get(id).is_some_and(|was| all.len() > was.len()));
        if rc != 0 || !grew {
            continue;
        }
        let diff = git(
            root,
            &[
                "diff",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                "HEAD",
                "--",
                path,
            ],
        )?
        .1;
        let (kept, ids) = dropped(&base, &text, &added(&diff));
        if ids.is_empty() {
            continue;
        }
        std::fs::write(root.join(path), kept).map_err(super::super::io)?;
        git(root, &["add", "--", path])?;
        said.push(format!(
            "{path} (a task line the base holds, dropped: {})",
            ids.join(", ")
        ));
    }
    Ok(said)
}

/// THE COMMIT FORM'S CLEAN PICK (464 T137): `sha` picked onto `root`'s HEAD uncommitted, the boxes it filed again dropped
/// ([`again`]), then committed as the pick would have - its message and authorship kept (`commit -C`), no hook run - or nothing
/// committed where nothing is left staged (every change already in HEAD); the files so changed. WHY: `git cherry-pick` commits a
/// clean pick at once, so T134's drop ran in the no-commit form alone and `make carry` of the r70 re-apply filed T126 twice.
/// None where the pick did not apply cleanly, the tree as it was: a conflict is undone (`reset --merge`, the abort's own) for the
/// carry's committed pick to meet it again and leave it standing for `--continue`, as it always has - a `-n` pick writes no
/// `CHERRY_PICK_HEAD` to continue. Label: the algorithmically easier route (one pick more, on a conflict alone).
pub(super) fn picked(root: &Path, sha: &str) -> Result<Option<Vec<String>>, String> {
    // a test's stand-in for a `-n` pick that failed where the committed pick then applies (464 T155: the carry's `rc == 0` path)
    #[cfg(test)]
    if NOT_PICKED.get() {
        return Ok(None);
    }
    let pick = ["-c", NO_DRIVER, "-c", NO_UNION, "cherry-pick", "-n", sha];
    if git(root, &pick)?.0 != 0 {
        if !index_paths(root)?.0.is_empty() {
            git(root, &["reset", "-q", "--merge"])?;
        }
        return Ok(None);
    }
    let kept = again(root, sha)?;
    if git(root, &["diff", "--cached", "--quiet"])?.0 != 0 {
        let (rc, out) = git(root, &["commit", "-q", "--no-verify", "-C", sha])?;
        if rc != 0 {
            return Err(format!(
                "the commit of {sha}'s pick failed: {}",
                lines(&out).join(" | ")
            ));
        }
    }
    Ok(Some(kept))
}

#[cfg(test)]
thread_local! {
    /// Set by a test: [`picked`] answers None at once, as a `-n` pick that did not apply.
    pub(super) static NOT_PICKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
mod tests;
