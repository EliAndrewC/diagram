// What a repository in memory holds, and the readings its commands share: its files on disk, a revision, a path's place and the
// changes between two trees.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::filing::below;
use super::list::matched;
use super::read::tree_id;
use super::write::valued;
use super::{fails, refused, said};
use crate::Said;

// The refs each linked tree has of its own.
pub(super) const OF_ONE_TREE: &str = "refs/worktree/";

// The id git gives the tree that holds nothing, which every repository can compare with.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

// Files by their path from the top, each with its text.
pub(super) type Tree = BTreeMap<String, String>;

// What opens a path that is a pattern, each `*` in it within one name.
const GLOB: &str = ":(glob)";

// What opens a path, or a pattern after its own opening, that is left out.
pub(super) const LEFT_OUT: &str = ":(exclude)";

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

// An index: its files, and the stages of those left unmerged.
pub(super) type Aside = (Tree, BTreeMap<String, Stages>);

#[derive(Clone)]
pub(super) struct Repo {
    pub top: PathBuf,
    // the tree's own git directory, and the one every tree of the repository shares
    pub own: PathBuf,
    pub common: PathBuf,
    pub commits: Vec<Arc<Commit>>,
    pub refs: BTreeMap<String, String>,
    // each branch's and remote branch's moves, the oldest first: when, in seconds, and the commit moved to, as its reflog has them
    pub moved: BTreeMap<String, Vec<(u64, String)>>,
    // the trees `write-tree` and `merge-tree` wrote, each by its id
    pub written: BTreeMap<String, Arc<Tree>>,
    // the files `hash-object -w` wrote, each by its id
    pub files: BTreeMap<String, String>,
    // the commit each annotated tag names, by the tag's own id, and the stash's commits, the newest first
    pub tagged: BTreeMap<String, String>,
    pub stashed: Vec<String>,
    // what the disk knows the git directory by, wherever it is moved
    pub inode: u64,
    // each index of a command's own (`GIT_INDEX_FILE`) that was left with a path unmerged, by the words its file holds
    pub aside: BTreeMap<String, Aside>,
    // what moved this tree's HEAD, the oldest first, in the reflog's words
    pub logged: Vec<String>,
    // where this tree's HEAD has stood, the oldest first: when, in seconds, and the commit, as its reflog has them. One that a command
    // leaves where it stood, as `reset` with no revision does, has no entry here, where git keeps one
    pub stood: Vec<(u64, String)>,
    pub config: BTreeMap<String, String>,
    // whether the refs and HEAD are written in the git directory too (`mirrored`)
    pub mirrored: bool,
    // whether the question at hand has found its git directory standing ([`super::settled`])
    pub seen: bool,
    // the branch HEAD names, or the commit it is detached at
    pub head: String,
    // what HEAD named before the last checkout moved it
    pub last: String,
    pub index: Tree,
    // the paths `update-index` marked, by the letter `ls-files -v` gives each: `h` assumed unchanged, `S` not to stand on disk
    pub marked: BTreeMap<String, char>,
    // the paths a stopped merge left unmerged, which `index` does not hold
    pub stages: BTreeMap<String, Stages>,
    // the merge drivers the command at hand has set to fail (`-c merge.<name>.driver=false`)
    pub failing: Vec<String>,
    // every tree of the repository as the command at hand finds them: its top and what its HEAD names
    pub trees: Vec<(String, String)>,
    // the repositories with no commit below the top, as an `add` or a `status` at hand finds them
    pub empty: Vec<String>,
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
        // past `--end-of-options` a word that opens with a dash is no flag
        let end = before.iter().position(|a| *a == "--end-of-options");
        let (open, plain) = before.split_at(end.map_or(before.len(), |at| at + 1));
        let (flags, mut free): (Vec<_>, Vec<_>) =
            open.iter().partition(|a| a.starts_with('-') && **a != "-");
        free.extend(plain);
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
    // each with its text at hand, which is asked for once for every file that came
    let left = a.iter().filter(|(p, _)| !b.contains_key(*p));
    let mut gone: Vec<(&String, &String)> = left.collect();
    // PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
    // the files that left, by each line they hold: only one that shares a line can be alike, and a move of a whole directory would else
    // compare every file with every other
    let mut lines: HashMap<&str, HashSet<&String>> = HashMap::new();
    if renames {
        for (path, text) in &gone {
            for line in text.lines() {
                lines.entry(line).or_default().insert(path);
            }
        }
    }
    let found = |gone: &[(&String, &String)], text: &str| {
        let same = gone
            .iter()
            .position(|(_, was)| !text.is_empty() && *was == text);
        let near = || {
            let sharing = text.lines().filter_map(|l| lines.get(l)).flatten();
            let sharing: HashSet<&&String> = sharing.collect();
            gone.iter()
                .position(|(path, was)| sharing.contains(path) && alike(was, text))
        };
        same.or_else(near).filter(|_| renames)
    };
    let mut out = Vec::new();
    for (path, text) in b {
        let (how, old) = match a.get(path) {
            Some(was) if was == text => continue,
            Some(_) => ('M', path),
            None => match found(&gone, text) {
                Some(at) => ('R', gone.remove(at).0),
                None => ('A', path),
            },
        };
        out.push(Change {
            how,
            old: old.clone(),
            path: path.clone(),
        });
    }
    out.extend(gone.into_iter().map(|(p, _)| Change {
        how: 'D',
        old: p.clone(),
        path: p.clone(),
    }));
    out.sort_by(|x, y| x.path.cmp(&y.path));
    out
}

// Whether git takes `path` for the pattern `spec`: a `*` stands for anything, a `/` too, but after `:(glob)` for a run within one name.
fn globbed(spec: &str, path: &str) -> bool {
    if let Some(glob) = spec.strip_prefix(GLOB) {
        return matched(glob.as_bytes(), path.as_bytes());
    }
    let Some((head, rest)) = spec.split_once('*') else {
        return false;
    };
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

// Whether `path` is one of `specs`, lies under one, or is what a pattern among them names, and is under none they leave out; "" is the
// top, as is a list that only leaves out.
pub(super) fn under(specs: &[String], path: &str) -> bool {
    let named = |s: &str| {
        let below = path.strip_prefix(s);
        s.is_empty()
            || below.is_some_and(|r| r.is_empty() || r.starts_with('/'))
            || globbed(s, path)
    };
    let mut out = specs.iter().filter_map(|s| s.strip_prefix(LEFT_OUT));
    let mut within = specs.iter().filter(|s| !s.starts_with(LEFT_OUT));
    let whole = !specs.is_empty() && specs.iter().all(|s| s.starts_with(LEFT_OUT));
    (whole || within.any(|s| named(s))) && !out.any(named)
}

// Whether git's index takes a file by the name `path`: it reads no `.` or `..` in one, and refuses it.
pub(super) fn indexed(path: &str) -> bool {
    path.split('/')
        .all(|p| !matches!(p, "" | "." | ".." | ".git"))
}

// The files of `tree` under `specs`, all of them where none is named.
pub(super) fn limited<'a>(tree: &'a Tree, specs: &[String]) -> Cow<'a, Tree> {
    if specs.is_empty() {
        return Cow::Borrowed(tree);
    }
    let held = tree.iter().filter(|(p, _)| under(specs, p));
    Cow::Owned(held.map(|(p, t)| (p.clone(), t.clone())).collect())
}

// The bytes of the file `at`, nothing where it cannot be read: opened, read and closed, where `std::fs::read` asks its size first and
// reads once more past its end. Some file or other is read by nearly every command, and most are shorter than what is asked for here: a
// longer first read was cleared at each call, half the cost of the look at a linked tree's `.git` (S2421).
pub(super) fn bytes(at: &Path) -> Option<Vec<u8>> {
    let mut file = std::fs::File::open(at).ok()?;
    let mut all = vec![0; 512];
    let read = file.read(&mut all).ok()?;
    let whole = read < all.len();
    all.truncate(read);
    if !whole {
        file.read_to_end(&mut all).ok()?;
    }
    Some(all)
}

#[cfg(test)]
thread_local! {
    // How many files' texts this thread has read off the disk.
    // PROCESS: NONE - a test's own count, no process decision lies behind it.
    pub(super) static OPENED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Every file under `dir` into `out`, each by its name after `prefix`, with its text where `wanted` says that the asker compares it, else with none.
// A name comes with the listing; a text costs a file opened, read and closed.
fn read(dir: &Path, prefix: &str, wanted: &dyn Fn(&str) -> bool, out: &mut Tree) {
    let entries = std::fs::read_dir(dir).unwrap().flatten();
    let entries: Vec<_> = entries.collect();
    // a tree or a repository of its own below the top is no file of this one
    if !prefix.is_empty() && entries.iter().any(|e| e.file_name() == ".git") {
        return;
    }
    for entry in entries {
        let path = entry.path();
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        // told by the listing itself: a question of the disk for each file took most of a listing's time
        let kind = entry.file_type().unwrap();
        if kind.is_symlink() && path.is_dir() {
            // a link to a directory is one entry whose text is where it leads: git goes past none
            let to = std::fs::read_link(&path).unwrap();
            out.insert(name, to.to_string_lossy().into_owned());
        } else if kind.is_dir() {
            // git's own directory is no file either
            if !name.ends_with(".git") {
                read(&path, &format!("{name}/"), wanted, out);
            }
        } else if name != ".git" {
            let bytes = wanted(&name).then(|| bytes(&path)).flatten();
            let bytes = bytes.unwrap_or_default();
            #[cfg(test)]
            OPENED.set(OPENED.get() + usize::from(wanted(&name)));
            out.insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
}

// The commands that change nothing the trees of a repository share, and no HEAD.
pub(super) const READS: &[&str] = &[
    "add",
    "blame",
    "cat-file",
    "check-attr",
    "check-ignore",
    "clean",
    "diff",
    "diff-tree",
    "for-each-ref",
    "grep",
    "hash-object",
    "log",
    "ls-files",
    "ls-tree",
    "merge-base",
    "merge-file",
    "mv",
    "restore",
    "rev-list",
    "rev-parse",
    "rm",
    "show",
    "status",
];

// The options of `sub` answered here as git answers them. Any other stops the test, so a guard's new question is never answered as an
// older one.
pub(super) fn known(sub: &str) -> Option<&'static [&'static str]> {
    Some(match sub {
        "rev-parse" => &[
            "--abbrev-ref",
            "--absolute-git-dir",
            "--git-common-dir",
            "--git-dir",
            "--git-path",
            "--is-inside-work-tree",
            "--path-format=absolute",
            "--quiet",
            "--short",
            "--show-prefix",
            "--show-toplevel",
            "--verify",
            // a caller's own word taken for a revision, which names none
            "--all^{commit}",
            "-q",
        ],
        "diff" => &[
            "--cached",
            "--dst-prefix=b/",
            "--find-renames",
            "--ignore-blank-lines",
            "--name-only",
            "--name-status",
            "--no-abbrev",
            "--no-color",
            "--no-ext-diff",
            "--no-renames",
            "--numstat",
            "--quiet",
            "--raw",
            "--shortstat",
            "--src-prefix=a/",
            "--stat",
            "-M",
            "-l0",
            "-w",
            "-z",
        ],
        "status" => &[
            "--porcelain",
            "--porcelain=v1",
            "--no-renames",
            "--untracked-files=all",
            "--untracked-files=no",
            "--untracked-files=normal",
            "-uall",
            "-unormal",
            "-z",
        ],
        "cat-file" => &["-e", "-p", "-s", "-t"],
        "ls-tree" => &["--full-tree", "--name-only", "-d", "-r", "-t", "-z"],
        "merge-base" => &["--all", "--is-ancestor", "--octopus"],
        "ls-files" => &[
            "--cached",
            "--debug",
            "--error-unmatch",
            "--exclude-standard",
            "--full-name",
            "--modified",
            "--others",
            "--unmerged",
            "-co",
            "-coz",
            "-o",
            "-s",
            "-u",
            "-v",
            "-z",
        ],
        "add" => &["--dry-run", "--force", "--ignore-missing", "-A", "-f", "-u"],
        "commit" => &[
            "--allow-empty",
            "--amend",
            "--date",
            "--no-edit",
            "--no-verify",
            "--only",
            "-C",
            "-F",
            "-am",
            "-m",
            "-q",
            "-qam",
            "-qm",
        ],
        "update-ref" => &["--create-reflog", "--no-deref", "-d", "-m"],
        "rm" => &[
            "--cached",
            "--ignore-unmatch",
            "-f",
            "-q",
            "-qf",
            "-qr",
            "-r",
            "-rq",
        ],
        "checkout" => &[
            "--detach", "--force", "--orphan", "--ours", "--theirs", "-B", "-b", "-f", "-q",
        ],
        "clean" => &["-d", "-f", "-fdq", "-ffdxq", "-q", "-qfd"],
        "blame" => &["--line-porcelain"],
        "log" => &[
            "--all",
            "--all-match",
            "-c",
            "--cherry-pick",
            "--date=iso",
            "--date=unix",
            "--diff-merges=first-parent",
            "--diff-filter=A",
            "--diff-filter=D",
            "--diff-filter=R",
            "--diff-filter=d",
            "--end-of-options",
            "--first-parent",
            "--full-history",
            "--ignore-missing",
            "--name-only",
            "--name-status",
            "--no-abbrev",
            "--no-color",
            "--no-merges",
            "--no-renames",
            "--no-walk",
            "--no-walk=unsorted",
            "--not",
            "--pickaxe-regex",
            "--raw",
            "--reverse",
            "--right-only",
            "--numstat",
            "--stdin",
            "-E",
            "-F",
            "-G",
            "-M",
            "-U0",
            "-g",
            "-i",
            "-m",
            "-p",
        ],
        "rev-list" => &[
            "--all",
            "--ancestry-path",
            "--cherry-pick",
            "--right-only",
            "--count",
            "--first-parent",
            "--glob=refs/*",
            "--ignore-missing",
            "--max-parents=0",
            "--merges",
            "--no-merges",
            "--no-walk",
            "--not",
            "--parents",
            "--reverse",
            "--timestamp",
            "--topo-order",
            "-1",
            "-n",
            "-n1",
        ],
        "merge" => &[
            "--abort",
            "--continue",
            "--ff-only",
            "--no-commit",
            "--no-edit",
            "--no-ff",
            "--quit",
            "-m",
            "-X",
            "-q",
            "-s",
        ],
        "merge-tree" => &["--name-only", "--no-messages", "--write-tree"],
        "revert" => &["--abort", "--no-commit", "--no-edit", "--quit"],
        "cherry-pick" => &[
            "--abort",
            "--continue",
            "--no-commit",
            "--skip",
            "-X",
            "-m",
            "-n",
        ],
        "merge-file" => &[
            "--diff-algorithm",
            "--diff3",
            "--ours",
            "--union",
            "-p",
            "-q",
        ],
        "commit-tree" => &["-F", "-m", "-p"],
        "diff-tree" => &[
            "--diff-filter=A",
            "--diff-filter=R",
            "--name-only",
            "--name-status",
            "--no-abbrev",
            "--no-commit-id",
            "--no-renames",
            "--root",
            "-M",
            "-l0",
            "-r",
            "-z",
        ],
        "for-each-ref" => &["--contains", "--points-at"],
        "grep" => &[
            "--full-name",
            "--no-color",
            "--no-line-number",
            "--threads=1",
            "--untracked",
            "-A1",
            "-E",
            "-F",
            "-I",
            "-c",
            "-e",
            "-h",
            "-i",
            "-l",
            "-lF",
            "-lzF",
            "-n",
            "-o",
            "-q",
            "-w",
            "-z",
        ],
        "worktree" => &["--detach", "--force", "--porcelain", "-f", "-q"],
        "reset" => &["--hard", "--merge", "--soft", "-q"],
        "restore" => &["--staged"],
        "show" => &[
            "--first-parent",
            "--name-only",
            "--no-renames",
            "--numstat",
            "-U0",
            "-m",
            "-p",
            "-s",
        ],
        "branch" => &["--show-current", "-f", "-q"],
        "gc" => &["--prune=now", "-q"],
        "reflog" => &["--all", "--expire=now", "--format=%gs"],
        "read-tree" => &["--empty", "--reset"],
        "checkout-index" => &["-a", "-q"],
        "update-index" => &[
            "--add",
            "--assume-unchanged",
            "--cacheinfo",
            "--force-remove",
            "--refresh",
            "--skip-worktree",
        ],
        "hash-object" => &["--no-filters", "-t", "-w"],
        "config" => &["--get", "--get-all", "--local", "--unset"],
        "stash" => &["-m", "-q"],
        "symbolic-ref" => &["--short", "-q"],
        "tag" => &["-a", "-m"],
        "check-ignore" => &["-q"],
        "mv" => &["-k"],
        "check-attr" | "write-tree" => &[],
        _ => return None,
    })
}

impl Repo {
    // NAMES MAIN: a new repository's first branch
    pub fn new(top: PathBuf) -> Self {
        Self {
            own: top.join(".git"),
            common: top.join(".git"),
            commits: Vec::new(),
            refs: BTreeMap::new(),
            moved: BTreeMap::new(),
            head: "refs/heads/main".to_owned(),
            last: "refs/heads/main".to_owned(),
            index: Tree::new(),
            marked: BTreeMap::new(),
            stages: BTreeMap::new(),
            written: BTreeMap::new(),
            files: BTreeMap::new(),
            tagged: BTreeMap::new(),
            stashed: Vec::new(),
            inode: super::moved::inode(&top.join(".git")),
            aside: BTreeMap::new(),
            logged: Vec::new(),
            stood: Vec::new(),
            config: BTreeMap::new(),
            mirrored: false,
            seen: false,
            failing: Vec::new(),
            trees: Vec::new(),
            empty: Vec::new(),
            top,
        }
    }

    // A repository of no files, `top` its git directory, its refs written there.
    pub fn bare(top: PathBuf) -> Self {
        let mut repo = Self::new(top.clone());
        (repo.own, repo.common, repo.mirrored) = (top.clone(), top, true);
        repo.mirror(&BTreeMap::new(), "");
        repo
    }

    // One command of git, asked from the directory `from` under the top.
    pub fn git(&mut self, from: &str, words: &[&str]) -> Said {
        let here: Vec<Cow<'_, str>> = match words[0] {
            "cat-file" | "ls-tree" | "rev-parse" | "show" => {
                words.iter().map(|w| self.here(from, w)).collect()
            }
            _ => words.iter().map(|w| Cow::Borrowed(*w)).collect(),
        };
        let words: &[&str] = &here.iter().map(|w| &**w).collect::<Vec<_>>();
        let (sub, args) = words.split_first().unwrap();
        let w = Words::of(args);
        // PROCESS: TESTS_DECIDE_ON_VALUES.unknown_git_stops_test
        let Some(options) = known(sub) else {
            panic!("the test's git in memory does not know `git {words:?}`");
        };
        // every commit here is made as the test runs, so `log`'s window in days, unlike its day or its second, holds them all
        let worded = |f: &str| match *sub {
            "log" => {
                let options = [
                    "--since=",
                    "--until=",
                    "--max-age=",
                    "--format=",
                    "--grep=",
                    "-G",
                    "-S",
                ];
                options.iter().any(|o| f.starts_with(o)) || super::list::most(f).is_some()
            }
            "rev-list" => ["--since=", "--before="]
                .iter()
                .filter_map(|o| f.strip_prefix(o))
                .any(|v| super::list::of_a_day(v) || v.starts_with('@')),
            "merge-tree" => f.starts_with("--merge-base="),
            "read-tree" | "checkout-index" => f.starts_with("--prefix="),
            "rev-parse" => f.starts_with("--short="),
            "for-each-ref" => ["--format=", "--count="].iter().any(|o| f.starts_with(o)),
            "show" => f.starts_with("--format="),
            // read as plain text, which is all its askers give it
            "diff" => ["-G", "-U", "--diff-filter="]
                .iter()
                .any(|o| f.starts_with(o)),
            "commit" => f.starts_with("--author=") || f.starts_with("--date="),
            _ => false,
        };
        let strange = |f: &&&str| !options.contains(*f) && !worded(f);
        if let Some(flag) = w.flags.iter().find(strange) {
            panic!("the test's git in memory does not know `{flag}` of `git {words:?}`");
        }
        // what a marked path is to a command that writes the index is not known here
        let writes_it = ["add", "clean", "mv", "restore", "rm"].contains(sub);
        let reads = *sub == "update-index" || (READS.contains(sub) && !writes_it);
        let told = self.marked.is_empty() || reads;
        assert!(told, "`git {words:?}` past a marked path is not known");
        let lock = self.own.join("index.lock");
        let writes = [
            "add",
            "checkout",
            "cherry-pick",
            "commit",
            "merge",
            "mv",
            "read-tree",
            "reset",
            "restore",
            "revert",
            "rm",
            "write-tree",
        ];
        if writes.contains(sub) && lock.exists() {
            let why = format!("fatal: Unable to create '{}': File exists.", lock.display());
            return refused(128, why);
        }
        if (writes.contains(sub) || *sub == "status") && self.index_corrupt() {
            return refused(128, "error: bad signature\nfatal: index file corrupt");
        }
        self.moved_in();
        self.answered(from, words, &w)
    }

    // [`Repo::git`]'s answer to a command it knows, its words sorted in `w`.
    fn answered(&mut self, from: &str, words: &[&str], w: &Words) -> Said {
        let (sub, args) = words.split_first().unwrap();
        match *sub {
            "rev-parse" => self.rev_parse(from, args),
            "diff" => self.diff(from, &w),
            "status" => self.status(from, &w),
            "show" if w.free.first().is_some_and(|r| r.contains(':')) => self.show(w.free[0]),
            "show" if w.has("--name-only") && w.has("--format=") && !w.has("-m") => {
                self.names_of(w)
            }
            // with its files' counts, each commit named is listed as any log lists it
            "log" if w.has("--no-walk=unsorted") && w.has("--numstat") => self.log(from, args),
            "log" if w.has("--no-walk=unsorted") && w.has("--stdin") => self.each_named(w),
            "log" if w.has("--no-walk=unsorted") && !w.has("--name-only") => self.messages(&w),
            "log" if w.has("-g") && w.free[0] == super::stash::REF => self.stash_listed(w),
            "log" if w.has("-g") => self.last_moves(&w),
            "stash" => self.stash(args),
            "tag" => self.tag(args),
            "log" => self.log(from, args),
            "show" if w.has("-s") || w.has("--name-only") || w.has("--numstat") => {
                self.log(from, &[&["-1"], args].concat())
            }
            "show" => self.show_change(from, &w),
            "rev-list" => self.rev_list(from, args),
            "gc" => self.pruned(),
            // no commit is reached here by a reflog entry alone, so there is none to let go
            "reflog" if w.free.first() == Some(&"expire") => fails(0),
            "reflog" => said(
                self.logged
                    .iter()
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            "read-tree" => self.read_tree(from, w),
            "checkout-index" => self.checkout_index(from, w),
            "update-index" if w.has("--force-remove") => self.off_index(from, w.paths[0]),
            "update-index" if w.has("--assume-unchanged") => self.mark(from, &w, 'h'),
            "update-index" if w.has("--skip-worktree") => self.mark(from, &w, 'S'),
            "update-index" if w.has("--refresh") => self.refreshed(),
            "update-index" => self.put_by_id(w.free[0]),
            "for-each-ref" => self.refs_listed(args),
            "grep" => self.grep(from, args),
            "diff-tree" => self.diff_tree(from, &w),
            "check-attr" => self.attribute(from, &w),
            "check-ignore" => self.ignores(from, w.paths[0]),
            "merge-file" => super::pick::merge_file(&self.top.join(from), args),
            "commit-tree" => self.commit_tree(from, args),
            "revert" if w.has("--quit") => self.quit(),
            "revert" if w.has("--abort") => self.revert_abort(),
            "revert" => self.revert(w),
            "cherry-pick" if w.has("-n") || w.has("--no-commit") => self.pick(args),
            "cherry-pick" if w.has("--continue") => self.pick_on("commit (cherry-pick)"),
            "cherry-pick" if w.has("--skip") || w.has("--abort") => self.pick_off(w.has("--skip")),
            "cherry-pick" => self.pick_made(args),
            "merge-tree" => self.merge_tree(from, w),
            "write-tree" => self.write_tree(),
            "blame" => self.blame(from, w.paths[0]),
            "clean" => self.clean(from, w),
            "cat-file" => self.cat_file(&w),
            "ls-tree" => self.ls_tree(from, &w),
            "merge-base" => self.merge_base(&w),
            "ls-files" => self.ls_files(from, &w),
            "hash-object" if w.has("-t") => {
                // the empty tree, the one asked for from a file
                assert_eq!(w.free, ["tree", "/dev/null"]);
                self.kept(Tree::new())
            }
            "hash-object" if w.has("-w") => {
                self.keep_file(from, w.free.iter().chain(&w.paths).next().unwrap())
            }
            "hash-object" => self.hash_object(from, w.paths[0]),
            "add" => self.add(from, &w),
            "commit" => self.commit(from, args),
            "update-ref" => self.update_ref(&Words::of(&valued(args, "-m").1)),
            "symbolic-ref" => self.symbolic_ref(w),
            "rm" if w.has("--cached") => self.drop_staged(from, w),
            "rm" => self.remove(from, &w),
            "mv" => self.rename(from, w),
            "branch" if w.has("--show-current") => {
                said(self.head.strip_prefix("refs/heads/").unwrap_or_default())
            }
            "branch" => {
                // the branch checked out is not moved by force either
                let force = w.has("-f") && self.head != format!("refs/heads/{}", w.free[0]);
                self.branch((w.free[0], force), w.free.get(1).unwrap_or(&"HEAD"))
            }
            "merge" if w.has("--abort") => self.merge_abort(),
            "merge" if w.has("--quit") => self.quit(),
            "merge" if w.has("--continue") => match self.own.join("MERGE_HEAD").exists() {
                true => self.commit(from, &["--no-edit"]),
                false => refused(
                    128,
                    "fatal: There is no merge in progress (MERGE_HEAD missing).",
                ),
            },
            "merge" => self.merge(args),
            "config" => self.setting(w),
            "checkout" => self.checkout(from, &w),
            "reset" if w.has("--merge") => self.reset_merge(),
            "reset" if !w.paths.is_empty() => self.restore_staged(from, &w.paths),
            "reset" => self.reset(w),
            "restore" => self.restore_staged(from, &[&w.free[..], &w.paths].concat()),
            _ => panic!("the test's git in memory does not know `git {words:?}`"),
        }
    }

    pub fn holds(&self, path: &str) -> bool {
        self.index.contains_key(path) || self.stages.contains_key(path)
    }

    // Every file on disk under the top.
    pub fn on_disk(&self) -> Tree {
        self.on_disk_with(&|_| true)
    }

    // ... with the text of those alone that `wanted` names, the others' empty: for an asker that compares no other text.
    // PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
    pub fn on_disk_with(&self, wanted: &dyn Fn(&str) -> bool) -> Tree {
        let mut all = Tree::new();
        read(&self.top, "", wanted, &mut all);
        all
    }

    // `update-index --assume-unchanged | --skip-worktree <path>`: the path marked `how`, its file on disk looked at no more.
    fn mark(&mut self, from: &str, w: &Words, how: char) -> Said {
        let path = self.spec(from, w.free[0]);
        let Some(path) = path.filter(|p| self.index.contains_key(p)) else {
            return fails(128);
        };
        self.marked.insert(path, how);
        fails(0)
    }

    // The files on disk git would list: each tracked one, a marked one as the index has it, and each that `.gitignore` does not name. A
    // rule that opens with `/` is a path from the top, as is one with a `/` inside it, any other a file's or a directory's name
    // anywhere, whole or as `*<ending>`.
    pub fn work(&self) -> Tree {
        self.work_with(&|_| true)
    }

    // ... with the text of those alone that `wanted` names, as [`Repo::on_disk_with`] gives them.
    pub fn work_with(&self, wanted: &dyn Fn(&str) -> bool) -> Tree {
        let mut all = self.on_disk_with(wanted);
        self.unignored(&mut all);
        let marked = self.marked.keys();
        all.extend(marked.map(|p| (p.clone(), self.index[p].clone())));
        all
    }

    // `all` without each path that is not tracked and that a rule names.
    pub fn unignored(&self, all: &mut Tree) {
        let rules = std::fs::read_to_string(self.top.join(".gitignore"));
        let mut rules = rules.unwrap_or_default();
        let own = std::fs::read_to_string(self.common.join("info/exclude"));
        rules += &format!("\n{}", own.unwrap_or_default());
        let ignored: BTreeSet<&str> = rules.lines().map(|l| l.trim_end_matches('/')).collect();
        let whole = ignored.iter().filter(|l| l.contains('/'));
        let whole = whole.map(|l| l.trim_start_matches('/').to_owned());
        let whole: Vec<String> = whole.collect();
        let endings: Vec<&str> = ignored.iter().filter_map(|l| l.strip_prefix('*')).collect();
        let part_named = |part: &str| {
            ignored.contains(part) || endings.iter().any(|ending| part.ends_with(ending))
        };
        let named = |p: &str| p.split('/').any(part_named) || under(&whole, p);
        all.retain(|p, _| self.holds(p) || !named(p));
    }

    // `check-ignore`: whether a rule names `path`, which is not tracked; it need not stand on disk.
    fn ignores(&self, from: &str, path: &str) -> Said {
        let Some(named) = self.spec(from, path) else {
            return refused(
                128,
                format!("fatal: {path}: '{path}' is outside repository"),
            );
        };
        let mut left = Tree::from([(named, String::new())]);
        self.unignored(&mut left);
        fails(i32::from(!left.is_empty()))
    }

    // The tracked files as they stand on disk.
    pub fn tracked(&self) -> Tree {
        let mut work = self.work_with(&|p| self.holds(p));
        work.retain(|p, _| self.holds(p));
        work
    }

    // The commit `rev` names: HEAD, a merge's other side, a ref by any of its names, or an id or its start.
    pub fn commit_of(&self, rev: &str) -> Option<&Commit> {
        // a commit's whole id, which most askers give, needs no reading
        if let Some(c) = self.commits.iter().find(|c| c.id == rev) {
            return Some(c);
        }
        let rev = rev.strip_suffix("^{commit}").unwrap_or(rev);
        if let Some(at) = rev.rfind(['^', '~']) {
            let (child, n) = (&rev[..at], &rev[at + 1..]);
            let n: usize = if n.is_empty() { 1 } else { n.parse().ok()? };
            let mut of = self.commit_of(child)?;
            if rev[at..].starts_with('^') {
                return self.commit_of(of.parents.get(n.checked_sub(1)?)?);
            }
            for _ in 0..n {
                of = self.commit_of(of.parents.first()?)?;
            }
            return Some(of);
        }
        let named = match rev {
            "HEAD" => self.refs.get(&self.head).unwrap_or(&self.head).clone(),
            "CHERRY_PICK_HEAD" | "MERGE_HEAD" | "REVERT_HEAD" => {
                std::fs::read_to_string(self.own.join(rev)).ok()?
            }
            _ => {
                let held = self.stash_at(rev).or_else(|| self.ref_of(rev));
                held.map_or(rev, String::as_str).to_owned()
            }
        };
        let id = named.trim();
        let id = self.tagged.get(id).map_or(id, String::as_str);
        self.commits
            .iter()
            .find(|c| id.len() >= 4 && c.id.starts_with(id))
            .map(Arc::as_ref)
    }

    // What the ref `rev` names, by any of its names, holds.
    pub fn ref_of(&self, rev: &str) -> Option<&String> {
        ["", "refs/", "refs/tags/", "refs/heads/", "refs/remotes/"]
            .iter()
            .find_map(|p| self.refs.get(&format!("{p}{rev}")))
    }

    // Every file of the commit or the tree `rev` names.
    pub fn files_of(&self, rev: &str) -> Option<Cow<'_, Tree>> {
        if let Some((rev, dir)) = rev.split_once(':') {
            let held = below(&*self.files_of(rev)?, dir);
            return (!held.is_empty()).then_some(Cow::Owned(held));
        }
        let rev = rev.strip_suffix("^{tree}").unwrap_or(rev);
        if let Some(c) = self.commit_of(rev) {
            return Some(Cow::Borrowed(&c.tree));
        }
        if rev == EMPTY_TREE {
            return Some(Cow::Owned(Tree::new()));
        }
        let of_a_commit = || {
            let mut all = self.commits.iter().map(|c| &c.tree);
            all.find(|t| rev.len() == 40 && tree_id(t) == rev)
        };
        let written = self.written.get(rev).map(Arc::as_ref);
        written.or_else(of_a_commit).map(Cow::Borrowed)
    }

    // `config [--local] [--get | --get-all | --unset] <key>`, and with a value the setting made. A key holds one value here.
    fn setting(&mut self, w: &Words) -> Said {
        if w.has("--unset") {
            let was = self.config.remove(w.free[0]);
            return fails(if was.is_some() { 0 } else { 5 });
        }
        if let [key, value] = w.free[..] {
            self.config.insert(key.to_owned(), value.to_owned());
            return fails(0);
        }
        let held = self.config.get(w.free[0]);
        held.map_or_else(|| fails(1), said)
    }

    // The refs and HEAD that are not as `refs` and `head` had them, written in the git directory as git keeps them there.
    pub fn mirror(&self, refs: &BTreeMap<String, String>, head: &str) {
        for name in refs.keys().filter(|n| !self.refs.contains_key(*n)) {
            let _ = std::fs::remove_file(self.common.join(name));
        }
        for (name, id) in self.refs.iter().filter(|(n, id)| refs.get(*n) != Some(id)) {
            super::put(&self.common.join(name), &format!("{id}\n")).unwrap();
        }
        if self.head != head {
            let on = if self.head.starts_with("refs/") {
                "ref: "
            } else {
                ""
            };
            std::fs::write(self.own.join("HEAD"), format!("{on}{}\n", self.head)).unwrap();
        }
    }

    // The files HEAD holds; none before the first commit.
    pub fn head_tree(&self) -> Tree {
        self.commit_of("HEAD")
            .map_or_else(Tree::new, |c| c.tree.clone())
    }

    // The text at `<rev>:<path>`, the revision a commit or a tree, `:<path>` in the index, or `:<n>:<path>` at an unmerged path's stage.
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
        self.files_of(rev)?.get(path).cloned()
    }

    // `word`, where it is `<rev>:./<path>` or `<rev>:../<path>`, with its path from the top: git reads these two from the directory
    // `from`, and any other `<rev>:<path>` as it is written.
    pub fn here<'a>(&self, from: &str, word: &'a str) -> Cow<'a, str> {
        let at = [":./", ":../"].iter().filter_map(|m| word.find(m)).min();
        let whole = at.and_then(|at| {
            let (rev, path) = word.split_at(at + 1);
            Some(rev.to_owned() + &self.spec(from, path)?)
        });
        whole.map_or(Cow::Borrowed(word), Cow::Owned)
    }

    // [`Repo::files_of`] what `rev` names to one who asks in the directory `from`.
    pub fn files_at(&self, from: &str, rev: &str) -> Option<Cow<'_, Tree>> {
        self.files_of(&self.here(from, rev))
    }

    // Each word as a path from the top, read from the directory `from`; None where one leaves the repository.
    pub fn specs(&self, from: &str, words: &[&str]) -> Option<Vec<String>> {
        words.iter().map(|w| self.spec(from, w)).collect()
    }

    pub fn spec(&self, from: &str, word: &str) -> Option<String> {
        if let Some(out) = word.strip_prefix(LEFT_OUT) {
            return Some(LEFT_OUT.to_owned() + &self.spec(from, out)?);
        }
        if let Some(out) = word.strip_prefix(":(exclude,glob)") {
            return Some(format!("{LEFT_OUT}{GLOB}{}", self.spec(from, out)?));
        }
        if let Some(glob) = word.strip_prefix(GLOB) {
            return Some(GLOB.to_owned() + &self.spec(from, glob)?);
        }
        if let Some(name) = word.strip_prefix(":(literal)") {
            assert!(!name.contains('*'), "not known here: {word:?}");
            return self.spec(from, name);
        }
        // another pattern's magic word, taken for a file's name, would match nothing and say so to no one
        assert!(!word.starts_with(":("), "not known here: {word:?}");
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
