// Two sides' trees joined over their base, and what stands on it: `merge`, `revert`, `cherry-pick -n` and `merge-file`.

use std::collections::{BTreeMap, BTreeSet};

use super::lines::{joined, written, Style};
use super::state::{changes, Repo, Stages, Tree, Words};
use super::write::valued;
use super::{fails, Said};

// What two sides come to: the files settled, and each path left unmerged with its three texts and what stands on disk for it.
pub(super) struct Union {
    pub tree: Tree,
    pub stopped: BTreeMap<String, (Stages, String)>,
}

// The files `side` moved from where `base` has them, each by the path it had.
fn moved(base: &Tree, side: &Tree) -> BTreeMap<String, String> {
    let all = changes(base, side, true).into_iter();
    all.filter(|c| c.how == 'R')
        .map(|c| (c.old, c.path))
        .collect()
}

impl Repo {
    // `base`, `ours` and `theirs` joined, a stop marked with the two sides' `names`. A file one side moved is joined where it stands now.
    pub fn union(&self, [base, ours, theirs]: [&Tree; 3], names: [&str; 2]) -> Union {
        let [mut base, mut ours, mut theirs] = [base, ours, theirs].map(Clone::clone);
        let (mine, other) = (moved(&base, &ours), moved(&base, &theirs));
        for (was, now) in mine.iter().chain(&other) {
            let apart = mine
                .get(was)
                .zip(other.get(was))
                .is_some_and(|(m, o)| m != o);
            // two sides that moved one file apart: git stops, and nothing here does
            assert!(!apart, "the test's git in memory: {was} moved apart");
            for side in [&mut base, &mut ours, &mut theirs] {
                if let Some(text) = side.remove(was) {
                    side.insert(now.clone(), text);
                }
            }
        }
        let mut out = Union {
            tree: Tree::new(),
            stopped: BTreeMap::new(),
        };
        let paths: BTreeSet<&String> = base
            .keys()
            .chain(ours.keys())
            .chain(theirs.keys())
            .collect();
        for path in paths {
            let [b, o, t] = [&base, &ours, &theirs].map(|side| side.get(path));
            let settled = if o == t || b == t {
                Some(o.cloned())
            } else if b == o {
                Some(t.cloned())
            } else {
                None
            };
            let on_disk = match (settled, o, t) {
                (Some(text), ..) => {
                    out.tree.extend(text.map(|text| (path.clone(), text)));
                    continue;
                }
                (None, Some(o), Some(t)) => {
                    let (text, stops) =
                        self.both(path, [b.map_or("", String::as_str), o, t], names);
                    if stops == 0 {
                        out.tree.insert(path.clone(), text);
                        continue;
                    }
                    text
                }
                (None, one, other) => one.or(other).unwrap().clone(),
            };
            let stages = [b, o, t].map(Option::<&String>::cloned);
            out.stopped.insert(path.clone(), (stages, on_disk));
        }
        out
    }

    // The two sides of `path` by its merge driver: a driver the command has set to fail leaves our side and a stop.
    fn both(&self, path: &str, [base, ours, theirs]: [&str; 3], names: [&str; 2]) -> (String, i32) {
        let driver = self.driver(path);
        if driver.as_ref().is_some_and(|d| self.failing.contains(d)) {
            return (ours.to_owned(), 1);
        }
        let style = match driver.as_deref() {
            Some("union") => Style::Union,
            // a driver no fixture configures is the text one
            _ => Style::Marks,
        };
        let parts = joined(base, ours, theirs, style);
        written(&parts, style, [names[0], "", names[1]])
    }

    // The index and the disk made what `union` came to. Where a file the tree holds and git does not know would be written over, nothing
    // is changed and false given.
    pub fn take(&mut self, union: Union) -> bool {
        let mut next = union.tree;
        // a stopped path's text is put on disk with the rest, then the path is taken out of the index
        let stopped = union.stopped.iter();
        next.extend(stopped.map(|(path, (_, on_disk))| (path.clone(), on_disk.clone())));
        if self.blocked(&next) {
            return false;
        }
        self.stand_at(next);
        for (path, (stages, _)) in union.stopped {
            self.index.remove(&path);
            self.stages.insert(path, stages);
        }
        true
    }

    // Whether the tree could not be made `next` without losing what stands in it: a file changed on disk or untracked where `next` has
    // another.
    pub fn blocked(&self, next: &Tree) -> bool {
        let every = self.index.keys().chain(next.keys());
        let mut other = every.filter(|p| self.index.get(*p) != next.get(*p));
        other.any(|path| {
            let disk = std::fs::read_to_string(self.top.join(path)).ok();
            disk.is_some()
                && disk.as_ref() != self.index.get(path)
                && disk.as_ref() != next.get(path)
        })
    }

    // `cherry-pick -n [-m <n>] <rev>`: its change on its parent, a merge's on the parent `-m` names, laid over the index.
    pub fn pick(&mut self, args: &[&str]) -> Said {
        let (on, rest) = valued(args, "-m");
        let on = on.first().map(|n| n.parse::<usize>().unwrap() - 1);
        self.laid(Words::of(&rest).free[0], on, false)
    }

    // `revert --no-commit <rev>`: its change on its parent taken back out of the index.
    pub fn revert(&mut self, rev: &str) -> Said {
        self.laid(rev, None, true)
    }

    fn laid(&mut self, rev: &str, on: Option<usize>, back: bool) -> Said {
        let Some(c) = self.commit_of(rev) else {
            return fails(128);
        };
        if (c.parents.len() > 1 && on.is_none()) || !self.stages.is_empty() {
            return Said {
                err: format!(
                    "error: commit {} is a merge but no -m option was given.\nfatal: revert failed",
                    c.id
                ),
                ..fails(128)
            };
        }
        let parent = c
            .parents
            .get(on.unwrap_or(0))
            .and_then(|p| self.commit_of(p));
        let was = parent.map_or_else(Tree::new, |p| p.tree.clone());
        let (id, now, name) = (c.id.clone(), c.tree.clone(), format!("{} ", &c.id[..7]));
        let (base, theirs) = if back { (now, was) } else { (was, now) };
        let union = self.union([&base, &self.index, &theirs], ["HEAD", &name]);
        let stops = !union.stopped.is_empty();
        if !self.take(union) {
            return fails(1);
        }
        if back {
            std::fs::write(self.own.join("REVERT_HEAD"), format!("{id}\n")).unwrap();
        }
        fails(i32::from(stops))
    }

    // `revert --quit`, and the end of every commit: no merge or revert stands any more, the tree and the index as they are.
    pub fn quit(&self) -> Said {
        for name in ["MERGE_HEAD", "MERGE_MSG", "REVERT_HEAD"] {
            let _ = std::fs::remove_file(self.own.join(name));
        }
        fails(0)
    }

    // `merge-file -p <ours> <base> <theirs>`: the text, and as its exit how many stops it holds.
    pub fn merge_file(&self, from: &str, args: &[&str]) -> Said {
        let (_, args) = valued(args, "--diff-algorithm");
        let style = if args.contains(&"--diff3") {
            Style::Base
        } else if args.contains(&"--union") {
            Style::Union
        } else {
            Style::Marks
        };
        let files: Vec<&str> = args
            .iter()
            .filter(|a| !a.starts_with('-'))
            .copied()
            .collect();
        let texts = files
            .iter()
            .map(|f| std::fs::read_to_string(self.top.join(from).join(f)));
        let Ok(texts) = texts.collect::<Result<Vec<_>, _>>() else {
            return fails(255);
        };
        let parts = joined(&texts[1], &texts[0], &texts[2], style);
        let (out, code) = written(&parts, style, [files[0], files[1], files[2]]);
        Said { out, ..fails(code) }
    }
}
