// What a repository in memory holds, and the readings its commands share: its files on disk, a revision, a path's place and the
// changes between two trees.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::fails;
use crate::Said;

// Files by their path from the top, each with its text.
pub(super) type Tree = BTreeMap<String, String>;

// A path's text at the merge base, on the stopped side and on the incoming one, none where that side holds no such file.
pub(super) type Stages = [Option<String>; 3];

#[derive(Clone)]
pub(super) struct Commit {
    pub id: String,
    pub parents: Vec<String>,
    // its commit time and its author's, in seconds: a pick keeps the second
    pub when: u64,
    pub authored: u64,
    pub message: String,
    pub tree: Tree,
}

#[derive(Clone)]
pub(super) struct Repo {
    pub top: PathBuf,
    // the tree's own git directory, and the one every tree of the repository shares
    pub own: PathBuf,
    pub common: PathBuf,
    pub commits: Vec<Rc<Commit>>,
    pub refs: BTreeMap<String, String>,
    // when each branch and remote branch last moved, in seconds: its newest reflog entry
    pub moved: BTreeMap<String, u64>,
    // the branch HEAD names, or the commit it is detached at
    pub head: String,
    // what HEAD named before the last checkout moved it
    pub last: String,
    pub index: Tree,
    // each setting `config` was given, by its name
    pub config: BTreeMap<String, String>,
    // the paths a stopped merge left unmerged, which `index` does not hold
    pub stages: BTreeMap<String, Stages>,
    // the merge drivers the command at hand has set to fail (`-c merge.<name>.driver=false`)
    pub failing: Vec<String>,
    // every tree of the repository as the command at hand finds them: its top and what its HEAD names
    pub trees: Vec<(String, String)>,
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
        let (flags, free) = before
            .iter()
            .partition(|a| a.starts_with('-') && **a != "-");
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

// Whether git reads `now` as `was` moved: half of the longer text's bytes or more stand in both, line by line.
fn alike(was: &str, now: &str) -> bool {
    let mut left: Vec<&str> = was.lines().collect();
    let kept: usize = now
        .lines()
        .filter_map(|l| Some(left.swap_remove(left.iter().position(|w| *w == l)?).len() + 1))
        .sum();
    !now.is_empty() && kept * 2 >= was.len().max(now.len())
}

// Each change from `a` to `b`; with `renames`, a file that left and one that came with the same text or much of it are one rename.
pub(super) fn changes(a: &Tree, b: &Tree, renames: bool) -> Vec<Change> {
    let mut gone: Vec<&String> = a.keys().filter(|p| !b.contains_key(*p)).collect();
    let found = |gone: &[&String], text: &str| {
        let same = gone.iter().position(|g| !text.is_empty() && a[*g] == *text);
        let near = || gone.iter().position(|g| alike(&a[*g], text));
        same.or_else(near).filter(|_| renames)
    };
    let mut out = Vec::new();
    for (path, text) in b {
        let (how, old) = match a.get(path) {
            Some(was) if was == text => continue,
            Some(_) => ('M', path),
            None => match found(&gone, text) {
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

// Whether git takes `path` for the pattern `spec`, whose `*` stands for anything, a `/` too.
fn globbed(spec: &str, path: &str) -> bool {
    let (head, rest) = spec.split_once('*').unwrap();
    let Some(mut left) = path.strip_prefix(head) else {
        return false;
    };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let tail = parts.pop().unwrap();
    for part in parts {
        let Some(at) = left.find(part) else {
            return false;
        };
        left = &left[at + part.len()..];
    }
    left.ends_with(tail)
}

// What opens a path's pattern that is asked of a file's name in any directory.
const ANYWHERE: &str = ":(glob)**/";

// Whether `path` is one of `specs`, lies under one, or is what a pattern among them names; "" is the top, and
// `:(glob)**/<start>*<end>` every file so named in any directory.
pub(super) fn under(specs: &[String], path: &str) -> bool {
    specs.iter().any(|s| {
        if let Some(name) = s.strip_prefix(ANYWHERE) {
            return globbed(name, path.rsplit('/').next().unwrap());
        }
        if s.contains('*') {
            return globbed(s, path);
        }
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
pub(super) fn known(sub: &str) -> Option<&'static [&'static str]> {
    Some(match sub {
        "rev-parse" => &[
            "--absolute-git-dir",
            "--git-common-dir",
            "--git-dir",
            "--git-path",
            "--path-format=absolute",
            "--quiet",
            "--short",
            "--show-toplevel",
            "--verify",
            // a caller's own word taken for a revision, which names none
            "--all^{commit}",
            "-q",
        ],
        "diff" => &[
            "--cached",
            "--diff-filter=A",
            "--diff-filter=D",
            "--diff-filter=R",
            "--diff-filter=U",
            "--find-renames",
            "--name-only",
            "--name-status",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--numstat",
            "--quiet",
            "-M",
            "-U0",
            "-U1",
            "-l0",
            "-z",
        ],
        "status" => &[
            "--porcelain",
            "--no-renames",
            "--untracked-files=all",
            "--untracked-files=no",
            "--untracked-files=normal",
            "-uall",
            "-z",
        ],
        "cat-file" => &["--batch", "-e", "-s", "-t"],
        "merge-tree" => &["--write-tree"],
        "ls-tree" => &["--full-tree", "--name-only", "-d", "-r", "-z"],
        "merge-base" => &["--all", "--is-ancestor"],
        "ls-files" => &[
            "--cached",
            "--exclude-standard",
            "--others",
            "-co",
            "-coz",
            "-o",
            "-s",
            "-u",
            "-z",
        ],
        "add" => &["--dry-run", "--ignore-missing", "-A", "-u"],
        "commit" => &[
            "--allow-empty",
            "--amend",
            "--no-edit",
            "--no-verify",
            "-C",
            "-F",
            "-am",
            "-m",
            "-q",
            "-qam",
            "-qm",
        ],
        "update-ref" => &["-d"],
        "rm" => &["--cached", "--ignore-unmatch", "-f", "-q"],
        "checkout" => &["--detach", "--ours", "--theirs", "-b", "-f", "-q"],
        "log" => &[
            "--date=unix",
            "--diff-filter=A",
            "--first-parent",
            "--ignore-missing",
            "--no-merges",
            "--not",
            "-F",
            "--name-only",
            "--no-walk=unsorted",
            "-1",
            "-g",
        ],
        "rev-list" => &[
            "--count",
            "--first-parent",
            "--max-parents=0",
            "--merges",
            "--no-merges",
            "--not",
            "--parents",
            "--reverse",
            "-n1",
        ],
        "merge" => &[
            "--abort",
            "--ff-only",
            "--no-commit",
            "--no-edit",
            "--no-ff",
            "-m",
            "-q",
            "-s",
        ],
        "revert" => &["--no-commit", "--quit"],
        "cherry-pick" => &["--abort", "--continue", "--skip", "-m", "-n"],
        "merge-file" => &["--diff-algorithm", "--diff3", "--union", "-p", "-q"],
        "commit-tree" => &["-m", "-p"],
        "diff-tree" => &[
            "--diff-filter=A",
            "--diff-filter=R",
            "--name-only",
            "--name-status",
            "--no-abbrev",
            "--no-commit-id",
            "--no-renames",
            "-M",
            "-l0",
            "-r",
            "-z",
        ],
        "for-each-ref" => &["--points-at"],
        "grep" => &[
            "--no-color",
            "--untracked",
            "-E",
            "-F",
            "-I",
            "-e",
            "-h",
            "-l",
            "-lF",
            "-n",
            "-w",
            "-z",
        ],
        "worktree" => &["--force", "--porcelain"],
        "reset" => &["--hard", "--merge", "-q"],
        "restore" => &["--staged"],
        "show" => &["--name-only", "-s"],
        "gc" => &["--prune=now", "-q"],
        "reflog" => &["--all", "--expire=now"],
        "branch" | "check-attr" | "config" | "hash-object" | "mv" | "symbolic-ref" => &[],
        _ => return None,
    })
}

impl Repo {
    pub fn new(top: PathBuf) -> Self {
        Self {
            own: top.join(".git"),
            common: top.join(".git"),
            top,
            commits: Vec::new(),
            refs: BTreeMap::new(),
            moved: BTreeMap::new(),
            head: "refs/heads/main".to_owned(),
            last: "refs/heads/main".to_owned(),
            index: Tree::new(),
            config: BTreeMap::new(),
            stages: BTreeMap::new(),
            failing: Vec::new(),
            trees: Vec::new(),
        }
    }

    // One command of git, asked from the directory `from` under the top.
    pub fn git(&mut self, from: &str, words: &[&str]) -> Said {
        let (sub, args) = words.split_first().unwrap();
        let w = Words::of(args);
        let Some(options) = known(sub) else {
            panic!("the test's git in memory does not know `git {words:?}`");
        };
        // every commit here is made as the test runs, so `log`'s window holds them all
        let worded = |f: &str| match *sub {
            "log" | "show" => ["--since=", "--format=", "--grep="]
                .iter()
                .any(|o| f.starts_with(o)),
            "for-each-ref" => f.starts_with("--format="),
            // read as plain text, which is all its askers give it
            "diff" => f.starts_with("-G"),
            _ => false,
        };
        let strange = |f: &&&str| !options.contains(*f) && !worded(f);
        if let Some(flag) = w.flags.iter().find(strange) {
            panic!("the test's git in memory does not know `{flag}` of `git {words:?}`");
        }
        let lock = self.own.join("index.lock");
        let writes = [
            "add",
            "checkout",
            "cherry-pick",
            "commit",
            "merge",
            "mv",
            "reset",
            "restore",
            "revert",
            "rm",
        ];
        if writes.contains(sub) && lock.exists() {
            return Said {
                err: format!("fatal: Unable to create '{}': File exists.", lock.display()),
                ..fails(128)
            };
        }
        match *sub {
            "rev-parse" => self.rev_parse(from, args),
            "diff" => self.diff(from, &w),
            "status" => self.status(from, &w),
            "show" if w.free[0].contains(':') => self.show(w.free[0]),
            "log" if w.has("--no-walk=unsorted") => self.messages(&w),
            "log" if w.has("-g") => self.last_move(w.free[0]),
            "log" => self.log(from, args),
            "show" => self.log(from, &[&["-1"], args].concat()),
            "rev-list" => self.rev_list(from, args),
            "gc" => self.pruned(),
            // no log of where a ref stood is kept here
            "reflog" => fails(0),
            "for-each-ref" => self.refs_listed(args),
            "grep" => self.grep(from, args),
            "diff-tree" => self.diff_tree(&w),
            "check-attr" => self.attribute(&w),
            "merge-file" => self.merge_file(from, args),
            "commit-tree" => self.commit_tree(args),
            "revert" if w.has("--quit") => self.quit(),
            "revert" => self.revert(w.free[0]),
            "cherry-pick" if w.has("-n") => self.pick(args),
            "cherry-pick" if w.has("--continue") => self.pick_on(),
            "cherry-pick" if w.has("--skip") || w.has("--abort") => self.pick_off(),
            "cherry-pick" => self.pick_made(args),
            "cat-file" => self.cat_file(&w),
            "ls-tree" => self.ls_tree(&w),
            "merge-base" => self.merge_base(&w),
            "ls-files" => self.ls_files(from, &w),
            "hash-object" => self.hash_object(from, w.paths[0]),
            "add" => self.add(from, &w),
            "commit" => self.commit(from, args),
            "update-ref" => self.update_ref(&w),
            "symbolic-ref" => self.point_head(w.free[1]),
            "rm" if w.has("--cached") => self.unstage(from, &w.free),
            "rm" => self.remove(from, &w),
            "mv" => {
                let named: Vec<&str> = w.free.iter().chain(&w.paths).copied().collect();
                self.rename(from, named[0], named[1])
            }
            "branch" => self.branch(w.free[0], w.free.get(1).unwrap_or(&"HEAD")),
            "merge" if w.has("--abort") => self.merge_abort(),
            "merge" => self.merge(args),
            "merge-tree" => self.merge_tree(w.free[0], w.free[1]),
            "config" => self.setting(w.free[0], w.free.get(1).copied()),
            "checkout" => self.checkout(from, &w),
            "reset" if w.has("--merge") => self.reset_merge(),
            "reset" => self.reset_to(w.free.first().unwrap_or(&"HEAD")),
            "restore" => self.restore_staged(from, &w.free),
            _ => panic!("the test's git in memory does not know `git {words:?}`"),
        }
    }

    pub fn holds(&self, path: &str) -> bool {
        self.index.contains_key(path) || self.stages.contains_key(path)
    }

    // Every file on disk.
    pub fn disk(&self) -> Tree {
        let mut all = Tree::new();
        read(&self.top, "", &mut all);
        all
    }

    // The files on disk git would list: each tracked one, and each that `.gitignore` does not name.
    pub fn work(&self) -> Tree {
        let mut all = self.disk();
        let rules = all.get(".gitignore").cloned().unwrap_or_default();
        let ignored: BTreeSet<&str> = rules.lines().map(|l| l.trim_end_matches('/')).collect();
        all.retain(|p, _| self.holds(p) || !p.split('/').any(|part| ignored.contains(part)));
        all
    }

    // The tracked files as they stand on disk.
    pub fn tracked(&self) -> Tree {
        let mut work = self.work();
        work.retain(|p, _| self.holds(p));
        work
    }

    // The commit `rev` names: HEAD, a merge's other side, a ref by any of its names, an id or its start, or one by its place behind
    // another (`^`, `^2`, `~<n>`).
    pub fn commit_of(&self, rev: &str) -> Option<&Commit> {
        let rev = rev.strip_suffix("^{commit}").unwrap_or(rev);
        if let Some((of, back)) = rev.split_once('~') {
            let mut steps = 0..back.parse::<usize>().ok()?;
            return steps.try_fold(self.commit_of(of)?, |c, _| {
                self.commit_of(c.parents.first()?)
            });
        }
        for (end, nth) in [("^", 0), ("^1", 0), ("^2", 1)] {
            if let Some(child) = rev.strip_suffix(end) {
                return self.commit_of(self.commit_of(child)?.parents.get(nth)?);
            }
        }
        if let Some((child, up)) = rev.rsplit_once('~') {
            let mut c = self.commit_of(child)?;
            for _ in 0..up.parse().ok()? {
                c = self.commit_of(c.parents.first()?)?;
            }
            return Some(c);
        }
        let named = match rev {
            "HEAD" => self.refs.get(&self.head).unwrap_or(&self.head).clone(),
            "CHERRY_PICK_HEAD" | "MERGE_HEAD" | "REVERT_HEAD" => {
                std::fs::read_to_string(self.own.join(rev)).ok()?
            }
            _ => ["", "refs/", "refs/tags/", "refs/heads/", "refs/remotes/"]
                .iter()
                .find_map(|p| self.refs.get(&format!("{p}{rev}")))
                .map_or(rev, String::as_str)
                .to_owned(),
        };
        let id = named.trim();
        self.commits
            .iter()
            .find(|c| id.len() >= 4 && c.id.starts_with(id))
            .map(Rc::as_ref)
    }

    // The files HEAD holds; none before the first commit.
    pub fn head_tree(&self) -> Tree {
        self.commit_of("HEAD")
            .map_or_else(Tree::new, |c| c.tree.clone())
    }

    // The text at `<rev>:<path>`, `:<path>` in the index, or `:<n>:<path>` at an unmerged path's stage.
    pub fn blob(&self, spec: &str) -> Option<String> {
        let (rev, path) = spec.split_once(':')?;
        if rev.is_empty() {
            if let Some(("0", path)) = path.split_once(':') {
                return self.index.get(path).cloned();
            }
            if let Some((stage @ ("1" | "2" | "3"), path)) = path.split_once(':') {
                let at = stage.parse::<usize>().unwrap() - 1;
                return self.stages.get(path)?[at].clone();
            }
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
        if word.starts_with(ANYWHERE) {
            return Some(word.to_owned());
        }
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
