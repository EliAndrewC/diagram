// The cards and histories as they stand less the entry a change wrote of itself. A change may be judged when its own entry is written
// already: a fix made by hand has landed, and a builder writes the entry with the code. That entry says which rule and which attempts, so
// the reviewer who met it in a search would be told what it is asked to find. Nothing else is left out: an attempt that landed meanwhile
// is found. Where no such entry stands, no copy is made and the tree itself is searched.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use l7r_gate_core::plan::git_line;

use super::super::rule::HOME;

// The directory of a bundle that holds the copy.
const COPY: &str = "histories";

// A change's own entries: by their headings, or by the task a heading names.
#[derive(Default)]
pub(in crate::plan) struct Own {
    pub headings: BTreeSet<String>,
    pub ids: Vec<String>,
}

impl Own {
    // The entries of `tasks` of the feature `number`: those their `tree` has written and not committed, and any that names one of them.
    pub(in crate::plan) fn of_tasks(tree: &Path, number: &str, tasks: &[(String, String)]) -> Self {
        let mut headings = written(&git_line(tree, &["diff", "-U0", "HEAD", "--", HOME]));
        for new in l7r_base::untracked::under(tree, &[HOME]) {
            if is_history(&new) {
                let text = std::fs::read_to_string(tree.join(&new)).unwrap_or_default();
                headings.extend(text.lines().filter_map(heading).map(str::to_owned));
            }
        }
        let of = |(task, _): &(String, String)| {
            // a standalone task's id stands alone
            if number.bytes().all(|b| b.is_ascii_digit()) {
                vec![format!("{number} {task}"), format!("F{number}.{task}")]
            } else {
                vec![task.clone()]
            }
        };
        let ids = tasks.iter().flat_map(of).collect();
        Self { headings, ids }
    }

    // The entries that `commit` of `tree` wrote.
    pub(in crate::plan) fn of_commit(tree: &Path, commit: &str) -> Self {
        let diff = git_line(tree, &["show", "--format=", "-U0", commit, "--", HOME]);
        Self {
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

// The decisions' cards and histories under `tree`, each by its path from there.
fn files(tree: &Path) -> Vec<(String, String)> {
    let list = |dir: &str| -> Vec<String> {
        let found = std::fs::read_dir(tree.join(dir)).into_iter().flatten();
        let names = found.flatten().map(|e| e.file_name());
        names
            .map(|n| format!("{dir}/{}", n.to_string_lossy()))
            .collect()
    };
    let mut paths = Vec::new();
    for ident in list(HOME) {
        paths.extend([format!("{ident}/CLAUDE.md"), format!("{ident}/history.md")]);
        paths.extend(list(&format!("{ident}/history")));
    }
    paths.retain(|p| p.ends_with(".md"));
    paths.sort();
    paths
        .into_iter()
        .filter_map(|p| Some((std::fs::read_to_string(tree.join(&p)).ok()?, p)))
        .map(|(text, p)| (p, text))
        .collect()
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

// The copy of `tree`'s cards and histories less the entries of `own`, written under the bundle `out`: its root; none where the tree holds
// no such entry.
pub(in crate::plan) fn copy(tree: &Path, out: &Path, own: &Own) -> Option<PathBuf> {
    let mut cut = false;
    let mut all = files(tree);
    for (_, text) in all.iter_mut().filter(|(p, _)| is_history(p)) {
        let left = less(text, own);
        cut |= left != *text;
        *text = left;
    }
    if !cut {
        return None;
    }
    let root = out.join(COPY);
    for (path, text) in all {
        let to = root.join(path);
        let _ = std::fs::create_dir_all(to.parent().unwrap_or(&root));
        let _ = std::fs::write(to, text);
    }
    Some(root)
}

#[cfg(test)]
mod tests;
