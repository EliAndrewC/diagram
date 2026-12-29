// The cards and histories as they stand less what a change wrote there itself: its entry, and its words on a card. A change may be judged
// when both are written already: a fix made by hand has landed, and a builder writes them with the code. They say which rule and which
// attempts, so the reviewer who met them in a search would be told what it is asked to find. Nothing else is left out: an attempt that
// landed meanwhile is found. The bundle holds the decisions it wrote in alone, and the rest are searched at the commit the tree stood on:
// a builder goes on writing while the review runs, and what it writes in the tree then is the answer too (S2027).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use karo_gate_core::plan::git_line;

use super::super::histories::{self, ident_of};
use super::super::rule::HOME;

// The directory of a bundle that holds them.
const COPY: &str = "histories";

// What a change wrote itself: the files it is searched without, each as it stood before (None where it stood nowhere), and the entries left
// out of the others, by their headings or by the task a heading names.
#[derive(Default)]
pub(in crate::plan) struct Own {
    pub before: BTreeMap<String, Option<String>>,
    pub headings: BTreeSet<String>,
    pub ids: Vec<String>,
}

impl Own {
    // What `tasks` of the feature `number` wrote: any entry that names one of them. What their tree holds uncommitted is on no commit, so no
    // search meets it.
    pub(in crate::plan) fn of_tasks(number: &str, tasks: &[(String, String)]) -> Self {
        let of = |(task, _): &(String, String)| {
            // a standalone task's id stands alone
            if number.bytes().all(|b| b.is_ascii_digit()) {
                vec![format!("{number} {task}"), format!("F{number}.{task}")]
            } else {
                vec![task.clone()]
            }
        };
        let ids = tasks.iter().flat_map(of).collect();
        Self {
            ids,
            ..Self::default()
        }
    }

    // What `commit` of `tree` wrote. Its cards are taken as they stood before it; a history keeps what others wrote there since.
    pub(in crate::plan) fn of_commit(tree: &Path, commit: &str) -> Self {
        let diff = git_line(tree, &["show", "--format=", "-U0", commit, "--", HOME]);
        let names = [
            "show",
            "--format=",
            "--name-only",
            "--no-renames",
            commit,
            "--",
            HOME,
        ];
        let mut paths: Vec<String> = git_line(tree, &names).lines().map(str::to_owned).collect();
        paths.retain(|p| is_card(p));
        Self {
            before: as_before(tree, &format!("{commit}^"), paths),
            headings: written(&diff),
            ids: Vec::new(),
        }
    }

    fn holds(&self, heading: &str) -> bool {
        self.headings.contains(heading) || self.ids.iter().any(|id| names(heading, id))
    }
}

// Does `heading` name `id`, and not a longer one that opens with it?
fn names(heading: &str, id: &str) -> bool {
    heading.match_indices(id).any(|(at, _)| {
        let of = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
        !of(heading[..at].chars().next_back()) && !of(heading[at + id.len()..].chars().next())
    })
}

fn heading(line: &str) -> Option<&str> {
    line.strip_prefix("## ").map(str::trim)
}

// The file `path` of `tree` as the commit `rev` has it, None where it has none.
pub(in crate::plan) fn at(tree: &Path, rev: &str, path: &str) -> Option<String> {
    let text = git_line(tree, &["show", &format!("{rev}:{path}")]);
    (!text.is_empty()).then(|| text + "\n")
}

fn as_before(tree: &Path, rev: &str, paths: Vec<String>) -> BTreeMap<String, Option<String>> {
    // one git call for them all; a file the commit has not is given none
    let names: Vec<String> = paths.iter().map(|p| format!("{rev}:{p}")).collect();
    let texts = super::super::blobs(tree, &names);
    let texts = texts.into_iter().chain(std::iter::repeat(None));
    paths.into_iter().zip(texts).collect()
}

// Is `path` a decision's card?
fn is_card(path: &str) -> bool {
    let ident = path
        .strip_prefix(HOME)
        .and_then(|p| p.strip_suffix("/CLAUDE.md"));
    ident.is_some_and(|i| i.rfind('/') == Some(0))
}

// Is `path` a decision's history, or a part of it?
fn is_history(path: &str) -> bool {
    path.ends_with(".md") && path.split('/').any(|p| p == "history" || p == "history.md")
}

// The headings of the entries that `diff` writes; one that only moves to another file is taken from one and added to the other, and is not
// written.
fn written(diff: &str) -> BTreeSet<String> {
    let (mut added, mut gone) = (BTreeSet::new(), BTreeSet::new());
    let mut history = false;
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("diff --git ") {
            history = is_history(path);
        } else if let Some(h) = line.strip_prefix('+').and_then(heading) {
            if history {
                added.insert(h.to_owned());
            }
        } else if let Some(h) = line.strip_prefix('-').and_then(heading) {
            gone.insert(h.to_owned());
        }
    }
    added.retain(|h| !gone.contains(h));
    added
}

// A history's `text` less the entries of `own`.
fn less(text: &str, own: &Own) -> String {
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    for line in text.split_inclusive('\n') {
        if let Some(h) = heading(line) {
            inside = own.holds(h);
        }
        if !inside {
            out += line;
        }
    }
    out
}

// The decisions that `own` wrote in, their cards and histories less what it wrote, in a folder of the bundle `out`, which it returns, with the
// commit that the others are read at. A decision new with the change is an empty directory, which takes it out of a reading
// (`histories::laid_over`). Only these are written: a copy of every decision was 299 files and 5.7 MB a run (S2304).
pub(in crate::plan) fn copy(tree: &Path, out: &Path, own: &Own) -> PathBuf {
    let root = out.join(COPY);
    let commit = git_line(tree, &["rev-parse", "--short=12", "HEAD"]);
    let _ = std::fs::create_dir_all(&root);
    let _ = std::fs::write(root.join(histories::COMMIT), &commit);
    let texts = histories::at(tree, &commit);
    let mut wrote: BTreeSet<&str> = own.before.keys().map(|p| ident_of(p)).collect();
    let all = texts.iter().filter(|(p, _)| is_history(p));
    wrote.extend(
        all.filter(|(_, t)| less(t, own) != **t)
            .map(|(p, _)| ident_of(p)),
    );
    for ident in &wrote {
        let _ = std::fs::create_dir_all(root.join(HOME).join(ident));
    }
    // a file new with the change goes whole: its name alone would tell of it
    let old = own
        .before
        .iter()
        .filter_map(|(p, was)| Some((p, was.as_ref()?)));
    let kept = texts.iter().filter(|(p, _)| !own.before.contains_key(*p));
    for (path, text) in old.chain(kept).filter(|(p, _)| wrote.contains(ident_of(p))) {
        let to = root.join(path);
        let text = if is_history(path) {
            less(text, own)
        } else {
            text.clone()
        };
        let _ = std::fs::create_dir_all(to.parent().unwrap_or(&root));
        let _ = std::fs::write(to, text);
    }
    root
}

#[cfg(test)]
mod tests;
