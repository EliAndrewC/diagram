// The world's checkout: a clone of a repository at a side's revision, limited to the paths the cases read.
//
// A sparse world is made fresh for every case and side ([`crate::run`]), so what it costs is paid hundreds of times over. A checkout of
// this whole repository takes more than a second, far longer than most of the tools compared; one limited to the paths the case reads
// takes about a fifth of a second. A cases file declares it (`world.checkout`) and the runner makes it, so no comparison writes its own.
// The declaration is part of the world's definition, so both keys move when it does ([`crate::keys`]).
//
// Sparse worlds are for iterating and whole ones for the record: a list too narrow for what a case reads makes both sides fail alike,
// which the comparison reads as agreement. So a `--verify` or `--all` run builds whole worlds, the list ignored ([`Worlds`]), and the
// keys keep the two apart.
//
// A sparse checkout here is git's cone (`sparse-checkout set --cone`): each named directory whole, and the files directly in the root and
// in each named directory's ancestors. `rev` `WORKTREE` is `HEAD` with the repository's uncommitted changes and untracked, unignored
// files inside the cone laid over it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::cases::{fill, Checkout, Worlds};
use crate::run::command;

// The revision that stands for the repository's working tree.
pub const WORKTREE: &str = "WORKTREE";

pub(crate) struct Git<'a> {
    pub(crate) env: &'a [(String, String)],
    pub(crate) timeout: Duration,
    pub(crate) root: &'a Path,
}

impl Git<'_> {
    // `git <args>`'s stdout; a git that exits non-zero is the checkout's failure, its stderr with it.
    pub(crate) fn run(&self, args: &[&str]) -> Result<String, String> {
        let mut words = vec!["git".to_owned()];
        words.extend(args.iter().map(|a| (*a).to_owned()));
        let out = command(&words, self.root, self.env, self.timeout)?;
        if out.exit != 0 {
            return Err(format!(
                "world.checkout: `{}` exited {}:\n{}",
                words.join(" "),
                out.exit,
                out.stderr.trim_end()
            ));
        }
        Ok(out.stdout)
    }
}

// Whether `rel` (a path from the repository's root) is in the cone the `sparse` directories name: every path when none is named.
#[must_use]
pub fn in_cone(rel: &str, sparse: &[String]) -> bool {
    let dir = rel.rsplit_once('/').map_or("", |p| p.0);
    sparse.is_empty()
        || dir.is_empty()
        || sparse.iter().any(|e| {
            rel.starts_with(&format!("{e}/")) || e == dir || e.starts_with(&format!("{dir}/"))
        })
}

// One path of the working tree laid over the checkout: copied (a link as a link), or removed where the working tree deleted it. What
// stood at the path in the checkout goes first, a directory too - a working tree may hold a file where `HEAD` holds a directory.
fn lay(src: &Path, laid: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(laid) {
        Ok(m) if m.is_dir() => std::fs::remove_dir_all(laid)?,
        Ok(_) => std::fs::remove_file(laid)?,
        Err(_) => {}
    }
    let Ok(meta) = std::fs::symlink_metadata(src) else {
        return Ok(());
    };
    laid.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    if meta.file_type().is_symlink() {
        std::os::unix::fs::symlink(std::fs::read_link(src)?, laid)
    } else {
        std::fs::copy(src, laid).map(drop)
    }
}

// The working tree's changes and untracked files inside the cone, each laid over the checkout ([`lay`]).
pub(crate) fn overlay(git: &Git, repo: &str, dest: &Path, sparse: &[String]) -> Result<(), String> {
    let changed = git.run(&[
        "-C",
        repo,
        "diff",
        "HEAD",
        "--name-only",
        "--no-renames",
        "-z",
    ])?;
    let untracked = git.run(&["-C", repo, "ls-files", "-o", "--exclude-standard", "-z"])?;
    for rel in changed.split('\0').chain(untracked.split('\0')) {
        if rel.is_empty() || !in_cone(rel, sparse) {
            continue;
        }
        if let Err(e) = lay(&Path::new(repo).join(rel), &dest.join(rel)) {
            return Err(format!("world.checkout: the working tree's {rel}: {e}"));
        }
    }
    Ok(())
}

// The checkout made into `world`: the clone, its cone, the revision and, for `WORKTREE`, the working tree's changes over it. `Whole`
// worlds ignore the sparse list: the whole revision, and every change of the working tree laid over it.
//
// # Errors
//
// A git command that fails, or a file of the working tree that cannot be copied.
pub fn make(
    co: &Checkout,
    (root, world): (&Path, &Path),
    vars: &BTreeMap<String, String>,
    (env, timeout, worlds): (&[(String, String)], Duration, Worlds),
) -> Result<(), String> {
    let git = Git { env, timeout, root };
    let repo = root.join(fill(&co.repo, vars)).display().to_string();
    let dest: PathBuf = world.join(fill(&co.into, vars));
    let at = dest.display().to_string();
    git.run(&["clone", "-q", "--shared", "--no-checkout", &repo, &at])?;
    let sparse: Vec<String> = match worlds {
        Worlds::Sparse => co.sparse.iter().map(|p| fill(p, vars)).collect(),
        Worlds::Whole => Vec::new(),
    };
    if !sparse.is_empty() {
        let mut args = vec!["-C", &at, "sparse-checkout", "set", "--cone"];
        args.extend(sparse.iter().map(String::as_str));
        git.run(&args)?;
    }
    let rev = fill(&co.rev, vars);
    let worktree = rev == WORKTREE;
    git.run(&[
        "-C",
        &at,
        "checkout",
        "-q",
        if worktree { "HEAD" } else { &rev },
    ])?;
    if worktree {
        overlay(&git, &repo, &dest, &sparse)?;
    }
    Ok(())
}
