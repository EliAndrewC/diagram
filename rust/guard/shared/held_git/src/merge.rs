// Branches and merges of a repository in memory: `branch`, `checkout <branch>`, `merge` and its `--abort`, `merge-tree`, what is done with a
// path a merge left unmerged, `rm` and `mv`.

use std::borrow::Cow;
use std::path::Path;

use super::lines::{Style, BASES};
use super::names::printed;
use super::pick::favoring;
use super::read::blob_id;
use super::state::{under, Commit, Repo, Tree, Words};
use super::write::valued;
use super::{fails, refused};
use crate::Said;

impl Repo {
    // a branch made at a commit; one that stands is moved by force alone
    pub fn branch(&mut self, (name, force): (&str, bool), at: &str) -> Said {
        if !force && self.refs.contains_key(&format!("refs/heads/{name}")) {
            return fails(128);
        }
        let Some(id) = self.commit_of(at).map(|c| c.id.clone()) else {
            return fails(128);
        };
        if let Some(why) = self.barred(&format!("refs/heads/{name}")) {
            let why = format!("fatal: cannot lock ref 'refs/heads/{name}'{why}");
            return refused(128, why);
        }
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
    // `to` is where it goes, as the command names it.
    pub fn moved(&mut self, head: String, mut next: Tree, force: bool, to: &str) -> Said {
        let from = self.head.strip_prefix("refs/heads/").unwrap_or(&self.head);
        let words = format!("checkout: moving from {from} to {to}");
        if force {
            self.last = std::mem::replace(&mut self.head, head);
            let said = self.reset_to("HEAD");
            *self.logged.last_mut().unwrap() = words;
            return said;
        }
        let was = self.head_tree();
        let every: std::collections::BTreeSet<&String> =
            self.index.keys().chain(was.keys()).collect();
        let mut staged: Vec<String> = every.into_iter().cloned().collect();
        staged.retain(|p| self.index.get(p) != was.get(p));
        // a clone made with no files checked out has no index yet, so nothing in it is staged: git fills it from `next`
        if self.index.is_empty() && !self.own.join("index").exists() {
            staged.clear();
        }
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
        if let Some((path, whose)) = self.in_the_way(&next) {
            let why = format!("error: {whose} would be overwritten by checkout:\n\t{path}");
            return refused(1, why);
        }
        self.stand_at(next);
        self.index_stands();
        self.last = std::mem::replace(&mut self.head, head);
        self.logged.push(words);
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

    // `checkout <branch>`, with `-` what HEAD stood on before, or a commit by any other name, on which HEAD stands detached.
    pub fn switch(&mut self, to: &str) -> Said {
        if to == "-" {
            let last = self.last.clone();
            return self.switch(last.strip_prefix("refs/heads/").unwrap_or(&last));
        }
        let name = format!("refs/heads/{to}");
        let Some(c) = self.commit_of(to) else {
            return fails(1);
        };
        let (id, next) = (c.id.clone(), c.tree.clone());
        let branch = self.refs.contains_key(&name);
        self.moved(if branch { name } else { id }, next, false, to)
    }

    // `merge <rev>`: a fast forward, a merge commit, or where both sides changed the same lines the three stages, git's marks around the
    // two texts on disk, and exit 1. With `--no-commit` the merge is left to be committed, and `-s ours` keeps this side's tree whole.
    pub fn merge(&mut self, args: &[&str]) -> Said {
        let (words, rest) = valued(args, "-m");
        let (strategy, rest) = valued(&rest, "-s");
        let (side, rest) = valued(&rest, "-X");
        let style = favoring(&side);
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
            self.logged.push(format!("merge {rev}: Fast-forward"));
            return fails(0);
        }
        if w.has("--ff-only") {
            return refused(128, "fatal: Not possible to fast-forward, aborting.");
        }
        if self.own.join("MERGE_HEAD").exists() {
            return fails(128);
        }
        if self.index != ours.tree {
            return fails(2);
        }
        let base = self.base_tree(ours, theirs);
        let theirs = if strategy == ["ours"] {
            &base
        } else {
            &theirs.tree
        };
        let union = self.union([&base, &ours.tree, theirs], ["HEAD", rev], style);
        let stopped: Vec<String> = union.stopped.keys().cloned().collect();
        if self.take(union).is_err() {
            return fails(2);
        }
        let branch = self.refs.contains_key(&format!("refs/heads/{rev}"));
        let what = if branch { "branch" } else { "commit" };
        let message = match self.head.strip_prefix("refs/heads/") {
            Some("main") => format!("Merge {what} '{rev}'"),
            on => format!("Merge {what} '{rev}' into {}", on.unwrap_or("HEAD")),
        };
        let mut message = words.first().map_or(message, |m| (*m).to_owned());
        if stopped.is_empty() && !w.has("--no-commit") {
            self.committed(vec![mine, incoming], self.index.clone(), message);
            let made = format!("merge {rev}: Merge made by the 'ort' strategy.");
            self.logged.push(made);
            return fails(0);
        }
        if !stopped.is_empty() {
            message += &format!("\n\n# Conflicts:\n#\t{}", stopped.join("\n#\t"));
        }
        std::fs::write(self.own.join("MERGE_HEAD"), format!("{incoming}\n")).unwrap();
        std::fs::write(self.own.join("MERGE_MSG"), message).unwrap();
        fails(i32::from(!stopped.is_empty()))
    }

    // The files two commits are merged over: their best shared commit's, or where a criss-cross left two, those two joined, a stop between
    // them written into its file.
    fn base_tree(&self, a: &Commit, b: &Commit) -> Tree {
        let mut bases = self.bases(a, b);
        // git joins the older to the newer
        bases.sort_by_key(|b| self.commits.iter().position(|c| c.id == b.id));
        match bases[..] {
            [] => Tree::new(),
            [one] => one.tree.clone(),
            [older, newer] => {
                let below = self.base_tree(older, newer);
                let sides = [&below, &older.tree, &newer.tree];
                let mut union = self.union(sides, BASES, Style::Marks);
                let stopped = union.stopped.into_iter();
                union
                    .tree
                    .extend(stopped.map(|(path, (_, text))| (path, text)));
                union.tree
            }
            _ => panic!("the test's git in memory joins no three merge bases"),
        }
    }

    // `merge-tree --write-tree [--no-messages] [--name-only] [--merge-base=<rev>] <a> <b>`: the tree the two come to, the files left unmerged by
    // their stages, or each by its name alone, and exit 1 where there is one, then past a blank line each stop in git's words, unless none are asked.
    pub fn merge_tree(&mut self, from: &str, w: &Words) -> Said {
        let base = w.flags.iter().find_map(|f| f.strip_prefix("--merge-base="));
        let named = base.iter().chain(&w.free);
        if let Some(none) = named.copied().find(|r| self.files_at(from, r).is_none()) {
            return refused(128, format!("fatal: could not parse as tree '{none}'"));
        }
        let names = [w.free[0], w.free[1]];
        let [a, b] = names.map(|r| self.files_at(from, r).unwrap());
        let base = base
            .and_then(|r| self.files_at(from, r))
            .unwrap_or_else(|| {
                let [a, b] = names.map(|r| self.commit_of(r).unwrap());
                Cow::Owned(self.base_tree(a, b))
            });
        let union = self.union([&base, &a, &b], names, Style::Marks);
        let (mut tree, mut rows) = (union.tree, Vec::new());
        let mut stops = String::new();
        for (path, (stages, on_disk)) in union.stopped {
            stops += &match stages.each_ref().map(Option::is_some) {
                [true, true, true] => format!("CONFLICT (content): Merge conflict in {path}\n"),
                [false, ..] => format!("CONFLICT (add/add): Merge conflict in {path}\n"),
                _ => format!("CONFLICT (modify/delete): {path}\n"),
            };
            let held = stages.iter().zip(1..);
            let held = held.filter_map(|(text, n)| Some((text.as_ref()?, n)));
            let name = printed(w, &path);
            if w.has("--name-only") {
                rows.push(format!("{name}\n"));
            } else {
                rows.extend(held.map(|(t, n)| format!("100644 {} {n}\t{name}\n", blob_id(t))));
            }
            tree.insert(path, on_disk);
        }
        let id = self.kept(tree).out;
        if w.has("--no-messages") {
            stops.clear();
        }
        let end = if stops.is_empty() { "" } else { "\n" };
        Said {
            out: format!("{id}\n{}{end}{stops}", rows.concat()),
            ..fails(i32::from(!rows.is_empty()))
        }
    }

    // `revert --abort`: the tree put back as HEAD has it, whether the revert stopped or lies applied and uncommitted; refused where no
    // revert stands.
    pub fn revert_abort(&mut self) -> Said {
        if !self.own.join("REVERT_HEAD").exists() {
            let why = "error: no cherry-pick or revert in progress\nfatal: revert failed";
            return refused(128, why);
        }
        self.reset_merge()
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
    pub fn rename(&mut self, from: &str, w: &Words) -> Said {
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let named = self.specs(from, &words).unwrap();
        let [was, now] = [&named[0], &named[1]];
        let files = self.index.keys();
        let files: Vec<String> = files.filter(|p| under(&named[..1], p)).cloned().collect();
        if self.top.join(now).exists() || files.is_empty() {
            // `-k` passes over what cannot be moved
            return fails(if w.has("-k") { 0 } else { 128 });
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
