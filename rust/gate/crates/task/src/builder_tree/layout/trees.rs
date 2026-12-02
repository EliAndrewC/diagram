//! `l7r-gate builder-tree layout move trees` and `layout restore trees` (`make layout-move STEP=trees`, `make layout-restore
//! STEP=trees`; feature 463 T116, step 6's unit M1b, plan D6): STEP 7'S MOVE AND ITS INVERSE, on the same world.
//!
//! THE MOVE refuses, nothing written, while any precondition [`grounds`](super::grounds) lists does not stand - every one that does
//! not named at once with its fix, the form of `make tiers-staged`'s refusals. Else it makes step 7's unit V1 job (1): each tree
//! of [`ROLES`] at `<checkout>/.worktrees/<role>`, `git worktree add --detach` at the checkout's `origin/main`, a tree already made
//! there left as it is (the move runs again safely); and names each in the CHECKOUT'S registry (`<checkout>/.git/builder-pool.json`)
//! FREE - no task, no feature, no reserved holder, the coordinator's among them: the resolver reads the new layout exactly where an
//! entry is held by `coordinator` (463 T122), so a held entry here would switch `/diagram`'s tools before step 8; the reserved
//! holders are T118's to write at the cutover. An entry the registry has for a tree already is kept as it is. A tree git could not
//! make stops the move: the trees made so far are named and logged, and the refusal names the restore.
//!
//! THE RESTORE (step 7's rollback) removes the new trees - `git worktree remove`, unforced: empty by construction, so a tree holding
//! any path (`git status --porcelain`) refuses the restore whole, nothing removed - their build caches (`<cache>/<role>`,
//! `builder_pool::cache`), each only where its tree is gone and no entry kept names a tree of the same last component (a cache is
//! named by it: a stranger's or another tree's is left), and their registry entries. It is refused, nothing removed, where any entry of the layout's trees is held,
//! or the registry holds a `coordinator` entry: the cutover (step 8) has run, and is undone first. A path at a role's place that is no
//! worktree of the checkout is no tree of the move's and is left, said.
//!
//! Each run that writes writes one `layout` line on the lane's log (`l7r-lane/lane.jsonl` of the clone's common directory, D6):
//! `verb`, `step`, `checkout`, `made` (or `removed`), `left`; a refusal writes nothing. The warming and the record, V1's jobs (2) and
//! (3), are step 7's run, not this unit's.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Tree};
use serde_json::json;

use super::super::{lock, refused, Env, Pool};
use super::{grounds, Step, World, MAIN, ROLES};
use crate::reply;

/// The checkout's git common directory, where its registry is: `<checkout>/.git` for the main checkout.
pub(super) fn common_of(w: &World) -> PathBuf {
    l7r_shared::layout::common_dir(&w.checkout).unwrap_or(w.checkout.join(".git"))
}

/// The registry's entry for `tree`, compared by path as written or canonical.
pub(super) fn entry_of<'a>(trees: &'a [Tree], tree: &Path) -> Option<&'a Tree> {
    let want = super::canonical(tree);
    trees
        .iter()
        .find(|t| t.tree == tree || super::canonical(&t.tree) == want)
}

/// `git <args>` in `dir`: done, or git's stderr where it failed and why where it did not start - one arm for both, so the start no
/// test can fail is said by a line a test reaches (`crate::unstarted`, lane-74's fix-up r118).
fn ran(dir: &Path, args: &[&str]) -> Result<(), String> {
    let o = crate::unstarted(crate::git_out(dir, args), "git did not start: ")?;
    o.status
        .success()
        .then_some(())
        .ok_or_else(|| String::from_utf8_lossy(&o.stderr).trim().to_owned())
}

/// The `layout` line on the lane's log; the line saying it could not be written where it could not.
fn logged(w: &World, env: &Env, fields: &serde_json::Value) -> String {
    match l7r_shared::lane_log::write::append(&w.common, &env.now, "layout", fields) {
        Ok(()) => format!(
            "a `layout` line written on the lane's log, {}\n",
            l7r_shared::lane_log::write::path(&w.common).display()
        ),
        Err(e) => format!("the `layout` line could NOT be written: {e}\n"),
    }
}

/// The move's refusal while any precondition does not stand, every one that does not named with its fix; `None` where all stand.
fn unmet(step: Step, w: &World) -> Option<Reply> {
    let not: Vec<_> = grounds(step, w)
        .into_iter()
        .filter_map(|g| g.fix.map(|f| (g.said, f)))
        .collect();
    if not.is_empty() {
        return None;
    }
    let mut said = format!(
        "layout-move: refused - nothing written: step trees (463 step 7) waits on {} precondition{} (make layout-check STEP=trees lists them all):\n",
        not.len(),
        if not.len() == 1 { "" } else { "s" }
    );
    for (g, fix) in &not {
        let _ = writeln!(said, "  - {g} - {fix}");
    }
    Some(refused(said))
}

/// Each role's tree made at `main` (`git worktree add --detach`), one standing already left: the trees made, those left, and the
/// first git could not make (the move stops there).
fn make_trees(w: &World, main: &str) -> (Vec<PathBuf>, Vec<PathBuf>, Option<String>) {
    let standing = w.worktrees();
    let (mut made, mut left) = (Vec::new(), Vec::new());
    for role in ROLES {
        let at = w.tree(role);
        if w.made(role, &standing) {
            left.push(at);
            continue;
        }
        let text = at.to_string_lossy().into_owned();
        match ran(
            &w.checkout,
            &["worktree", "add", "-q", "--detach", &text, main],
        ) {
            Ok(()) => made.push(at),
            Err(why) => return (made, left, Some(format!("{text}: {why}"))),
        }
    }
    (made, left, None)
}

/// Each tree made or left named FREE in the checkout's registry where it has no entry yet: how many were named, and the line
/// saying the registry could not be written where it could not.
fn name_free(common: &Path, made: &[PathBuf], left: &[PathBuf], env: &Env) -> (usize, String) {
    let mut trees = builder_pool::read_all(common);
    let mut named = 0;
    for at in made.iter().chain(left) {
        if entry_of(&trees, at).is_none() {
            trees.push(Tree {
                tree: at.clone(),
                feature: String::new(),
                tasks: Vec::new(),
                since: env.now.clone(),
            });
            named += 1;
        }
    }
    let mut err = String::new();
    if named > 0 {
        if let Err(e) = builder_pool::write(common, &trees) {
            let _ = writeln!(err, "layout-move: the registry could NOT be written: {e}");
        }
    }
    (named, err)
}

/// `layout move <step>` (the module's doc).
pub(crate) fn r#move(p: &Pool, word: &str, env: &Env) -> Reply {
    let step = match Step::of(word) {
        Ok(s) => s,
        Err(why) => return refused(why.replace("layout STEP", "layout-move STEP")),
    };
    let w = World::of(p, env);
    if let Some(refusal) = unmet(step, &w) {
        return refusal;
    }
    let main = w
        .git(&["rev-parse", MAIN])
        .map(|s| s.trim().to_owned())
        .unwrap_or_default();
    let common = common_of(&w);
    let turn = lock(&common, env.lock_tries);
    let (made, left, failed) = make_trees(&w, &main);
    let (named, mut err) = name_free(&common, &made, &left, env);
    drop(turn);
    let mut out = String::new();
    for at in &made {
        let _ = writeln!(
            out,
            "layout-move: made {}, detached at {MAIN} ({}); its build cache {} is cold until step 7 warms it",
            at.display(),
            super::short(&main),
            builder_pool::cache(&env.cache, at).display()
        );
    }
    for at in &left {
        let _ = writeln!(
            out,
            "layout-move: {} stands already - left as it is",
            at.display()
        );
    }
    let _ = writeln!(
        out,
        "layout-move: {named} tree{} named FREE in {}, the checkout's registry (no holder: the reserved ones are the cutover's, 463 T118)",
        if named == 1 { "" } else { "s" },
        common.join(builder_pool::FILE).display()
    );
    let paths = |v: &[PathBuf]| {
        v.iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
    };
    out.push_str(&logged(
        &w,
        env,
        &json!({"verb": "move", "step": "trees", "checkout": w.checkout, "main": main, "made": paths(&made), "left": paths(&left), "failed": failed}),
    ));
    if let Some(f) = failed {
        let _ = writeln!(
            err,
            "layout-move: STOPPED - git worktree add could not make {f}; the trees made so far stand and are named - make layout-restore STEP=trees removes them, or fix the cause and run make layout-move STEP=trees again"
        );
        return reply(out, err, 1);
    }
    let code = i32::from(!err.is_empty());
    reply(out, err, code)
}

/// What the restore's output, errors and log line gather: the trees removed and the paths left.
#[derive(Default)]
struct Undone {
    out: String,
    err: String,
    removed: Vec<String>,
    left: Vec<String>,
}

/// The grounds that hold the restore: the coordinator's entry (the cutover has run), a role's entry held, a role's tree not empty
/// or unreadable.
fn held(w: &World, trees: &[Tree], standing: &[PathBuf]) -> Vec<String> {
    let mut held = Vec::new();
    if let Some(c) = trees.iter().find(|t| t.coordinator()) {
        held.push(format!(
            "the checkout's registry holds the coordinator's entry ({}): the cutover (step 8) has run - undo it first",
            c.tree.display()
        ));
    }
    for role in ROLES {
        let at = w.tree(role);
        if let Some(t) = entry_of(trees, &at).filter(|t| !t.free()) {
            held.push(format!(
                "{} is held by {} in the checkout's registry",
                at.display(),
                t.holder()
            ));
        }
        if w.made(role, standing) {
            let dirty = super::git_in(&at, &["status", "--porcelain"]);
            match dirty {
                Some(s) if s.trim().is_empty() => {}
                Some(s) => held.push(format!(
                    "{} holds {} path{} (git status --porcelain) - it is not empty, so it is no tree the move left",
                    at.display(),
                    s.lines().count(),
                    if s.lines().count() == 1 { "" } else { "s" }
                )),
                None => held.push(format!("{}: git status could not read it", at.display())),
            }
        }
    }
    held
}

/// A role's tree removed (`git worktree remove`, unforced) where it is the checkout's worktree, a stranger's path left and said:
/// whether its path is gone, so its cache may go.
fn remove_tree(w: &World, role: &str, standing: &[PathBuf], u: &mut Undone) -> bool {
    let at = w.tree(role);
    let text = at.to_string_lossy().into_owned();
    // its cache goes only with its tree: removed here, or gone already (no path at all, a link either); never a stranger's
    let gone = std::fs::symlink_metadata(&at).is_err();
    if w.made(role, standing) {
        match ran(&w.checkout, &["worktree", "remove", &text]) {
            Ok(()) => {
                let _ = writeln!(u.out, "layout-restore: removed {text}");
                u.removed.push(text);
                return true;
            }
            Err(why) => {
                let _ = writeln!(
                    u.err,
                    "layout-restore: git worktree remove {text} failed: {why}"
                );
            }
        }
    } else if at.exists() {
        let _ = writeln!(
            u.out,
            "layout-restore: {text} is no worktree of {} - no tree of the move's, left as it is",
            w.checkout.display()
        );
        u.left.push(text);
    }
    gone
}

/// A removed tree's build cache removed, never one a kept entry's tree shares (a cache is named by its tree's last component) nor
/// the cache root itself.
fn remove_cache(at: &Path, gone: bool, kept: &[Tree], env: &Env, u: &mut Undone) {
    let cache = builder_pool::cache(&env.cache, at);
    let shared = kept
        .iter()
        .any(|t| builder_pool::cache(&env.cache, &t.tree) == cache);
    if !gone || shared || cache == env.cache || !cache.is_dir() {
        return;
    }
    match std::fs::remove_dir_all(&cache) {
        Ok(()) => {
            let _ = writeln!(
                u.out,
                "layout-restore: removed its build cache {}",
                cache.display()
            );
        }
        Err(e) => {
            let _ = writeln!(
                u.err,
                "layout-restore: its build cache {}: {e}",
                cache.display()
            );
        }
    }
}

/// `layout restore <step>` (the module's doc).
pub(crate) fn restore(p: &Pool, word: &str, env: &Env) -> Reply {
    if let Err(why) = Step::of(word) {
        return refused(why.replace("layout STEP", "layout-restore STEP"));
    }
    let w = World::of(p, env);
    let common = common_of(&w);
    let turn = lock(&common, env.lock_tries);
    let trees = builder_pool::read_all(&common);
    let standing = w.worktrees();
    let held = held(&w, &trees, &standing);
    if !held.is_empty() {
        drop(turn);
        let mut said = format!(
            "layout-restore: refused - nothing removed: {} ground{} hold{} step trees' restore:\n",
            held.len(),
            if held.len() == 1 { "" } else { "s" },
            if held.len() == 1 { "s" } else { "" }
        );
        for h in &held {
            let _ = writeln!(said, "  - {h}");
        }
        return refused(said);
    }
    let ours: Vec<PathBuf> = ROLES.iter().map(|r| w.tree(r)).collect();
    let kept: Vec<Tree> = trees
        .iter()
        .filter(|t| {
            !ours
                .iter()
                .any(|o| entry_of(std::slice::from_ref(*t), o).is_some())
        })
        .cloned()
        .collect();
    let mut u = Undone::default();
    for role in ROLES {
        let at = w.tree(role);
        let gone = remove_tree(&w, role, &standing, &mut u);
        remove_cache(&at, gone, &kept, env, &mut u);
    }
    let Undone {
        mut out,
        mut err,
        removed,
        left,
    } = u;
    let dropped = trees.len() - kept.len();
    if dropped > 0 {
        if let Err(e) = builder_pool::write(&common, &kept) {
            let _ = writeln!(
                err,
                "layout-restore: the registry could NOT be written: {e}"
            );
        }
    }
    drop(turn);
    let _ = writeln!(
        out,
        "layout-restore: {dropped} entr{} dropped from {}, the checkout's registry",
        if dropped == 1 { "y" } else { "ies" },
        common.join(builder_pool::FILE).display()
    );
    out.push_str(&logged(
        &w,
        env,
        &json!({"verb": "restore", "step": "trees", "checkout": w.checkout, "removed": removed, "left": left}),
    ));
    let code = i32::from(!err.is_empty());
    reply(out, err, code)
}

#[cfg(test)]
mod tests;
