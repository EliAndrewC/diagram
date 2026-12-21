// A REPAIR'S HOLD GROWN (feature 468 T201): the correctness tier's later red ejection JOINS the open repair (468 T200, the lane's
// `snapshot/red.rs`), so the entry's tasks and ejected changes can grow while the tree its builder was briefed into stays held for
// the tasks it named; the lane's runner then restarts that builder on the entry as it now stands (the lane's
// `dispatch/builder/tier.rs`), and its brief (`make builder-brief T=<every task> ... REPAIR=r<n>`, taken `at=staging
// keep=pick:<every change>`) found the tree held by a part of its bundle - handed back untouched, then refused by
// `builder_brief.rs`'s `holder_of` ("a bundle is one hold, taken whole").
//
// Such a take GROWS the hold instead ([`wanted`], [`grow`]): the tree's uncommitted edits - the earlier run's work on the repair,
// the changes its handout applied among them - kept as a commit object no ref names, the tree brought to the start the take names
// (`staging`'s tip as it now stands, which holds every joined change reverted), those edits applied back uncommitted by the
// no-commit carry's door, then each change the tree does not yet build on applied `--stacked` as a handout's are (`keep.rs`'s
// pick); and the registry's hold extended to every task, a `take` line logged for it and each change it builds on logged again
// under it, so the hand-in's reading of the hold (`builder_done/pool_log.rs`) finds them. WHY THE MOVE TO THE START, not a pick
// onto the tree as it stands: a change ejected by the same snapshot's re-check stood committed in the tree's HEAD (the tree was
// handed out before its revert), so a pick there applied nothing and the hand-in, which carries the tree's own delta onto
// `staging`, would have left it reverted. A conflict is kept for the builder as a handout's is; an apply that cannot end so puts
// the tree back as it stood (its HEAD and edits) and refuses, the hold not grown. A tree holding an unmerged path is refused, its
// edits untouched: what is resolved there is its builder's to finish.
//
// THE MOVE LEAVES THE TASK BRANCH WHERE IT STOOD (499 T77): the tree is detached before it is moved to the start, and the branch
// it stood on dropped once the grow holds (`task_branch::dropped`: only while it still stands at the hold's recorded base), or
// stood on again where the grow is refused. WHY: r673's restart grew b4 on 2026-12-20 at 23:53:33Z while it stood on
// `task/497-T26`, so the move took that branch onto `staging`'s tip, 490 T49's eject revert 5b8cb41753; the hand-in read that
// commit as T26's done commit not carried and was refused.

use std::fmt::Write as _;
use std::path::Path;

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::Reply;

use super::keep::{self, PICK};
use super::{git, holds, lock, log_line, refused, save, text, Env, Pool};
use crate::dones::{apply_one, builds_on, built_on, rest};
use crate::reply;

// The tree of `trees` a take of `tasks` of `feature` with `keep` grows: one held by some of the tasks but not all, where the take
// applies a repair's ejected changes (`keep=pick:...`); none otherwise, a take as before.
pub(super) fn wanted(
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
    keep: Option<&str>,
) -> Option<usize> {
    keep?.strip_prefix(PICK)?.strip_prefix(':')?;
    trees
        .iter()
        .position(|t| holds(t, tasks, feature) && !tasks.iter().all(|x| t.tasks.contains(x)))
}

// THE GROWTH (the module's doc) of tree `i` of `trees` for `tasks` of `feature`, its start `start` and the take's `keep`: the
// tree's path, or the refusal with the tree as it stood.
pub(super) fn grow(
    p: &Pool,
    trees: &[Tree],
    i: usize,
    (tasks, feature): (&[String], &str),
    (start, keep): (&str, &str),
    env: &Env,
) -> Reply {
    let tree = trees[i].tree.clone();
    let was = trees[i].holder();
    let mut grown = trees[i].clone();
    for t in tasks {
        if !grown.tasks.contains(t) {
            grown.tasks.push(t.clone());
        }
    }
    let holder = grown.holder();
    let unmerged = keep::unmerged_of(crate::git_out(
        &tree,
        &["diff", "--name-only", "--diff-filter=U"],
    ));
    if let Some(why) = unmerged_refusal(unmerged, &tree, &was, &holder) {
        return refused(why);
    }
    let before = built_on(p, &tree, &was);
    let shas = keep.strip_prefix(PICK).unwrap_or_default();
    let new: Vec<&str> = shas
        .trim_start_matches(':')
        .split(',')
        .filter(|s| !s.is_empty() && !before.iter().any(|b| b == s))
        .collect();
    // the hold's take line first, so the hold's reading (since its last take) finds what it builds on under its new holder; marked
    // `grown` (468 T211), so the hand-in's reading of what was handed in (`pool_log::handed`) reads past it
    grown_take(p, env, &tree, &holder);
    for sha in &before {
        builds_on(p, &tree, &holder, sha, env);
    }
    // 499 T77: off its task branch before the move to the start, which would take the branch with it onto `staging`'s tip
    let stood = super::task_branch::detached(&tree);
    let said = match carried(p, &tree, start, &holder, &new, env) {
        Ok(said) => {
            super::task_branch::dropped(
                (&p.common, &p.clone),
                &tree,
                (&trees[i].tasks, feature),
                stood,
            );
            said
        }
        Err(why) => {
            if let Some(branch) = &stood {
                git(&tree, &["symbolic-ref", "HEAD", branch]);
            }
            grown_take(p, env, &tree, &was);
            for sha in &before {
                builds_on(p, &tree, &was, sha, env);
            }
            return refused(why);
        }
    };
    let turn = lock(&p.common, env.lock_tries);
    let mut current = builder_pool::read_all(&p.common);
    for t in current.iter_mut().filter(|t| t.tree == tree) {
        t.tasks.clone_from(&grown.tasks);
    }
    let mut notes = format!("builder-tree: {} grown from {was} to {holder} (468 T201: a later ejection joined its repair), its edits carried onto {}\n{said}", tree.display(), start.get(..10).unwrap_or(start));
    notes.push_str(&save(p, &current));
    drop(turn);
    notes.push_str(&crate::go::go(&p.common, tasks, feature));
    reply(format!("{}\n", tree.display()), notes, 0)
}

// `tree`'s uncommitted edits carried onto `start` and each of `new` applied after them, for `holder` (the module's doc): what was
// said, or the refusal with the tree put back at its HEAD with its edits.
fn carried(
    p: &Pool,
    tree: &Path,
    start: &str,
    holder: &str,
    new: &[&str],
    env: &Env,
) -> Result<String, String> {
    let old = text(&git(tree, &["rev-parse", "HEAD"]).1);
    git(tree, &["add", "-A"]);
    let edited = git(tree, &["diff", "--cached", "--quiet"]).0 == Some(1);
    let index = text(&git(tree, &["write-tree"]).1);
    let msg = format!("468 T201: {holder}'s uncommitted work, carried onto {start}");
    let made = git(
        tree,
        &[
            "-c",
            "user.name=l7r-gate",
            "-c",
            "user.email=l7r-gate@localhost",
            "commit-tree",
            &index,
            "-p",
            &old,
            "-m",
            &msg,
        ],
    );
    let work = text(&made.1);
    if made.0 != Some(0) || work.is_empty() {
        git(tree, &["reset", "-q"]);
        return Err(format!("builder-tree: refused - {}'s uncommitted work could not be kept (git commit-tree failed), so it was not grown to {holder}\n", tree.display()));
    }
    // the work's new files still staged, so the move to the start takes them away with the rest (they are in `work`)
    let back = || {
        git(tree, &["reset", "-q", "--hard", &work]);
        git(tree, &["reset", "-q", &old]);
    };
    git(tree, &["reset", "-q", "--hard", start]);
    let mut said = String::new();
    if edited {
        if let Some(why) = apply_one(tree, &work, false, env) {
            let left = match keep::conflict_kept(tree, &work, env) {
                Ok(left) => left,
                Err(how) => {
                    back();
                    return Err(format!("builder-tree: refused - {}'s uncommitted work ({}) could not be carried onto {} - {}{how}\n", tree.display(), short(&work), short(start), why.trim_end()));
                }
            };
            if !left.is_empty() {
                let _ = writeln!(said, "builder-tree: its uncommitted work ({}) carried onto {} IN CONFLICT - left unmerged for the builder: {} (resolve each, `git add` it)", short(&work), short(start), left.join(" "));
                let later: Vec<String> = new.iter().map(|s| (*s).to_owned()).collect();
                for s in &later {
                    builds_on(p, tree, holder, s, env);
                }
                if !later.is_empty() {
                    said.push_str(&rest::write(tree, &later));
                }
                return Ok(said);
            }
        }
        let _ = writeln!(
            said,
            "builder-tree: its uncommitted work ({}) carried onto {} uncommitted",
            short(&work),
            short(start)
        );
    }
    if new.is_empty() {
        return Ok(said);
    }
    match keep::picked(p, tree, holder, &new.join(","), edited, env) {
        Ok(more) => Ok(format!("{said}{more}")),
        Err(why) => {
            back();
            Err(why)
        }
    }
}

// Why `tree`, held by `was`, cannot grow to `holder` from its unmerged paths as read ([`keep::unmerged_of`]): one held, or a
// read that failed; none where it holds none.
pub(super) fn unmerged_refusal(
    unmerged: Result<Vec<String>, String>,
    tree: &Path,
    was: &str,
    holder: &str,
) -> Option<String> {
    match unmerged {
        Ok(u) if u.is_empty() => None,
        Ok(u) => Some(format!("builder-tree: refused - {} is held by {was} with unmerged paths ({}), so it cannot grow to {holder}: its builder resolves them (`git add` each) or hands in first\n", tree.display(), u.join(" "))),
        Err(why) => Some(format!("builder-tree: refused - {} cannot grow to {holder}:{why}\n", tree.display())),
    }
}

// A commit's first ten characters.
fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// THE GROW'S TAKE LINE (468 T211, the tier review's f260): the `take` line of `tree`'s hold by `holder`, marked `"grown": true`.
// A grow keeps the hold, so the tasks handed in from it before stay handed in: `pool_log::handed` reads past such a line to the
// hold's first take, where a plain take would have dropped their `done` lines - T01 handed in again, and the last hand-in leaving
// it in the rest, the tree never released.
fn grown_take(p: &Pool, env: &Env, tree: &Path, holder: &str) {
    log_line(
        p,
        &serde_json::json!({"utc": env.now, "event": "take", "tree": tree, "detail": holder, "builders": env.builders, "grown": true}),
    );
}
