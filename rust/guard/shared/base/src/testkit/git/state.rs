// What a repository in memory holds, and the readings its commands share: its files on disk, a revision, a path's place and the
// changes between two trees.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::tool::Said;

// Files by their path from the top, each with its text.
pub(super) type Tree = BTreeMap<String, String>;

#[derive(Clone)]
pub(super) struct Commit {
    pub id: String,
    pub parents: Vec<String>,
    pub tree: Tree,
}

#[derive(Clone)]
pub(super) struct Repo {
    pub top: PathBuf,
    // the tree's own git directory, and the one every tree of the repository shares
    pub own: PathBuf,
    pub common: PathBuf,
    pub commits: Vec<Commit>,
    pub refs: BTreeMap<String, String>,
    // the branch HEAD names, or the commit it is detached at
    pub head: String,
    pub index: Tree,
}

// A command's words sorted: its flags, the rest, and what stands past a `--`.
pub(super) struct Words<'a> {
    pub flags: Vec<&'a str>,
    pub free: Vec<&'a str>,
    pub paths: Vec<&'a str>,
}

impl<'a> Words<'a> {
    pub fn of(args: &[&'a str]) -> Self {
        let cut = args.iter().position(|a| *a == "--");
        let (before, after) = args.split_at(cut.unwrap_or(args.len()));
        let (flags, free) = before.iter().partition(|a| a.starts_with('-'));
        Self {
            flags,
            free,
            paths: after.iter().skip(1).copied().collect(),
        }
    }

    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

// One path's change between two trees: git's letter, the path it had and the path it has.
pub(super) struct Change {
    pub how: char,
    pub old: String,
    pub path: String,
}

// Each change from `a` to `b`; a file that left and one that came with the same text are one rename.
pub(super) fn changes(a: &Tree, b: &Tree) -> Vec<Change> {
    let mut gone: Vec<&String> = a.keys().filter(|p| !b.contains_key(*p)).collect();
    let mut out = Vec::new();
    for (path, text) in b {
        let (how, old) = match a.get(path) {
            Some(was) if was == text => continue,
            Some(_) => ('M', path),
            None => match gone.iter().position(|g| !text.is_empty() && a[*g] == *text) {
                Some(at) => ('R', gone.remove(at)),
                None => ('A', path),
            },
        };
        out.push(Change {
            how,
            old: old.clone(),
            path: path.clone(),
        });
    }
    out.extend(gone.into_iter().map(|p| Change {
        how: 'D',
        old: p.clone(),
        path: p.clone(),
    }));
    out.sort_by(|x, y| x.path.cmp(&y.path));
    out
}

// Whether `path` is one of `specs` or lies under one; "" is the top.
pub(super) fn under(specs: &[String], path: &str) -> bool {
    specs.iter().any(|s| {
        let below = path.strip_prefix(s.as_str());
        s.is_empty() || below.is_some_and(|r| r.is_empty() || r.starts_with('/'))
    })
}

fn read(dir: &Path, prefix: &str, out: &mut Tree) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if path.is_dir() {
            // git's own directory, and a tree or repository of its own below the top, are no files of this one
            if !name.ends_with(".git") && !path.join(".git").exists() {
                read(&path, &format!("{name}/"), out);
            }
        } else if name != ".git" {
            let bytes = std::fs::read(&path).unwrap_or_default();
            out.insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
}

// The options of `sub` answered here as git answers them. Any other stops the test, so a guard's new question is never answered as an
// older one.
fn known(sub: &str) -> &'static [&'static str] {
    match sub {
        "rev-parse" => &[
            "--absolute-git-dir",
            "--git-common-dir",
            "--git-dir",
            "--git-path",
            "--path-format=absolute",
            "--show-toplevel",
            "--verify",
            "-q",
        ],
        "diff" => &[
            "--cached",
            "--diff-filter=D",
            "--name-only",
            "--name-status",
            "--no-color",
            "--no-ext-diff",
            "-M",
            "-U0",
            "-z",
        ],
        "status" => &[
            "--porcelain",
            "--no-renames",
            "--untracked-files=all",
            "--untracked-files=no",
            "--untracked-files=normal",
            "-z",
        ],
        "cat-file" => &["-e"],
        "ls-tree" => &["--full-tree", "--name-only", "-r", "-z"],
        "merge-base" => &["--is-ancestor"],
        "ls-files" => &["--exclude-standard", "--others", "-s", "-z"],
        "add" => &["--dry-run", "--ignore-missing", "-A", "-u"],
        "commit" => &["--allow-empty", "-am", "-m", "-q", "-qam", "-qm"],
        "update-ref" => &["-d"],
        "rm" => &["--cached", "-q"],
        "checkout" => &["--detach", "-q"],
        "reset" => &["--hard", "-q"],
        "restore" => &["--staged"],
        _ => &[],
    }
}

impl Repo {
    pub fn new(top: PathBuf) -> Self {
        Self {
            own: top.join(".git"),
            common: top.join(".git"),
            top,
            commits: Vec::new(),
            refs: BTreeMap::new(),
            head: "refs/heads/main".to_owned(),
            index: Tree::new(),
        }
    }

    // One command of git, asked from the directory `from` under the top.
    pub fn git(&mut self, from: &str, words: &[&str]) -> Said {
        let (sub, args) = words.split_first().unwrap();
        let w = Words::of(args);
        let strange = w.flags.iter().find(|f| !known(sub).contains(*f));
        if let Some(flag) = strange {
            panic!("the test's git in memory does not know `{flag}` of `git {words:?}`");
        }
        match *sub {
            "rev-parse" => self.rev_parse(from, args),
            "diff" => self.diff(from, &w),
            "status" => self.status(from, &w),
            "show" => self.show(w.free[0]),
            "cat-file" => self.cat_file(&w),
            "ls-tree" => self.ls_tree(&w),
            "merge-base" => self.merge_base(&w),
            "ls-files" => self.ls_files(from, &w),
            "hash-object" => self.hash_object(from, w.paths[0]),
            "add" => self.add(from, &w),
            "commit" => self.commit(from, args),
            "update-ref" => self.update_ref(&w),
            "symbolic-ref" => self.point_head(w.free[1]),
            "rm" => self.unstage(from, &w.free),
            "checkout" => self.checkout(from, &w),
            "reset" => self.reset_hard(),
            "restore" => self.restore_staged(from, &w.free),
            _ => panic!("the test's git in memory does not know `git {words:?}`"),
        }
    }

    // The files on disk git would list: each tracked one, and each that `.gitignore` does not name.
    pub fn work(&self) -> Tree {
        let mut all = Tree::new();
        read(&self.top, "", &mut all);
        let rules = all.get(".gitignore").cloned().unwrap_or_default();
        let ignored: BTreeSet<&str> = rules.lines().map(|l| l.trim_end_matches('/')).collect();
        all.retain(|p, _| {
            self.index.contains_key(p) || !p.split('/').any(|part| ignored.contains(part))
        });
        all
    }

    // The tracked files as they stand on disk.
    pub fn tracked(&self) -> Tree {
        let mut work = self.work();
        work.retain(|p, _| self.index.contains_key(p));
        work
    }

    // The commit `rev` names: HEAD, a merge's other side, a ref by any of its names, or an id or its start.
    pub fn commit_of(&self, rev: &str) -> Option<&Commit> {
        let rev = rev.strip_suffix("^{commit}").unwrap_or(rev);
        let named = match rev {
            "HEAD" => self.refs.get(&self.head).unwrap_or(&self.head).clone(),
            "MERGE_HEAD" => std::fs::read_to_string(self.own.join("MERGE_HEAD")).ok()?,
            _ => ["", "refs/", "refs/heads/", "refs/remotes/"]
                .iter()
                .find_map(|p| self.refs.get(&format!("{p}{rev}")))
                .map_or(rev, String::as_str)
                .to_owned(),
        };
        let id = named.trim();
        self.commits
            .iter()
            .find(|c| id.len() >= 4 && c.id.starts_with(id))
    }

    // The files HEAD holds; none before the first commit.
    pub fn head_tree(&self) -> Tree {
        self.commit_of("HEAD")
            .map_or_else(Tree::new, |c| c.tree.clone())
    }

    // The text at `<rev>:<path>`, a rev of nothing the index.
    pub fn blob(&self, spec: &str) -> Option<String> {
        let (rev, path) = spec.split_once(':')?;
        if rev.is_empty() {
            return self.index.get(path).cloned();
        }
        self.commit_of(rev)?.tree.get(path).cloned()
    }

    // Each word as a path from the top, read from the directory `from`; None where one leaves the repository.
    pub fn specs(&self, from: &str, words: &[&str]) -> Option<Vec<String>> {
        words.iter().map(|w| self.spec(from, w)).collect()
    }

    pub fn spec(&self, from: &str, word: &str) -> Option<String> {
        let top = self.top.to_string_lossy();
        let whole = match word.strip_prefix(":/") {
            Some(rest) => rest.to_owned(),
            None if word.starts_with('/') => word.strip_prefix(&*top)?.to_owned(),
            None => format!("{from}/{word}"),
        };
        let mut parts: Vec<&str> = Vec::new();
        for part in whole.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                _ => parts.push(part),
            }
        }
        Some(parts.join("/"))
    }
}
