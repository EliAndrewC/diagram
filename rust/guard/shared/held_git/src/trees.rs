// The linked trees of a repository in memory: `worktree add`, `list`, `lock`, `prune` and `remove`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::state::{Repo, Tree, Words, OF_ONE_TREE};
use super::write::valued;
use super::{fails, innermost, outside, refused, said, shared};
use crate::Said;

// `worktree <what> ..` asked in `at`, one of `repos`.
pub(super) fn worktree(repos: &mut Vec<Repo>, at: &Path, words: &[&str]) -> Said {
    let known = super::state::known("worktree").unwrap();
    let (branch, rest) = valued(&words[2..], "-b");
    let w = Words::of(&rest);
    if let Some(flag) = w.flags.iter().find(|f| !known.contains(f)) {
        panic!("the test's git in memory does not know `{flag}` of `git {words:?}`");
    }
    let Some(repo) = innermost(repos, at) else {
        return outside();
    };
    let common = repo.common.clone();
    let place = |repos: &[Repo]| {
        let path = at.join(w.free[0]);
        let path = path.canonicalize().unwrap_or(path);
        let held = repos.iter().position(|r| r.top == path && r.linked());
        held.ok_or_else(|| refused(128, format!("fatal: '{}' is not a working tree", w.free[0])))
    };
    match words[1] {
        "add" => match added(repos, at, branch.first().copied(), &w) {
            Ok(tree) => {
                let top = tree.top.clone();
                repos.push(tree);
                shared(repos, &top);
                fails(0)
            }
            Err(no) => no,
        },
        "list" => {
            let ours = repos.iter().filter(|r| r.common == common);
            let row = match w.has("--porcelain") {
                true => Repo::listed_tree,
                false => Repo::tree_row,
            };
            said(ours.map(row).collect::<String>())
        }
        "lock" => match place(repos) {
            Ok(i) => {
                std::fs::write(repos[i].own.join("locked"), "").unwrap();
                fails(0)
            }
            Err(no) => no,
        },
        // the entry of a tree gone from disk dropped, so that another can be made at its path
        "prune" => {
            let gone = |r: &Repo| r.common == common && r.linked() && !r.top.exists();
            repos.retain(|r| !gone(r) || r.locked() || std::fs::remove_dir_all(&r.own).is_err());
            fails(0)
        }
        "remove" => match place(repos) {
            Ok(i) => {
                let every = Words::of(&["-uall"]);
                let dirty = || !repos[i].status("", &every).out.is_empty();
                if repos[i].locked() || (!w.has("--force") && dirty()) {
                    return refused(128, format!("fatal: cannot remove '{}'", w.free[0]));
                }
                let tree = repos.remove(i);
                let _ = std::fs::remove_dir_all(&tree.top);
                std::fs::remove_dir_all(&tree.own).unwrap();
                fails(0)
            }
            Err(no) => no,
        },
        _ => panic!("the test's git in memory does not know `git {words:?}`"),
    }
}

// The tree `at` stands in where code made it by hand of three files: its `.git` names a directory whose `commondir` is that of one of
// `repos`, and whose `HEAD` names a commit. Its index is empty.
pub(super) fn by_hand(repos: &[Repo], at: &Path) -> Option<Repo> {
    let read = |at: PathBuf| Some(std::fs::read_to_string(at).ok()?.trim().to_owned());
    let top = at.ancestors().find(|d| d.join(".git").is_file())?;
    let own = PathBuf::from(read(top.join(".git"))?.strip_prefix("gitdir: ")?);
    let common = own.join(read(own.join("commondir"))?).canonicalize().ok()?;
    let mut tree = repos.iter().find(|r| r.common == common)?.clone();
    tree.head = read(own.join("HEAD"))?;
    (tree.top, tree.own) = (top.to_path_buf(), own);
    (tree.index, tree.stages, tree.logged) = Default::default();
    tree.refs.retain(|name, _| !name.starts_with(OF_ONE_TREE));
    tree.mirrored = false;
    Some(tree)
}

// The directory `path` made for a new tree, by its real path; or git's refusal where a file or a directory with something in it stands
// there, or where it cannot be made.
fn made(path: &Path) -> Result<PathBuf, Said> {
    let full = std::fs::read_dir(path).is_ok_and(|mut d| d.next().is_some());
    if full || path.is_file() {
        let why = format!("fatal: '{}' already exists", path.display());
        return Err(refused(128, why));
    }
    let new = std::fs::create_dir_all(path).and_then(|()| path.canonicalize());
    new.map_err(|e| {
        refused(
            128,
            format!("fatal: could not make '{}': {e}", path.display()),
        )
    })
}

// `worktree add <path> [<commit>]` in `at`: the new tree, a repository of its own here that stands on the branch named, detached at any
// other commit, or on the new branch `made_on`, or with neither named on one of the directory's name; `--detach` leaves every branch. The
// place of a tree gone from disk is taken where the add is forced.
fn added(repos: &mut Vec<Repo>, at: &Path, made_on: Option<&str>, w: &Words) -> Result<Repo, Said> {
    let base = innermost(repos, at).unwrap().clone();
    if let Some(taken) = made_on.filter(|b| base.refs.contains_key(&format!("refs/heads/{b}"))) {
        let why = format!("fatal: a branch named '{taken}' already exists");
        return Err(refused(255, why));
    }
    let rev = w.free.get(1).unwrap_or(&"HEAD");
    let Some(id) = base.commit_of(rev).map(|c| c.id.clone()) else {
        return Err(refused(128, format!("fatal: invalid reference: {rev}")));
    };
    let path = at.join(w.free[0]);
    let mut tree = base.clone();
    let top = made(&path)?;
    if let Some(stood) = repos.iter().position(|r| r.top == top) {
        if !w.has("-f") && !w.has("--force") {
            std::fs::remove_dir(&top).unwrap();
            let why = format!(
                "fatal: '{}' is a missing but already registered worktree",
                w.free[0]
            );
            return Err(refused(128, why));
        }
        std::fs::remove_dir_all(&repos.remove(stood).own).unwrap();
    }
    let name = top.file_name().unwrap().to_string_lossy().into_owned();
    let dirs = base.common.join("worktrees");
    let mut names = (0..).map(|n| {
        if n == 0 {
            name.clone()
        } else {
            format!("{name}{n}")
        }
    });
    let own = names.find(|n| !dirs.join(n).exists()).unwrap();
    crate::worktree(&base.common, &top, &own);
    (tree.top, tree.own) = (top, dirs.join(own));
    let new = made_on.is_some() || w.free.len() < 2;
    let own_name = if new { name.as_str() } else { rev };
    let branch = format!("refs/heads/{}", made_on.unwrap_or(own_name));
    tree.head.clone_from(&id);
    if !w.has("--detach") && (new || tree.refs.contains_key(&branch)) {
        tree.refs.entry(branch.clone()).or_insert(id);
        tree.head = branch;
    }
    tree.index = Tree::new();
    tree.stages = BTreeMap::new();
    tree.logged = Vec::new();
    // where it is made on, once: git's own reflog of a new tree has the same commit twice
    tree.stood = Vec::new();
    tree.stands(&(String::new(), None));
    tree.refs.retain(|name, _| !name.starts_with(OF_ONE_TREE));
    tree.fill();
    tree.index_stands();
    tree.moves(&base.refs);
    if tree.mirrored {
        tree.mirror(&base.refs, "");
    }
    Ok(tree)
}

impl Repo {
    // Its row in the plain `worktree list`.
    fn tree_row(&self) -> String {
        let head = self.commit_of("HEAD").map_or("", |c| &c.id[..7]);
        let on = match self.head.strip_prefix("refs/heads/") {
            Some(branch) => format!("[{branch}]"),
            None => "(detached HEAD)".to_owned(),
        };
        format!("{} {head} {on}\n", self.top.display())
    }

    // Whether it is a linked tree, not the checkout.
    fn linked(&self) -> bool {
        self.own != self.common
    }

    // Whether `worktree lock` holds it, so that nothing removes it.
    fn locked(&self) -> bool {
        self.own.join("locked").exists()
    }

    // This tree's entry in `worktree list --porcelain`.
    fn listed_tree(&self) -> String {
        let head = self.commit_of("HEAD").map_or("", |c| c.id.as_str());
        let on = if self.head.starts_with("refs/") {
            format!("branch {}", self.head)
        } else {
            "detached".to_owned()
        };
        let locked = if self.locked() { "locked\n" } else { "" };
        let at = if self.apart() { &self.own } else { &self.top };
        format!("worktree {}\nHEAD {head}\n{on}\n{locked}\n", at.display())
    }
}
