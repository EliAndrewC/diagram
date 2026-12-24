// What a hand-in asks of git and of the pool's trees, in one place: each such read and act is a door [`Found`] holds, while the registry,
// the logs and the marks are read and written as files. In use the doors are the live calls ([`Doors::live`]); in the module's tests they
// are plain values, so a refusal, a ref kept, a `done` line and a reply are each tested with no git started. A door decides nothing: what
// it answers is read by the module.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::Tree;
use l7r_gate_core::Reply;

use super::{dones, git, pool_log, rest, uncarried, Done};
use crate::builder_tree::{self, stopped_merge, Env, NoPool, Pool};

// A git's run: whether it succeeded, what it printed and what it said on stderr.
pub(super) type Ran = (bool, String, String);
// The tasks a release frees and their feature.
pub(super) type Hold<'a> = (&'a [String], &'a str);
// The tree turned back, the commit its work is kept since and the code paths named.
pub(super) type Back<'a> = (&'a Tree, &'a str, &'a [String]);

pub(super) struct Doors {
    // The environment a hand-in's end runs under.
    pub env: Box<dyn Fn() -> Env>,
    // `git -C <dir> <args>`.
    pub git: Box<dyn Fn(&Path, &[&str]) -> Ran>,
    // The pool a directory is in.
    pub pool: Box<dyn Fn(&Path) -> Result<Pool, NoPool>>,
    // A tree's own git directory, or why git could not name it.
    pub git_dir: Box<dyn Fn(&Path) -> Result<PathBuf, String>>,
    // The done commits a clone keeps.
    pub dones: Box<dyn Fn(&Path) -> Result<Vec<Done>, String>>,
    // The commits of those done commits the clone's HEAD does not hold.
    pub uncarried: Box<dyn Fn(&Path, &[Done]) -> BTreeSet<String>>,
    // Why a tree's changed paths lack a change its integrate repair's rest names.
    pub unapplied: Box<dyn Fn(&Path, &[(String, String)]) -> Option<String>>,
    // The commits a tree's start base held beyond `origin/main`.
    pub base_held: Box<dyn Fn(&Pool, &Path) -> Vec<String>>,
    // A hand-in ref deleted where it still stands at the commit read.
    pub delete: Box<dyn Fn(&Path, &str, &str)>,
    // The tree of a hold released.
    pub release: Box<dyn Fn(&Pool, Hold, &Env) -> Reply>,
    // A fix-up's own tree released.
    pub release_merge: Box<dyn Fn(&Pool, &Path, Hold, &Env) -> Reply>,
    // A tree turned back to the Rust builders.
    pub turn_back: Box<dyn Fn(&Pool, Back, &Env) -> Result<Reply, String>>,
    // A tree freed because its task waits on another, its work since a commit kept.
    pub wait: Box<dyn Fn(&Pool, (&Tree, &str), &Env) -> Result<(String, Reply), String>>,
    // Whether a fix-up's merge into `staging` is owed in a tree.
    pub owed: Box<dyn Fn(&Path) -> bool>,
    // The refusal in a tree its batch's next fix-up moved on from.
    pub moved_on: Box<dyn Fn(&Path, &[Tree], Hold) -> Option<Reply>>,
    // The next dispatch.
    pub next: Box<dyn Fn(&Pool, &str) -> String>,
    // The done commits `staging` lacks.
    pub off_staging: Box<dyn Fn(&Path) -> String>,
}

impl Doors {
    // The doors in use.
    pub(super) fn live() -> Self {
        Self {
            env: Box::new(Env::live),
            git: Box::new(git),
            pool: Box::new(builder_tree::pool),
            git_dir: Box::new(builder_tree::tree_git_dir),
            dones: Box::new(dones),
            uncarried: Box::new(|clone, all| {
                let waiting = uncarried(clone, all);
                waiting.iter().map(|d| d.sha.clone()).collect()
            }),
            unapplied: Box::new(rest::unapplied),
            base_held: Box::new(pool_log::base_held),
            delete: Box::new(|clone, refname, sha| {
                let _ = l7r_lane::task_refs::delete(clone, refname, sha);
            }),
            release: Box::new(|p, (tasks, feature), env| {
                builder_tree::release(p, tasks, feature, env)
            }),
            release_merge: Box::new(stopped_merge::release),
            turn_back: Box::new(|p, (held, since, code), env| {
                builder_tree::turned_back(p, held, since, code, env)
            }),
            wait: Box::new(|p, (held, since), env| builder_tree::waiting(p, held, since, env)),
            owed: Box::new(|tree| stopped_merge::of(tree).is_some()),
            moved_on: Box::new(stopped_merge::moved_on),
            next: Box::new(crate::builder_queue::dispatch),
            off_staging: Box::new(super::off_staging),
        }
    }
}
