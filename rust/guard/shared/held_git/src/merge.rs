// Branches and merges of a repository in memory: `branch`, `checkout <branch>`, `merge` and its `--abort`, what is done with a path a
// merge left unmerged, `rm` and `mv`, and the trees of `worktree list` and `remove`.

use std::path::Path;
use std::rc::Rc;

use super::lines::BASES;
use super::read::tree_id;
use super::state::{under, Commit, Repo, Tree, Words};
use super::write::valued;
use super::{fails, said};
use crate::Said;

// Whether `tree` is the linked tree `worktree remove`'s words name; where it is, its files and its own git directory are removed.
pub(super) fn let_go(tree: &Repo, words: &[&str]) -> bool {
    let named = words.last().is_some_and(|w| Path::new(w) == tree.top);
    if named {
        std::fs::remove_dir_all(&tree.top).unwrap();
        std::fs::remove_dir_all(&tree.own).unwrap();
    }
    named
}

impl Repo {
    // This tree's entry in `worktree list --porcelain`.
    pub fn listed_tree(&self) -> String {
        let head = self.commit_of("HEAD").map_or("", |c| c.id.as_str());
        let on = if self.head.starts_with("refs/") {
            format!("branch {}", self.head)
        } else {
            "detached".to_owned()
        };
        format!("worktree {}\nHEAD {head}\n{on}\n\n", self.top.display())
    }

    pub fn branch(&mut self, name: &str, at: &str) -> Said {
        let Some(id) = self.commit_of(at).map(|c| c.id.clone()) else {
            return fails(128);
        };
        self.refs.insert(format!("refs/heads/{name}"), id);
        fails(0)
    }

    // The index and its files made `next`: what `next` lacks removed, with each directory left empty, and what differs written.
    pub fn stand_at(&mut self, next: Tree) {
        let left = self.index.keys().chain(self.stages.keys());
        for path in left.filter(|p| !next.contains_key(*p)) {
            self.take_off(path);
        }
        let mut new = next.clone();
        new.retain(|p, text| self.index.get(p) != Some(text));
        self.write(&new);
        self.index = next;
        self.stages.clear();
    }

    // HEAD's branch or commit made `head`, and the tree `next`, that commit's. What is changed and not committed is carried where the two
    // trees agree on it, and refused where they do not, as git does; `force` throws it away.
    pub fn moved(&mut self, head: String, mut next: Tree, force: bool) -> Said {
        if force {
            self.head = head;
            return self.reset_to("HEAD");
        }
        let was = self.head_tree();
        let every: std::collections::BTreeSet<&String> =
            self.index.keys().chain(was.keys()).collect();
        let mut staged: Vec<String> = every.into_iter().cloned().collect();
        staged.retain(|p| self.index.get(p) != was.get(p));
        let apart = |p: &String| next.get(p) != was.get(p) && next.get(p) != self.index.get(p);
        if !self.stages.is_empty() || staged.iter().any(apart) {
            return fails(1);
        }
        for path in staged {
            match self.index.get(&path) {
                Some(text) => next.insert(path, text.clone()),
                None => next.remove(&path),
            };
        }
        if self.blocked(&next) {
            return fails(1);
        }
        self.stand_at(next);
        self.last = std::mem::replace(&mut self.head, head);
        fails(0)
    }

    pub fn take_off(&self, path: &str) {
        let _ = std::fs::remove_file(self.top.join(path));
        let above = Path::new(path).ancestors().skip(1);
        for dir in above.filter(|d| !d.as_os_str().is_empty()) {
            // one that holds a file stays
            let _ = std::fs::remove_dir(self.top.join(dir));
        }
    }

    // `checkout <branch>`, or with `-` what HEAD stood on before.
    pub fn switch(&mut self, branch: &str) -> Said {
        if branch == "-" {
            let last = self.last.clone();
            let Some(name) = last.strip_prefix("refs/heads/") else {
                let next = self.commit_of(&last).unwrap().tree.clone();
                return self.moved(last, next, false);
            };
            return self.switch(name);
        }
        let name = format!("refs/heads/{branch}");
        let Some(next) = self.commit_of(&name).map(|c| c.tree.clone()) else {
            return fails(1);
        };
        self.moved(name, next, false)
    }

    // `merge-tree --write-tree`: the merge's files as a tree of its own, named by its id, or exit 1 and each path that conflicts. The tree
    // is held as a commit no ref names, since a revision's files are read from one.
    pub fn merge_tree(&mut self, ours: &str, theirs: &str) -> Said {
        let Some((a, b)) = self.commit_of(ours).zip(self.commit_of(theirs)) else {
            return fails(128);
        };
        let base = self.base_tree(a, b);
        let union = self.union([&base, &a.tree, &b.tree], [ours, theirs]);
        if !union.stopped.is_empty() {
            let each = union.stopped.keys();
            let each = each.map(|p| format!("CONFLICT (content): Merge conflict in {p}\n"));
            return Said {
                code: 1,
                ..said(each.collect::<String>())
            };
        }
        let id = tree_id(&union.tree);
        self.commits.push(Rc::new(Commit {
            id: id.clone(),
            parents: Vec::new(),
            when: 0,
            authored: 0,
            message: String::new(),
            tree: union.tree,
        }));
        said(id)
    }

    // `merge <rev>`: a fast forward, a merge commit, or where both sides changed the same lines the three stages, git's marks around the
    // two texts on disk, and exit 1. With `--no-commit` the merge is left to be committed, and `-s ours` keeps this side's tree whole.
    pub fn merge(&mut self, args: &[&str]) -> Said {
        let (words, rest) = valued(args, "-m");
        let (strategy, rest) = valued(&rest, "-s");
        let w = Words::of(&rest);
        let rev = w.free[0];
        let sides = self.commit_of("HEAD").zip(self.commit_of(rev));
        let Some((ours, theirs)) = sides else {
            return fails(1);
        };
        let (mine, incoming) = (ours.id.clone(), theirs.id.clone());
        if self.within(theirs, ours) {
            return fails(0);
        }
        if self.within(ours, theirs) && !w.has("--no-ff") {
            let next = theirs.tree.clone();
            if self.blocked(&next) {
                return fails(1);
            }
            self.stand_at(next);
            self.move_head(incoming);
            return fails(0);
        }
        if w.has("--ff-only") || self.index != ours.tree || self.own.join("MERGE_HEAD").exists() {
            return fails(128);
        }
        let base = self.base_tree(ours, theirs);
        let theirs = if strategy == ["ours"] {
            &base
        } else {
            &theirs.tree
        };
        let union = self.union([&base, &ours.tree, theirs], ["HEAD", rev]);
        let stopped: Vec<String> = union.stopped.keys().cloned().collect();
        if !self.take(union) {
            return fails(2);
        }
        let message = match self.head.strip_prefix("refs/heads/") {
            Some("main") => format!("Merge branch '{rev}'"),
            on => format!("Merge branch '{rev}' into {}", on.unwrap_or("HEAD")),
        };
        let mut message = words.first().map_or(message, |m| (*m).to_owned());
        if stopped.is_empty() && !w.has("--no-commit") {
            self.committed(vec![mine, incoming], self.index.clone(), message);
            return fails(0);
        }
        if !stopped.is_empty() {
            message += &format!("\n\n# Conflicts:\n#\t{}", stopped.join("\n#\t"));
        }
        std::fs::write(self.own.join("MERGE_HEAD"), format!("{incoming}\n")).unwrap();
        std::fs::write(self.own.join("MERGE_MSG"), message).unwrap();
        fails(i32::from(!stopped.is_empty()))
    }

    // What a merge of the two is made over: the files of the one commit both descend from, or where a criss-cross left two, those two
    // joined, a stop between them written into its file.
    fn base_tree(&self, ours: &Commit, theirs: &Commit) -> Tree {
        match self.bases(ours, theirs)[..] {
            [] => Tree::new(),
            [one] => one.tree.clone(),
            [a, b] => {
                // git joins the older to the newer
                let below = self.base_tree(a, b);
                let mut union = self.union([&below, &a.tree, &b.tree], BASES);
                let stopped = std::mem::take(&mut union.stopped).into_iter();
                union
                    .tree
                    .extend(stopped.map(|(path, (_, text))| (path, text)));
                union.tree
            }
            _ => panic!("the test's git in memory joins no three merge bases"),
        }
    }

    pub fn merge_abort(&mut self) -> Said {
        if !self.own.join("MERGE_HEAD").exists() {
            return fails(128);
        }
        self.quit();
        self.stand_at(self.head_tree());
        fails(0)
    }

    // `checkout --ours -- <path>` or `--theirs`: that side's text written to disk, the path left unmerged.
    pub fn take_side(&self, path: &str, side: usize) -> Said {
        let text = match self.stages.get(path) {
            Some(stages) => stages[side].as_ref(),
            None => self.index.get(path),
        };
        let Some(text) = text else {
            return fails(1);
        };
        self.write(&Tree::from([(path.to_owned(), text.clone())]));
        fails(0)
    }

    // `rm`: the paths leave the index and the disk. As git does, it refuses one that is not tracked, or whose text HEAD does not hold.
    pub fn remove(&mut self, from: &str, w: &Words) -> Said {
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let specs = self.specs(from, &words).unwrap();
        let (head, disk) = (self.head_tree(), self.tracked());
        let mut named = self.index.clone();
        named.retain(|p, _| under(&specs, p));
        let mut unmerged: Vec<String> = self.stages.keys().cloned().collect();
        unmerged.retain(|p| under(&specs, p));
        if named.is_empty() && unmerged.is_empty() {
            return fails(if w.has("--ignore-unmatch") { 0 } else { 128 });
        }
        let kept = |(p, text): (&String, &String)| {
            head.get(p) == Some(text) && disk.get(p).is_none_or(|d| d == text)
        };
        if !w.has("-f") && !named.iter().all(kept) {
            return fails(1);
        }
        for path in named.keys().chain(&unmerged) {
            self.take_off(path);
            self.index.remove(path);
            self.stages.remove(path);
        }
        fails(0)
    }

    // `mv <file> <file>`, or a directory whole. As git does, it refuses what is not tracked or is unmerged, or a name already taken.
    pub fn rename(&mut self, from: &str, was: &str, now: &str) -> Said {
        let named = self.specs(from, &[was, now]).unwrap();
        let [was, now] = [&named[0], &named[1]];
        let files = self.index.keys();
        let files: Vec<String> = files.filter(|p| under(&named[..1], p)).cloned().collect();
        if self.top.join(now).exists() || files.is_empty() {
            return fails(128);
        }
        if std::fs::rename(self.top.join(was), self.top.join(now)).is_err() {
            return fails(128);
        }
        for path in files {
            let text = self.index.remove(&path).unwrap();
            self.index.insert(path.replacen(was, now, 1), text);
        }
        fails(0)
    }
}
