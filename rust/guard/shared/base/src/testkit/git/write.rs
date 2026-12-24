// What a fixture does to its repository in memory: `add`, `commit`, `update-ref`, `rm --cached`, `checkout`, `reset --hard`,
// `restore --staged`, `symbolic-ref`, `worktree add`.

use std::path::Path;

use super::state::{changes, under, Commit, Repo, Tree, Words};
use super::{fails, said};
use crate::tool::Said;

impl Repo {
    // `add`, and its `--dry-run`, which names what it would stage and stages nothing.
    pub fn add(&mut self, from: &str, w: &Words) -> Said {
        let set = |short: char, long: &str| {
            w.has(long)
                || w.flags
                    .iter()
                    .any(|f| !f.starts_with("--") && f.contains(short))
        };
        let (all, update) = (set('A', "--all"), set('u', "--update"));
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let Some(mut specs) = self.specs(from, &words) else {
            return fails(128);
        };
        if specs.is_empty() && (all || update) {
            specs.push(String::new());
        }
        let work = if update { self.tracked() } else { self.work() };
        let known = |s: &String| {
            let one = std::slice::from_ref(s);
            let staged = self.index.keys().chain(self.stages.keys());
            s.is_empty() || work.keys().chain(staged).any(|p| under(one, p))
        };
        if !w.has("--ignore-missing") && !specs.iter().all(known) {
            return fails(128);
        }
        let mut next = self.index.clone();
        next.retain(|p, _| !under(&specs, p));
        next.extend(work.into_iter().filter(|(p, _)| under(&specs, p)));
        if !set('n', "--dry-run") {
            self.index = next;
            self.stages.retain(|p, _| !under(&specs, p));
            return fails(0);
        }
        let gone = self.index.keys().filter(|p| !next.contains_key(*p));
        let mut out: Vec<String> = gone.map(|p| format!("remove '{p}'")).collect();
        let came = next.iter().filter(|(p, t)| self.index.get(*p) != Some(t));
        out.extend(came.map(|(p, _)| format!("add '{p}'")));
        said(out.join("\n"))
    }

    // `commit`: the index, with `-a` the tracked files as they stand, or the paths named alone.
    pub fn commit(&mut self, from: &str, args: &[&str]) -> Said {
        // a message is the word after the flags that end in `m`
        let message = args
            .iter()
            .position(|a| a.starts_with('-') && !a.starts_with("--") && a.ends_with('m'));
        let rest: Vec<&str> = args
            .iter()
            .enumerate()
            .filter(|(i, _)| message.is_none_or(|m| *i != m + 1))
            .map(|(_, a)| *a)
            .collect();
        let w = Words::of(&rest);
        if !self.stages.is_empty() {
            return fails(128);
        }
        let (merging, words_of) = (self.own.join("MERGE_HEAD"), self.own.join("MERGE_MSG"));
        let given = message.map(|m| args[m + 1].to_owned());
        let said = given.or_else(|| std::fs::read_to_string(&words_of).ok());
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let specs = self.specs(from, &words).unwrap();
        let mut tree = self.index.clone();
        if w.flags
            .iter()
            .any(|f| !f.starts_with("--") && f.contains('a'))
        {
            tree = self.tracked();
            self.index.clone_from(&tree);
        } else if !specs.is_empty() {
            let named = |t: Tree| t.into_iter().filter(|(p, _)| under(&specs, p));
            tree = self.head_tree();
            tree.retain(|p, _| !under(&specs, p));
            tree.extend(named(self.tracked()));
            self.index.retain(|p, _| !under(&specs, p));
            self.index.extend(named(tree.clone()));
        }
        if !w.has("--allow-empty")
            && !merging.exists()
            && changes(&self.head_tree(), &tree).is_empty()
        {
            return fails(1);
        }
        let sides = ["HEAD", "MERGE_HEAD"].iter();
        let parents = sides
            .filter_map(|r| self.commit_of(r))
            .map(|c| c.id.clone())
            .collect();
        for gone in [merging, words_of] {
            let _ = std::fs::remove_file(gone);
        }
        self.committed(parents, tree, said.unwrap_or_default());
        fails(0)
    }

    // A commit of `tree` on `parents`, made now and saying `message`, HEAD moved to it.
    pub fn committed(&mut self, parents: Vec<String>, tree: Tree, message: String) {
        let since = std::time::SystemTime::UNIX_EPOCH.elapsed();
        let id =
            crate::sha1::hex(format!("{} {parents:?} {tree:?}", self.commits.len()).as_bytes());
        self.commits.push(Commit {
            id: id.clone(),
            parents,
            when: since.unwrap().as_secs(),
            message,
            tree,
        });
        self.move_head(id);
    }

    pub fn move_head(&mut self, id: String) {
        if self.head.starts_with("refs/") {
            self.refs.insert(self.head.clone(), id);
        } else {
            self.head = id;
        }
    }

    // `symbolic-ref HEAD <ref>`.
    pub fn point_head(&mut self, to: &str) -> Said {
        to.clone_into(&mut self.head);
        fails(0)
    }

    pub fn update_ref(&mut self, w: &Words) -> Said {
        if w.has("-d") {
            self.refs.remove(w.free[0]);
            return fails(0);
        }
        let Some(id) = self.commit_of(w.free[1]).map(|c| c.id.clone()) else {
            return fails(128);
        };
        self.refs.insert(w.free[0].to_owned(), id);
        fails(0)
    }

    // `rm --cached`: the paths leave the index, their files left.
    pub fn unstage(&mut self, from: &str, words: &[&str]) -> Said {
        let specs = self.specs(from, words).unwrap();
        self.index.retain(|p, _| !under(&specs, p));
        fails(0)
    }

    pub fn restore_staged(&mut self, from: &str, words: &[&str]) -> Said {
        let specs = self.specs(from, words).unwrap();
        self.index.retain(|p, _| !under(&specs, p));
        let held = self.head_tree().into_iter();
        self.index.extend(held.filter(|(p, _)| under(&specs, p)));
        fails(0)
    }

    // The files of `tree` written to disk.
    pub fn write(&self, tree: &Tree) {
        for (path, text) in tree {
            let at = self.top.join(path);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        }
    }

    pub fn reset_hard(&mut self) -> Said {
        for path in self.index.keys() {
            let _ = std::fs::remove_file(self.top.join(path));
        }
        self.index = self.head_tree();
        self.stages.clear();
        self.write(&self.index);
        fails(0)
    }

    // `checkout -- <paths>` from the index, or a side's with `--ours` or `--theirs`; `checkout --detach <rev>`; `checkout <branch>`, the
    // branch made first with `-b`.
    pub fn checkout(&mut self, from: &str, w: &Words) -> Said {
        if w.has("--detach") {
            self.head = self.commit_of(w.free[0]).unwrap().id.clone();
            return self.reset_hard();
        }
        if let Some(branch) = w.free.first() {
            if w.has("-b") {
                self.branch(branch, w.free.get(1).unwrap_or(&"HEAD"));
            }
            return self.switch(branch);
        }
        let specs = self.specs(from, &w.paths).unwrap();
        if w.has("--ours") || w.has("--theirs") {
            return self.take_side(&specs[0], if w.has("--ours") { 1 } else { 2 });
        }
        let mut back = self.index.clone();
        back.retain(|p, _| under(&specs, p));
        self.write(&back);
        fails(0)
    }

    // `worktree add <path>`: the new tree, a repository of its own here that stands where this one's HEAD does, on a branch of the
    // directory's name unless `--detach` is given.
    pub fn linked(&self, at: &Path, words: &[&str]) -> Self {
        let path = at.join(words.last().unwrap());
        std::fs::create_dir_all(&path).unwrap();
        let mut tree = self.clone();
        tree.top = path.canonicalize().unwrap();
        let id = tree.top.file_name().unwrap().to_string_lossy().into_owned();
        crate::testkit::worktree(&self.common, &tree.top, &id);
        tree.head = self.commit_of("HEAD").unwrap().id.clone();
        if !words.contains(&"--detach") {
            let branch = format!("refs/heads/{id}");
            let at = std::mem::replace(&mut tree.head, branch.clone());
            tree.refs.insert(branch, at);
        }
        tree.own = self.common.join("worktrees").join(id);
        tree.index = Tree::new();
        tree.reset_hard();
        tree
    }
}
