// What a fixture does to its repository in memory: `add`, `commit`, `update-ref`, `rm --cached`, `checkout`, `reset --hard`,
// `restore --staged`, `symbolic-ref`, `worktree add`, `commit-tree`.

use std::hash::{Hash, Hasher};
use std::path::Path;
use std::rc::Rc;

use super::read::blob_id;
use super::state::{changes, under, Commit, Repo, Tree, Words};
use super::{fails, said};
use crate::Said;

// The value after each `flag` of `args`, and the words left.
pub(super) fn valued<'a>(args: &[&'a str], flag: &str) -> (Vec<&'a str>, Vec<&'a str>) {
    let (mut values, mut rest) = (Vec::new(), Vec::new());
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if *word == flag {
            values.push(*words.next().unwrap());
        } else {
            rest.push(*word);
        }
    }
    (values, rest)
}

// What git says of a commit whose signing program fails.
pub(super) const UNSIGNED: &str =
    "error: gpg failed to sign the data:\nfatal: failed to write commit object";

// A refusal of exit `code` in git's words.
pub(super) fn refused(code: i32, why: &str) -> Said {
    Said {
        err: why.to_owned(),
        ..fails(code)
    }
}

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
        // `-C <commit>`: its message and its author's time, kept; `--amend`: HEAD's, and HEAD's parents in place of HEAD
        let (kept, args) = valued(args, "-C");
        let (file, args) = valued(&args, "-F");
        let file = file.first();
        let written = file.map(|f| std::fs::read_to_string(self.top.join(f)).unwrap());
        let amended = args
            .contains(&"--amend")
            .then(|| self.commit_of("HEAD").unwrap().clone());
        let kept = kept.first().map(|rev| self.commit_of(rev).unwrap());
        let kept = kept
            .or(amended.as_ref())
            .map(|c| (c.message.clone(), c.authored));
        let args = &args[..];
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
        let all = |f: &&str| !f.starts_with("--") && f.contains('a');
        if w.flags.iter().any(all) {
            self.index = self.tracked();
            self.stages.clear();
        }
        if !self.stages.is_empty() {
            return fails(128);
        }
        let (merging, words_of) = (self.own.join("MERGE_HEAD"), self.own.join("MERGE_MSG"));
        let given = message.map(|m| args[m + 1].to_owned());
        let given = given.or(written.map(|w| w.trim_end().to_owned()));
        let given = given.or_else(|| kept.as_ref().map(|(words, _)| words.clone()));
        let said = given.or_else(|| std::fs::read_to_string(&words_of).ok());
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let specs = self.specs(from, &words).unwrap();
        let mut tree = self.index.clone();
        if !specs.is_empty() {
            let named = |t: Tree| t.into_iter().filter(|(p, _)| under(&specs, p));
            tree = self.head_tree();
            tree.retain(|p, _| !under(&specs, p));
            tree.extend(named(self.tracked()));
            self.index.retain(|p, _| !under(&specs, p));
            self.index.extend(named(tree.clone()));
        }
        let sides = ["HEAD", "MERGE_HEAD"]
            .iter()
            .filter_map(|r| self.commit_of(r));
        let parents: Vec<String> = match amended {
            Some(c) => c.parents,
            None => sides.map(|c| c.id.clone()).collect(),
        };
        // what the commit is made on: one that changes nothing of it is refused, a merge's aside
        let onto = parents.first().and_then(|p| self.commit_of(p));
        let onto = onto.map_or_else(Tree::new, |c| c.tree.clone());
        let joins = merging.exists() || parents.len() > 1;
        if self.unsigned() {
            return refused(128, UNSIGNED);
        }
        if !w.has("--allow-empty") && !joins && changes(&onto, &tree, false).is_empty() {
            return fails(1);
        }
        self.quit();
        self.committed(parents, tree, said.unwrap_or_default());
        if let Some((_, authored)) = kept {
            let made = self.commits.last_mut().unwrap();
            Rc::make_mut(made).authored = authored;
        }
        fails(0)
    }

    // The ref `name` set to `id`, its move kept where git keeps a reflog: a branch's or a remote branch's, moved and not set as it stood.
    fn set_ref(&mut self, name: &str, id: String) {
        let logged = ["refs/heads/", "refs/remotes/"]
            .iter()
            .any(|p| name.starts_with(p));
        let was = self.refs.insert(name.to_owned(), id);
        if logged && was.as_ref() != self.refs.get(name) {
            self.moved.insert(name.to_owned(), super::now());
        }
    }

    // A commit of `tree` on `parents`, made now and saying `message`, HEAD moved to it.
    pub fn committed(&mut self, parents: Vec<String>, tree: Tree, message: String) {
        let id = self.made(parents, tree, message);
        self.move_head(id);
    }

    // A commit of `tree` on `parents`, no ref moved: its id.
    fn made(&mut self, parents: Vec<String>, tree: Tree, message: String) -> String {
        // the tree by a quick hash: a sha1 of every file's text was most of a test's time
        let mut held = std::hash::DefaultHasher::new();
        tree.hash(&mut held);
        let named = format!("{} {parents:?} {}", self.commits.len(), held.finish());
        let id = crate::sha1::hex(named.as_bytes());
        let when = super::now();
        self.commits.push(Rc::new(Commit {
            id: id.clone(),
            parents,
            when,
            authored: when,
            message,
            tree,
        }));
        id
    }

    // `commit-tree <rev>^{tree} -p <parent>... -m <message>`.
    pub fn commit_tree(&mut self, args: &[&str]) -> Said {
        let (parents, rest) = valued(args, "-p");
        let (words, rest) = valued(&rest, "-m");
        let whole = rest[0].strip_suffix("^{tree}").unwrap();
        let ids = parents.iter().map(|p| Some(self.commit_of(p)?.id.clone()));
        let made = self
            .commit_of(whole)
            .map(|c| c.tree.clone())
            .zip(ids.collect::<Option<Vec<_>>>());
        let Some((tree, parents)) = made else {
            return fails(128);
        };
        said(self.made(parents, tree, words[0].to_owned()))
    }

    pub fn move_head(&mut self, id: String) {
        if self.head.starts_with("refs/") {
            self.set_ref(&self.head.clone(), id);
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
            self.moved.remove(w.free[0]);
            return fails(0);
        }
        // git's rules for a ref's name, those a fixture breaks
        let within = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|r| r.starts_with('/'));
        let mut held = self.refs.keys();
        // one ref cannot stand below another
        let meets = held.any(|r| within(r, w.free[0]) || within(w.free[0], r));
        if meets || w.free[0].contains("..") {
            return fails(128);
        }
        let Some(id) = self.commit_of(w.free[1]).map(|c| c.id.clone()) else {
            return fails(128);
        };
        // a third word is what the ref must hold now, all zeros where it must not stand
        let holds = self.refs.get(w.free[0]);
        let swap = w.free.get(2).is_none_or(|old| match holds {
            Some(now) => now == old,
            None => old.bytes().all(|b| b == b'0'),
        });
        if !swap {
            return fails(128);
        }
        self.set_ref(w.free[0], id);
        fails(0)
    }

    // `gc --prune=now`: a commit no ref and no tree's HEAD reaches is gone.
    pub fn pruned(&mut self) -> Said {
        let heads = self.trees.iter().map(|(_, head)| head);
        let tips = self.refs.values().chain(heads);
        let tips = tips.filter_map(|tip| self.commit_of(tip));
        let kept: Vec<String> = tips
            .flat_map(|tip| self.history(tip))
            .map(|c| c.id.clone())
            .collect();
        self.commits.retain(|c| kept.contains(&c.id));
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

    // `config <name> <value>`, or with no value the one it was given.
    pub fn setting(&mut self, name: &str, value: Option<&str>) -> Said {
        if let Some(value) = value {
            self.config.insert(name.to_owned(), value.to_owned());
            return fails(0);
        }
        self.config.get(name).map_or_else(|| fails(1), said)
    }

    // Whether a commit is to be signed by a program that fails.
    pub fn unsigned(&self) -> bool {
        self.config.get("gpg.program").is_some_and(|p| p == "false")
    }

    // `update-index --add --index-info`, fed `<mode> <id>\t<path>` a line: each path in the index. Of an id only the empty file's is known.
    pub fn index_info(&mut self, rows: &str) -> Said {
        for row in rows.lines() {
            let (what, path) = row.split_once('\t').unwrap();
            assert!(what.ends_with(&blob_id("")), "a file not empty: {row}");
            self.index.insert(path.to_owned(), String::new());
        }
        fails(0)
    }

    // `reset --hard <rev>`: whatever a merge or a revert left is gone.
    pub fn reset_to(&mut self, rev: &str) -> Said {
        let Some(id) = self.commit_of(rev).map(|c| c.id.clone()) else {
            return fails(128);
        };
        self.quit();
        // the files a stop alone put in the tree
        for path in self.stages.keys() {
            let _ = std::fs::remove_file(self.top.join(path));
        }
        for path in self.index.keys() {
            let _ = std::fs::remove_file(self.top.join(path));
        }
        self.move_head(id);
        self.reset_hard()
    }

    fn reset_hard(&mut self) -> Said {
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
        if !w.free.is_empty() && !w.paths.is_empty() {
            return self.from_rev(from, w);
        }
        if w.has("--detach") {
            let Some(c) = self.commit_of(w.free.first().unwrap_or(&"HEAD")) else {
                return fails(128);
            };
            let (id, next) = (c.id.clone(), c.tree.clone());
            return self.moved(id, next, w.has("-f"));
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

    // `checkout <rev> -- <paths>`: each path as `rev` has it, staged and on disk.
    fn from_rev(&mut self, from: &str, w: &Words) -> Said {
        let specs = self.specs(from, &w.paths).unwrap();
        let Some(mut back) = self.commit_of(w.free[0]).map(|c| c.tree.clone()) else {
            return fails(128);
        };
        back.retain(|p, _| under(&specs, p));
        if back.is_empty() {
            return fails(1);
        }
        self.write(&back);
        self.stages.retain(|p, _| !back.contains_key(p));
        self.index.extend(back);
        fails(0)
    }

    // `worktree add <path>`: the new tree, a repository of its own here that stands where this one's HEAD does, on a branch of the
    // directory's name, or the one `-b` gives, unless `--detach` is given.
    pub fn linked(&self, at: &Path, words: &[&str]) -> Self {
        let (named, words) = valued(words, "-b");
        let free = Words::of(&words[2..]).free;
        let path = at.join(free[0]);
        let commit = free.get(1).unwrap_or(&"HEAD");
        std::fs::create_dir_all(&path).unwrap();
        let mut tree = self.clone();
        tree.top = path.canonicalize().unwrap();
        let id = tree.top.file_name().unwrap().to_string_lossy().into_owned();
        crate::worktree(&self.common, &tree.top, &id);
        tree.head = self.commit_of(commit).unwrap().id.clone();
        if !words.contains(&"--detach") {
            let branch = format!("refs/heads/{}", named.first().unwrap_or(&id.as_str()));
            let at = std::mem::replace(&mut tree.head, branch.clone());
            tree.refs.insert(branch, at);
        }
        tree.own = self.common.join("worktrees").join(id);
        tree.index = Tree::new();
        tree.reset_hard();
        tree
    }
}
