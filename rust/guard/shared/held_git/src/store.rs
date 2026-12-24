// The object store under a repository in memory: the files, trees and commits written by their own commands (`hash-object -w`, `mktree`),
// and the index of its own a command works on (`GIT_INDEX_FILE`), from the `read-tree` that fills it on.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Output;
use std::sync::Arc;

use super::read::{below, blob_id, dir_id, id_of, tree_id};
use super::state::{Commit, Repo, Tree};
use super::{fails, innermost, placed, placed_in, refused, said};
use crate::Said;

// What `then` answers of `git <words>` in `dir` with the index at `index` in place of the repository's: a `read-tree` begins it, and any
// other command finds it as it was left. One no `read-tree` began is a copy of the repository's own, which stands for it.
pub(super) fn on_index(
    dir: &Path,
    words: &[&str],
    index: &str,
    then: impl FnOnce() -> Option<Output>,
) -> Option<Output> {
    let begins = placed(dir, words).1.first() == Some(&"read-tree");
    let swap = || {
        placed_in(dir, words, |repos, at, _| {
            if let Some(repo) = innermost(repos, at) {
                if begins {
                    repo.aside.entry(index.to_owned()).or_default();
                }
                if let Some((own, stages)) = repo.aside.get_mut(index) {
                    std::mem::swap(own, &mut repo.index);
                    std::mem::swap(stages, &mut repo.stages);
                }
            }
            fails(0)
        })
    };
    swap();
    let told = then();
    swap();
    told
}

impl Repo {
    // The answer to one of the store's commands, `input` on its stdin.
    pub fn stored(&mut self, words: &[&str], input: &str) -> Said {
        match words {
            ["cat-file", _, rev] => self.raw(rev),
            ["hash-object", "-w", _] => {
                let id = blob_id(input);
                self.files.insert(id.clone(), input.to_owned());
                said(id)
            }
            ["hash-object", ..] => self.commit_of_text(input),
            ["mktree", _] => self.tree_of_rows(input),
            ["update-index", "--add", "--cacheinfo", row] => self.set_path(row),
            // its message from its stdin
            ["commit-tree", tree, "-p", parent, ..] => {
                self.commit_tree(&[tree, "-p", parent, "-m", input])
            }
            _ => self.set_paths(input),
        }
    }

    // `update-index --add --cacheinfo <mode>,<id>,<path>`: the file `<id>` names, which the store must hold, at `<path>` in the index.
    fn set_path(&mut self, row: &str) -> Said {
        let words: Vec<&str> = row.splitn(3, ',').collect();
        let text = self.text_of(words[1]).unwrap();
        self.index.insert(words[2].to_owned(), text);
        fails(0)
    }

    // The text of the file `id` names, as an id or as `<rev>:<path>`.
    pub fn text_of(&self, id: &str) -> Option<String> {
        if id.contains(':') {
            return self.blob(id);
        }
        let mut all = self.commits.iter().flat_map(|c| c.tree.values());
        let held = self.files.get(id);
        held.or_else(|| all.find(|t| blob_id(t) == id)).cloned()
    }

    // `tree` kept as one no commit holds, its id said.
    pub fn kept(&mut self, tree: Tree) -> Said {
        let id = tree_id(&tree);
        self.written.insert(id.clone(), Arc::new(tree));
        said(id)
    }

    // `cat-file commit <rev>`: the commit as git writes it, its author its committer too, at UTC.
    fn raw(&self, rev: &str) -> Said {
        let Some(c) = self.commit_of(rev) else {
            return refused(128, format!("fatal: Not a valid object name {rev}"));
        };
        let who = self.config.get("user.name").map_or("t", String::as_str);
        let parents = c.parents.iter().map(|p| format!("parent {p}\n"));
        said(format!(
            "tree {}\n{}author {who} <{who}@t> {} +0000\ncommitter {who} <{who}@t> {} +0000\n\n{}\n",
            tree_id(&c.tree),
            parents.collect::<String>(),
            c.authored,
            c.when,
            c.message.trim_end()
        ))
    }

    // `hash-object -t commit -w --stdin`: the commit `text` writes out, as [`Repo::raw`] does. The same text is the same commit.
    fn commit_of_text(&mut self, text: &str) -> Said {
        let id = id_of(&("commit", text));
        let (head, message) = text.split_once("\n\n").unwrap();
        let all = |key: &str| -> Vec<&str> {
            let lines = head.lines();
            lines.filter_map(|l| l.strip_prefix(key)).collect()
        };
        let at = |key: &str| all(key)[0].rsplit(' ').nth(1).unwrap().parse().unwrap();
        let tree = self.files_of(all("tree ")[0]);
        let made = Commit {
            id: id.clone(),
            parents: all("parent ").into_iter().map(str::to_owned).collect(),
            when: at("committer "),
            authored: at("author "),
            message: message.trim_end().to_owned(),
            tree: tree.expect("a tree held in memory").into_owned(),
        };
        if self.commit_of(&id).is_none() {
            self.commits.push(Arc::new(made));
        }
        said(id)
    }

    // `mktree -z`, fed `<mode> <kind> <id>\t<name>` an entry: the tree of them. Of a directory, one at the top of a commit is known.
    fn tree_of_rows(&mut self, rows: &str) -> Said {
        let mut tree = Tree::new();
        for row in rows.split_terminator('\0') {
            let (what, name) = row.split_once('\t').unwrap();
            let (kind, id) = what.rsplit_once(' ').unwrap();
            if kind.ends_with("tree") {
                let held = self.commits.iter().find_map(|c| {
                    let tops = c.tree.keys().filter_map(|p| Some(p.split_once('/')?.0));
                    // each once: a directory's id is worked out from every file in it
                    let mut tops = tops.collect::<BTreeSet<_>>().into_iter();
                    let dir = tops.find(|d| dir_id(&c.tree, d).is_some_and(|i| i == id))?;
                    Some(below(&c.tree, dir))
                });
                let held = held.expect("a directory at the top of a commit");
                tree.extend(
                    held.iter()
                        .map(|(p, t)| (format!("{name}{p}"), (*t).to_owned())),
                );
            } else {
                let text = self.text_of(id).expect("a file held in memory");
                tree.insert(name.to_owned(), text);
            }
        }
        self.kept(tree)
    }

    // `update-index -z --index-info`, fed `<mode> <id>\t<path>` an entry: the path in the index, or of mode 0 out of it.
    fn set_paths(&mut self, rows: &str) -> Said {
        for row in rows.split_terminator('\0') {
            let (what, path) = row.split_once('\t').unwrap();
            let (mode, id) = what.split_once(' ').unwrap();
            if mode == "0" {
                self.index.remove(path);
            } else {
                let text = self.text_of(id).expect("a file held in memory");
                self.index.insert(path.to_owned(), text);
            }
        }
        fails(0)
    }
}
