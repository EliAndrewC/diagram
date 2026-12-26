// The cards and histories as they stand less what a change wrote there itself: its entry, and its words on a card. A change may be judged
// when both are written already: a fix made by hand has landed, and a builder writes them with the code. They say which rule and which
// attempts, so the reviewer who met them in a search would be told what it is asked to find. Nothing else is left out: an attempt that
// landed meanwhile is found. Where the change wrote nothing there, no copy is made and the tree itself is searched.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use l7r_gate_core::plan::git_line;

use super::super::rule::HOME;

// The directory of a bundle that holds the copy.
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
    // What `tasks` of the feature `number` wrote: all that their `tree` holds uncommitted, and any entry that names one of them.
    pub(in crate::plan) fn of_tasks(tree: &Path, number: &str, tasks: &[(String, String)]) -> Self {
        let names = ["diff", "--name-only", "--no-renames", "HEAD", "--", HOME];
        let mut paths: Vec<String> = git_line(tree, &names).lines().map(str::to_owned).collect();
        paths.extend(l7r_base::untracked::under(tree, &[HOME]));
        paths.retain(|p| is_history(p) || is_card(p));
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
            before: as_before(tree, "HEAD", paths),
            headings: BTreeSet::new(),
            ids,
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
    let of = |p: String| (at(tree, rev, &p), p);
    paths.into_iter().map(of).map(|(t, p)| (p, t)).collect()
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

// The decisions' cards and histories under `tree`, each by its path from there.
fn files(tree: &Path) -> BTreeMap<String, String> {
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
    let read = |p: String| {
        let text = std::fs::read_to_string(tree.join(&p)).ok()?;
        Some((p, text))
    };
    paths.into_iter().filter_map(read).collect()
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

// The copy of `tree`'s cards and histories less what `own` wrote, written under the bundle `out`: its root; none where it wrote nothing there.
pub(in crate::plan) fn copy(tree: &Path, out: &Path, own: &Own) -> Option<PathBuf> {
    let mut cut = !own.before.is_empty();
    let mut all = files(tree);
    for (path, was) in &own.before {
        // a file new with the change goes whole: its name alone would tell of it
        all.remove(path);
        all.extend(was.iter().map(|text| (path.clone(), text.clone())));
    }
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
