// Two sides' trees joined over their base, and what stands on it: `merge`, `revert`, `cherry-pick` and `merge-file`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use super::lines::{joined, written, Style};
use super::runs::{merged_runs, runs};
use super::state::{changes, Repo, Stages, Tree, Words};
use super::write::{valued, UNSIGNED};
use super::{fails, refused, Said};

// What two sides come to: the files settled, and each path left unmerged with its three texts and what stands on disk for it.
pub(super) struct Union {
    pub tree: Tree,
    pub stopped: BTreeMap<String, (Stages, String)>,
}

// The commit a pick that stands is of.
const PICKED: &str = "CHERRY_PICK_HEAD";

// How two sides that changed the same lines are joined by the values `-X` was given: marked, or their side's lines taken.
pub(super) fn favoring(sides: &[&str]) -> Style {
    match sides {
        [] => Style::Marks,
        ["theirs"] => Style::Theirs,
        _ => panic!("the test's git in memory: -X {sides:?}"),
    }
}

// The files `side` moved from where `base` has them, each by the path it had.
fn moved(base: &Tree, side: &Tree) -> BTreeMap<String, String> {
    let all = changes(base, side, true).into_iter();
    all.filter(|c| c.how == 'R')
        .map(|c| (c.old, c.path))
        .collect()
}

// Has the three trees of a join hold each file that one side moved where it stands now. Returned: the paths of those the other side took
// away, at which git stops. Where the other side has a file of its own at that path, the two are two new files under one name.
fn follow([base, ours, theirs]: [&mut Tree; 3]) -> BTreeSet<String> {
    let (mine, other) = (moved(base, ours), moved(base, theirs));
    let mut lost = BTreeSet::new();
    for (was, now) in mine.iter().chain(&other) {
        let both = mine.get(was).zip(other.get(was));
        // two sides that moved one file apart: git stops, and nothing here does
        let apart = both.is_some_and(|(m, o)| m != o);
        assert!(!apart, "the test's git in memory: {was} moved apart");
        let beside = if mine.contains_key(was) {
            &theirs
        } else {
            &ours
        };
        if both.is_none() && !beside.contains_key(was) {
            let text = base.remove(was).unwrap();
            if !beside.contains_key(now) {
                base.insert(now.clone(), text);
                lost.insert(now.clone());
            }
            continue;
        }
        for side in [&mut *base, &mut *ours, &mut *theirs] {
            if let Some(text) = side.remove(was) {
                side.insert(now.clone(), text);
            }
        }
    }
    lost
}

impl Repo {
    // `base`, `ours` and `theirs` joined, a stop written in `style`, marked with the two sides' `names`. A file one side moved is joined where it stands now.
    pub fn union(&self, [base, ours, theirs]: [&Tree; 3], names: [&str; 2], style: Style) -> Union {
        let [mut base, mut ours, mut theirs] = [base, ours, theirs].map(Clone::clone);
        let lost = follow([&mut base, &mut ours, &mut theirs]);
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
            let settled = if lost.contains(path) {
                None
            } else if o == t || b == t {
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
                        self.both(path, [b.map_or("", String::as_str), o, t], names, style);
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
    fn both(
        &self,
        path: &str,
        [base, ours, theirs]: [&str; 3],
        names: [&str; 2],
        style: Style,
    ) -> (String, i32) {
        let driver = self.driver(path);
        if driver.as_ref().is_some_and(|d| self.failing.contains(d)) {
            return (ours.to_owned(), 1);
        }
        let style = match driver.as_deref() {
            Some("union") => Style::Union,
            // a driver no fixture configures is the text one
            _ => style,
        };
        let parts = joined([base, ours, theirs], style, merged_runs);
        written(&parts, style, [names[0], "", names[1]])
    }

    // The index and the disk made what `union` came to. Where a file git would not write over is in the way, nothing is changed and that
    // file is given, as [`Repo::in_the_way`] names it.
    pub fn take(&mut self, union: Union) -> Result<(), (String, &'static str)> {
        let mut next = union.tree;
        // a stopped path's text is put on disk with the rest, then the path is taken out of the index
        let stopped = union.stopped.iter();
        next.extend(stopped.map(|(path, (_, on_disk))| (path.clone(), on_disk.clone())));
        if let Some(held) = self.in_the_way(&next) {
            return Err(held);
        }
        self.stand_at(next);
        for (path, (stages, _)) in union.stopped {
            self.index.remove(&path);
            self.stages.insert(path, stages);
        }
        Ok(())
    }

    // Whether the tree could not be made `next` without losing what stands in it.
    pub fn blocked(&self, next: &Tree) -> bool {
        self.in_the_way(next).is_some()
    }

    // The first file git would not write over to make the tree `next`, and git's name for its kind: one changed on disk, or an untracked
    // one, even where `next` has the very same text. One git ignores gives way.
    pub fn in_the_way(&self, next: &Tree) -> Option<(String, &'static str)> {
        let every = self.index.keys().chain(next.keys());
        let other = every.filter(|p| self.index.get(*p) != next.get(*p));
        let mut dirty = other.filter(|path| {
            let disk = std::fs::read_to_string(self.top.join(path)).ok();
            disk.is_some() && disk.as_ref() != self.index.get(*path)
        });
        let first = dirty.next()?;
        let work = self.work();
        let path = std::iter::once(first)
            .chain(dirty)
            .find(|p| work.contains_key(*p))?;
        let whose = match self.index.contains_key(path) {
            true => "Your local changes to the following files",
            false => "The following untracked working tree files",
        };
        Some((path.clone(), whose))
    }

    // `cherry-pick -n [-m <n>] [-X theirs] <rev>`: its change on its parent, a merge's on the parent `-m` names, laid over the index; with
    // `-X theirs` its own lines stand where both sides changed the same ones.
    pub fn pick(&mut self, args: &[&str]) -> Said {
        let (on, rest) = valued(args, "-m");
        let on = on.first().map(|n| n.parse::<usize>().unwrap() - 1);
        let (side, rest) = valued(&rest, "-X");
        self.laid(Words::of(&rest).free[0], on, false, favoring(&side))
    }

    // `cherry-pick [-m <n>] <rev>`: its change committed on HEAD in its words and at its author's time. Where it stops, or changes nothing
    // HEAD lacks, `CHERRY_PICK_HEAD` is left standing.
    pub fn pick_made(&mut self, args: &[&str]) -> Said {
        let (_, rest) = valued(args, "-m");
        let rev = Words::of(&rest).free[0];
        let Some(c) = self.commit_of(rev).cloned() else {
            return refused(128, format!("fatal: bad revision '{rev}'"));
        };
        if !self.stages.is_empty() {
            return refused(
                128,
                "error: Cherry-picking is not possible because you have unmerged files.\nfatal: cherry-pick failed",
            );
        }
        if self.index != self.head_tree() {
            return refused(
                128,
                "error: your local changes would be overwritten by cherry-pick.\nhint: commit your changes or stash them to proceed.\n\
                 fatal: cherry-pick failed",
            );
        }
        let said = self.pick(args);
        if said.code != 0 && self.stages.is_empty() {
            return said;
        }
        let mut message = c.message.clone();
        if !self.stages.is_empty() {
            let stopped: Vec<&str> = self.stages.keys().map(String::as_str).collect();
            message += &format!("\n\n# Conflicts:\n#\t{}", stopped.join("\n#\t"));
        }
        std::fs::write(self.own.join(PICKED), format!("{}\n", c.id)).unwrap();
        std::fs::write(self.own.join("MERGE_MSG"), message).unwrap();
        if said.code == 0 {
            return self.pick_on("cherry-pick");
        }
        let subject = c.message.lines().next().unwrap_or_default();
        refused(
            1,
            &format!("error: could not apply {}... {subject}", &c.id[..7]),
        )
    }

    // `cherry-pick --continue`: the pick standing is committed as the index has it, the lines git wrote into its message left out, the
    // reflog's word for it `how`. One that changes nothing stays standing.
    pub fn pick_on(&mut self, how: &str) -> Said {
        let Some(c) = self.commit_of(PICKED).cloned() else {
            return refused(
                128,
                "error: no cherry-pick or revert in progress\nfatal: cherry-pick failed",
            );
        };
        if !self.stages.is_empty() {
            return refused(
                128,
                "error: Committing is not possible because you have unmerged files.\nfatal: Exiting because of an unresolved conflict.",
            );
        }
        if self.index == self.head_tree() {
            return refused(
                1,
                "The previous cherry-pick is now empty, possibly due to conflict resolution.",
            );
        }
        if self.unsigned() {
            return refused(128, UNSIGNED);
        }
        let words = std::fs::read_to_string(self.own.join("MERGE_MSG")).unwrap();
        let words: Vec<&str> = words.lines().filter(|l| !l.starts_with('#')).collect();
        let words = words.join("\n").trim_end().to_owned();
        let head = self.commit_of("HEAD").unwrap().id.clone();
        self.quit();
        self.log_move(how, &words);
        self.committed(vec![head], self.index.clone(), words);
        Arc::make_mut(self.commits.last_mut().unwrap()).authored = c.authored;
        fails(0)
    }

    // `cherry-pick --skip` and, of one commit, `--abort`: the pick standing is let go, the tree as HEAD has it.
    pub fn pick_off(&mut self, skips: bool) -> Said {
        if !self.own.join(PICKED).exists() {
            let what = if skips {
                "cherry-pick"
            } else {
                "cherry-pick or revert"
            };
            let why = format!("error: no {what} in progress\nfatal: cherry-pick failed");
            return refused(128, why);
        }
        self.reset_merge()
    }

    // `reset --merge`: what is staged or unmerged is let go, a file changed on disk alone kept.
    pub fn reset_merge(&mut self) -> Said {
        self.quit();
        self.stand_at(self.head_tree());
        let head = self.commit_of("HEAD").unwrap().id.clone();
        self.logged.push(format!("reset: moving to {head}"));
        fails(0)
    }

    // `revert <rev>`: its change on its parent taken back out of the index, and committed unless `--no-commit` is given.
    pub fn revert(&mut self, w: &Words) -> Said {
        let laid = self.laid(w.free[0], None, true, Style::Marks);
        if !laid.ok() || w.has("--no-commit") {
            return laid;
        }
        if self.index == self.head_tree() {
            self.quit();
            return refused(1, "nothing to commit");
        }
        let c = self.commit_of(w.free[0]).unwrap();
        let subject = c.message.lines().next().unwrap_or_default();
        let message = format!("Revert \"{subject}\"\n\nThis reverts commit {}.", c.id);
        let onto = self.commit_of("HEAD").unwrap().id.clone();
        self.quit();
        self.committed(vec![onto], self.index.clone(), message);
        fails(0)
    }

    fn laid(&mut self, rev: &str, on: Option<usize>, back: bool, style: Style) -> Said {
        let Some(c) = self.commit_of(rev) else {
            return fails(128);
        };
        let (doing, what) = if back {
            ("Reverting", "revert")
        } else {
            ("Cherry-picking", "cherry-pick")
        };
        if !self.stages.is_empty() {
            let why = format!("error: {doing} is not possible because you have unmerged files.");
            return refused(128, why);
        }
        if c.parents.len() > 1 && on.is_none() {
            let why = format!(
                "error: commit {} is a merge but no -m option was given.",
                c.id
            );
            return refused(128, format!("{why}\nfatal: {what} failed"));
        }
        let parent = c
            .parents
            .get(on.unwrap_or(0))
            .and_then(|p| self.commit_of(p));
        let was = parent.map_or_else(Tree::new, |p| p.tree.clone());
        let (id, now) = (c.id.clone(), c.tree.clone());
        let subject = c.message.lines().next().unwrap_or_default();
        let of = if back { "parent of " } else { "" };
        let name = format!("{of}{} ({subject})", &c.id[..7]);
        let (base, theirs) = if back { (now, was) } else { (was, now) };
        let union = self.union([&base, &self.index, &theirs], ["HEAD", &name], style);
        let stops = !union.stopped.is_empty();
        if let Err((path, whose)) = self.take(union) {
            let why = format!("error: {whose} would be overwritten by merge:\n\t{path}\nAborting");
            return refused(128, format!("{why}\nfatal: {what} failed"));
        }
        if back {
            std::fs::write(self.own.join("REVERT_HEAD"), format!("{id}\n")).unwrap();
        }
        if stops {
            return refused(1, format!("error: could not apply {name}"));
        }
        fails(0)
    }

    // `revert --quit`, and the end of every commit: no merge or revert stands any more, the tree and the index as they are.
    pub fn quit(&self) -> Said {
        for name in [PICKED, "MERGE_HEAD", "MERGE_MSG", "REVERT_HEAD"] {
            let _ = std::fs::remove_file(self.own.join(name));
        }
        fails(0)
    }
}

// `merge-file -p <ours> <base> <theirs>` asked in `at`: the text, and as its exit how many stops it holds.
pub fn merge_file(at: &Path, args: &[&str]) -> Said {
    let (by, args) = valued(args, "--diff-algorithm");
    let told = if by == ["histogram"] {
        merged_runs
    } else {
        runs
    };
    // asked outside a repository, no other place has looked at its options
    let known = super::state::known("merge-file").unwrap();
    let strange = args
        .iter()
        .find(|a| a.starts_with('-') && !known.contains(a));
    assert!(strange.is_none(), "merge-file {strange:?} is not known");
    let style = if args.contains(&"--diff3") {
        Style::Base
    } else if args.contains(&"--ours") {
        Style::Ours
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
    let texts = files.iter().map(|f| std::fs::read_to_string(at.join(f)));
    let Ok(texts) = texts.collect::<Result<Vec<_>, _>>() else {
        return fails(255);
    };
    let parts = joined([&texts[1], &texts[0], &texts[2]], style, told);
    let (out, code) = written(&parts, style, [files[0], files[1], files[2]]);
    Said { out, ..fails(code) }
}
