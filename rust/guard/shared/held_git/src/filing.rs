// What a filing asks of git below its commits: an index of its own (`GIT_INDEX_FILE`) read, changed and written out, a file kept by its id,
// a list of commits each compared with its parent, and the reflog's words.

use std::fmt::Write as _;

use super::read::blob_id;
use super::state::{under, Repo, Tree, Words};
use super::{fails, refused, said};
use crate::Said;

// How a path a command is to pass over opens.
const EXCLUDED: &str = ":(exclude)";

// The files of `tree` below the directory `dir`, each by its path from there; "" is the whole.
pub(super) fn below(tree: &Tree, dir: &str) -> Tree {
    let dir = dir.trim_end_matches('/');
    if dir.is_empty() {
        return tree.clone();
    }
    let inside = |p: &str| Some(p.strip_prefix(dir)?.strip_prefix('/')?.to_owned());
    let files = tree.iter();
    files
        .filter_map(|(p, text)| Some((inside(p)?, text.clone())))
        .collect()
}

// The paths a command is to pass over, and those it is to read.
pub(super) fn parted<'a>(paths: &[&'a str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let (left, taken): (Vec<&str>, Vec<&str>) = paths.iter().partition(|p| p.starts_with(EXCLUDED));
    (left.iter().map(|p| &p[EXCLUDED.len()..]).collect(), taken)
}

impl Repo {
    // `read-tree --empty`, `read-tree <tree>`, or `read-tree --prefix=<dir>/ <tree>`, which adds the tree under that directory.
    pub fn read_tree(&mut self, w: &Words) -> Said {
        let prefix = w.flags.iter().find_map(|f| f.strip_prefix("--prefix="));
        let tree = match w.free.first() {
            None => Tree::new(),
            Some(rev) => match self.files_of(rev) {
                Some(tree) => tree.into_owned(),
                None => return refused(128, format!("fatal: Not a valid object name {rev}")),
            },
        };
        if prefix.is_none() {
            self.index.clear();
        }
        let at = prefix.unwrap_or_default();
        let named = tree.into_iter().map(|(p, text)| (format!("{at}{p}"), text));
        self.index.extend(named);
        fails(0)
    }

    // `checkout-index -a --prefix=<dir>/`: every file of the index written there.
    pub fn checkout_index(&self, w: &Words) -> Said {
        let mut flags = w.flags.iter();
        let into = flags.find_map(|f| f.strip_prefix("--prefix=")).unwrap();
        let named = self.index.iter();
        let named = named.map(|(path, text)| (format!("{into}{path}"), text.clone()));
        self.write(&named.collect());
        fails(0)
    }

    // `update-index --add --cacheinfo <mode>,<id>,<path>`.
    pub fn put_by_id(&mut self, w: &Words) -> Said {
        let entry: Vec<&str> = w.free[0].splitn(3, ',').collect();
        let text = self.text_of(entry[1]);
        let text = text.expect("a file the test's git in memory holds");
        self.index.insert(entry[2].to_owned(), text);
        fails(0)
    }

    // `hash-object -w -- <file>`: its text's id, by which the text is kept. The file may stand outside the repository.
    pub fn keep_file(&mut self, from: &str, path: &str) -> Said {
        let Ok(text) = std::fs::read_to_string(self.top.join(from).join(path)) else {
            return fails(128);
        };
        let id = blob_id(&text);
        self.files.insert(id.clone(), text);
        said(id)
    }

    // `show --format= --name-only <rev>`: the files a commit changed, a merge's those it changed from each of its parents.
    pub fn names_of(&self, rev: &str) -> Said {
        let Some(c) = self.commit_of(rev) else {
            return refused(128, "fatal: bad revision");
        };
        let first = c.parents.first().and_then(|p| self.commit_of(p));
        let mut names = self.between(first, c, &[]);
        for other in c.parents.iter().skip(1) {
            let held = self.between(self.commit_of(other), c, &[]);
            names.retain(|n| held.contains(n));
        }
        said(names.join("\n"))
    }

    // `diff-tree --stdin -r -z --root --always --name-only`: for each line of `asks`, a commit and the parent it is compared with, its id and
    // the files it changed. A commit alone is compared with its one parent, a first one with nothing, and of a merge no file is named.
    pub fn changed_by_each(&self, words: &[&str], asks: &str) -> String {
        let w = Words::of(&words[1..]);
        let known = [
            "-r",
            "-z",
            "--root",
            "--always",
            "--name-only",
            "--no-renames",
        ];
        assert!(known.iter().all(|f| w.has(f)), "{words:?}");
        let mut out = String::new();
        for ask in asks.lines() {
            let mut ids = ask.split(' ');
            let c = self.commit_of(ids.next().unwrap()).unwrap();
            let named = ids.next().or(c.parents.first().map(String::as_str));
            let _ = write!(out, "{}\0", c.id);
            if ask.contains(' ') || c.parents.len() < 2 {
                let was = named.and_then(|p| self.commit_of(p));
                for path in self.between(was, c, &[]) {
                    let _ = write!(out, "{path}\0");
                }
            }
        }
        out
    }

    // `rm --cached`, as [`Repo::unstage`], refused where nothing named is tracked.
    pub fn drop_staged(&mut self, from: &str, w: &Words) -> Said {
        let words: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
        let specs = self.specs(from, &words).unwrap();
        if !w.has("--ignore-unmatch") && !self.index.keys().any(|p| under(&specs, p)) {
            return fails(128);
        }
        self.unstage(from, &words)
    }
}
