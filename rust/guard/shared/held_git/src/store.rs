// The object store under a repository in memory: the files, trees and commits written by their own commands (`hash-object -w`, `mktree`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use super::ids;
use super::read::{below, blob_id, dir_id, id_of, tree_id};
use super::state::{indexed, Commit, Repo, Tree};
use super::{fails, refused, said};
use crate::Said;

impl Repo {
    // The answer to one of the store's commands, `input` on its stdin.
    pub fn stored(&mut self, from: &str, words: &[&str], input: &str) -> Said {
        match words {
            ["cat-file", _, rev] => self.raw(rev),
            ["hash-object", "--stdin"] => said(blob_id(input)),
            ["hash-object", "-w", _] => {
                let id = blob_id(input);
                self.files.insert(id.clone(), input.to_owned());
                said(id)
            }
            ["hash-object", ..] => self.commit_of_text(input),
            ["mktree", _] => self.tree_of_rows(input),
            ["update-index", .., "--stdin"] => self.take_named(from, input),
            ["checkout-index", ..] => self.write_named(from, input),
            ["update-index", "--add", "--cacheinfo", row] => self.put_by_id(row),
            // its message from its stdin
            ["commit-tree", tree, "-p", parent, ..] => {
                self.commit_tree(from, &[tree, "-p", parent, "-m", input])
            }
            _ => self.set_paths(input),
        }
    }

    // `update-index -z --add --remove --stdin`: each path `named` as it stands on disk, one gone taken out. A directory is refused.
    fn take_named(&mut self, from: &str, named: &str) -> Said {
        // each path is asked from `from`, so a text is read by its place under it
        let asked: std::collections::BTreeSet<String> = named
            .split_terminator('\0')
            .filter_map(|p| self.spec(from, p))
            .collect();
        let disk = self.on_disk_with(&|p| asked.contains(p));
        for path in named.split_terminator('\0') {
            let Some(at) = self.spec(from, path) else {
                return refused(128, format!("fatal: '{path}' is outside repository"));
            };
            let path = &at[..];
            if self.top.join(path).is_dir() {
                let why = format!("error: {path}: is a directory - add individual files instead\nfatal: Unable to process path {path}");
                return refused(128, why);
            }
            self.stages.remove(path);
            match disk.get(path) {
                Some(text) => self.index.insert(path.to_owned(), text.clone()),
                None => self.index.remove(path),
            };
        }
        fails(0)
    }

    // `checkout-index -q -u -z --stdin`: each path `named` written out of the index.
    fn write_named(&self, from: &str, named: &str) -> Said {
        let named: Vec<&str> = named.split_terminator('\0').collect();
        let Some(named) = self.specs(from, &named) else {
            return refused(128, "fatal: a path is outside repository");
        };
        let held = |p: String| Some((self.index.get(&p)?.clone(), p));
        let held = named.into_iter().filter_map(held);
        self.write(&held.map(|(text, p)| (p, text)).collect());
        fails(0)
    }

    // The text of the file `id` names, as an id or as `<rev>:<path>`.
    pub fn text_of(&self, id: &str) -> Option<String> {
        if id.contains(':') {
            return self.blob(id);
        }
        if let Some(text) = self.files.get(id) {
            return Some(text.clone());
        }
        // a text this thread has named before is only looked for; the id of each other is worked out until one is it
        let known = ids::text(id);
        let is_it = |t: &&String| {
            known
                .as_deref()
                .map_or_else(|| blob_id(t) == id, |k| k == **t)
        };
        self.texts().find(is_it).cloned()
    }

    // The text of every file of every tree held.
    fn texts(&self) -> impl Iterator<Item = &String> {
        let trees = self.commits.iter().map(|c| &c.tree);
        // a tree no commit holds has files of its own, such as a merge's
        let trees = trees.chain(self.written.values().map(Arc::as_ref));
        trees.flat_map(|t| t.values())
    }

    // The text of each file that `ids` names, by its id: every tree is gone through once for them all, and no text's id worked out twice.
    fn texts_of(&self, ids: HashSet<&str>) -> HashMap<String, String> {
        let named = |id: &&str| Some(((*id).to_owned(), self.files.get(*id)?.clone()));
        let mut found: HashMap<String, String> = ids.iter().filter_map(named).collect();
        let mut seen = HashSet::new();
        for text in self.texts() {
            if found.len() == ids.len() {
                break;
            }
            if seen.insert(text) {
                let id = blob_id(text);
                if ids.contains(&*id) {
                    found.insert(id, text.clone());
                }
            }
        }
        found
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

    // `update-index -z --index-info`, fed `<mode> [<kind> ]<id>\t<path>` an entry: the path in the index, or of mode 0 out of it.
    fn set_paths(&mut self, rows: &str) -> Said {
        let rows = rows.split_terminator('\0').map(|row| {
            let (what, path) = row.split_once('\t').unwrap();
            // the id is the last word: `ls-tree` writes the kind between
            let (mode, id) = what.rsplit_once(' ').unwrap();
            (mode, id, path)
        });
        let rows: Vec<_> = rows.filter(|(.., path)| indexed(path)).collect();
        let set = rows.iter().filter(|(mode, ..)| *mode != "0");
        let texts = self.texts_of(set.map(|(_, id, _)| *id).collect());
        for (mode, id, path) in rows {
            // a path set or taken out is unmerged no more
            self.stages.remove(path);
            if mode == "0" {
                self.index.remove(path);
            } else {
                let text = texts.get(id).expect("a file held in memory");
                self.index.insert(path.to_owned(), text.clone());
            }
        }
        fails(0)
    }
}
