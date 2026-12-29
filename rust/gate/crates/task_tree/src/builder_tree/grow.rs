// A repair's hold grown. A later red ejection of the correctness tier joins the open repair (the lane's `snapshot/red.rs`), so the
// repair's tasks and ejected changes can grow while the tree its builder was briefed into stays held for the tasks it named then. The
// lane's runner restarts that builder on the whole repair, and its take (`at=staging keep=pick:<every change>`) finds the tree held by a
// part of its bundle, which a brief refuses, since a bundle is one hold.
//
// Such a take grows the hold instead ([`wanted`], [`grow`]). The tree's uncommitted edits - the earlier run's work, the changes its
// handout applied among them - are kept as a commit object no ref names, the tree is brought to the start the take names (`staging`'s
// tip, which holds every joined change reverted), those edits are applied back uncommitted, and each change the tree does not yet build
// on is applied after them as a handout's are (`keep.rs`'s pick). The registry's hold is extended to every task, a `take` line logged
// for it and each change it builds on logged again under it, so the hand-in's reading of the hold finds them.
//
// Why the move to the start, not a pick onto the tree as it stands: a joined change can stand committed in the tree's HEAD, which was
// handed out before its revert. A pick there would apply nothing, and the hand-in, which carries the tree's own delta onto `staging`,
// would leave the change reverted.
//
// A conflict is kept for the builder as a handout's is; an apply that cannot end so puts the tree back as it stood, its HEAD and edits,
// and refuses, the hold not grown. A tree holding an unmerged path is refused, its edits untouched: what is being resolved there is its
// builder's to finish.
//
// A repair taken up in its task's tree, by the builder at work there or after that builder ended, goes the same way, its hold already whole
// (`rehand.rs`'s `taken_up`): the work and the ejected change must stand in one tree at the start, and none of it is lost.
//
// The work is kept under a ref of the tree from before it is moved until the carry has ended, so a run cut short loses none of it: the
// next take starts over from there (`cut.rs`).
//
// The task branch stays where it stood: the tree is detached before it is moved, since a move on the branch would take it onto
// `staging`'s tip, and the hand-in would read that commit as the task's own done commit and refuse. Once the grow holds, the branch is
// dropped if it still stands at the hold's recorded base (`task_branch::dropped`); where the grow is refused the tree stands on it again.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_text::builder_pool::{self, Tree};

use super::keep::{self, PICK};
use super::{
    base, git, handed_out_at, holds, lock, log_line, refused, rehand, save, text, Env, Pool,
};
use crate::dones::{apply_one, builds_on, built_on, rest};
use crate::reply;
use crate::run_held;
use cut::Before;

pub(super) mod cut;

// The tree of `trees` a take of `tasks` of `feature` with `keep` grows: one held by some of the tasks but not all, where the take
// applies a repair's ejected changes (`keep=pick:...`); none otherwise, the take then going on as any other.
fn wanted(trees: &[Tree], tasks: &[String], feature: &str, keep: Option<&str>) -> Option<usize> {
    keep?.strip_prefix(PICK)?.strip_prefix(':')?;
    trees
        .iter()
        .position(|t| holds(t, tasks, feature) && !tasks.iter().all(|x| t.tasks.contains(x)))
}

// The tree of `trees` a take of `tasks` of `feature` at `at` with `keep` keeps and carries on ([`grow`]): one it grows ([`wanted`]), or
// the one its task's repair is taken up in (`rehand.rs`'s `taken_up`).
pub(super) fn kept(
    p: &Pool,
    trees: &[Tree],
    (tasks, feature): (&[String], &str),
    (at, keep): (Option<&str>, Option<&str>),
    env: &Env,
) -> Option<usize> {
    let own = |t: &Tree| holds(t, tasks, feature) && rehand::taken_up(p, t, (at, keep), env);
    wanted(trees, tasks, feature, keep).or_else(|| trees.iter().position(own))
}

// PROCESS: REPAIR_TREE_AT_ITS_REF.grown_for_joined_change
// The growth (the module's doc) of tree `i` of `trees` for `tasks` of `feature`, its start `start` and the take's `keep`: the tree's
// path, or the refusal with the tree as it stood.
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
    let resumed = match cut::resumed(&trees[i]) {
        Ok(resumed) => resumed,
        Err(why) => return refused(why),
    };
    let unmerged = keep::unmerged_of(crate::git_out(
        &tree,
        &["diff", "--name-only", "--diff-filter=U"],
    ));
    if let Some(why) = unmerged_refusal(unmerged, &tree, &was, &holder) {
        return refused(why);
    }
    let (stood, again) = resumed.unwrap_or_else(|| {
        let built_on = built_on(p, &tree, &was);
        (
            Before {
                built_on,
                branch: None,
            },
            String::new(),
        )
    });
    let before = stood.built_on;
    let shas = keep.strip_prefix(PICK).unwrap_or_default();
    let new: Vec<&str> = shas
        .trim_start_matches(':')
        .split(',')
        .filter(|s| !s.is_empty() && (!before.iter().any(|b| b == s) || committed(&tree, s)))
        .collect();
    // the hold's take line first, so the hold's reading (since its last take) finds what it builds on under its new holder; marked
    // `grown`, so the hand-in's reading of what was handed in reads past it
    grown_take(p, env, &tree, &holder);
    for sha in &before {
        builds_on(p, &tree, &holder, sha, env);
    }
    // off its task branch before the move to the start, which would take the branch with it onto `staging`'s tip
    let stood = Before {
        branch: super::task_branch::detached(&tree).or(stood.branch),
        built_on: before.clone(),
    };
    let said = match carried(p, (&trees[i], &stood), start, &holder, &new, env) {
        Ok(said) => {
            super::task_branch::dropped(
                (&p.common, &p.clone),
                &tree,
                (&trees[i].tasks, feature),
                stood.branch,
            );
            cut::ended(&tree);
            said
        }
        Err(why) => {
            if let Some(branch) = &stood.branch {
                git(&tree, &["symbolic-ref", "HEAD", branch]);
            }
            grown_take(p, env, &tree, &was);
            for sha in &before {
                builds_on(p, &tree, &was, sha, env);
            }
            return refused(why);
        }
    };
    let began = builder_pool::started(&p.common, &tree);
    let turn = lock(&p.common, env.lock_tries);
    let mut current = builder_pool::read_all(&p.common);
    for t in current.iter_mut().filter(|t| t.tree == tree) {
        t.tasks.clone_from(&grown.tasks);
    }
    let how = if was == holder {
        let by = if run_held::works_here(&p.common, &env.proc, &tree) {
            "by the builder at work there (S1887)"
        } else {
            "where its ended builder left it (S1895)"
        };
        format!("kept for {holder}, its repair taken up {by}")
    } else {
        format!("grown from {was} to {holder} (468 T201: a later ejection joined its repair)")
    };
    let mut notes = format!(
        "builder-tree: {} {how}, its edits carried onto {}\n{again}{said}",
        tree.display(),
        short(start)
    );
    notes.push_str(&save(p, &current));
    drop(turn);
    // a plain handout's tree is the repair's from here, its next brief handing it back as it stands
    if rehand::plain(p, &tree) {
        base::unbase(p, feature, tasks);
        notes.push_str(&base::record(p, env, &tree, "origin", start));
        handed_out_at(&tree, start);
    } else if let Some(at) = began {
        // the write above dropped the start with the hold's old tasks: recorded again where the tree now stands, or the grown hold's
        // task branch, made there, reads as a done commit that waits on its carry (S1772)
        notes.push_str(&base::record(p, env, &tree, &at.start, start));
    }
    notes.push_str(&crate::go::go(&p.common, tasks, feature));
    reply(format!("{}\n", tree.display()), notes, 0)
}

// Whether `tree`'s HEAD holds the change `sha` committed and not reverted since. A change the tree builds on is in its edits, unless a
// stopped hand-in has moved its HEAD to a `staging` that held it still: the edits then lack it, and it is applied again at the start,
// which holds it reverted. A revert is a later commit whose message names the change and says so, the lane's and git's own alike.
fn committed(tree: &Path, sha: &str) -> bool {
    let since = format!("{sha}..HEAD");
    git(tree, &["merge-base", "--is-ancestor", sha, "HEAD"]).0 == Some(0)
        && !text(&git(tree, &["log", "--format=%B%x00", &since]).1)
            .split('\0')
            .any(|m| m.contains(short(sha)) && m.to_lowercase().contains("revert"))
}

// `tree`'s uncommitted edits carried onto `start` and each of `new` applied after them, for `holder` (the module's doc): what was said,
// or the refusal with the tree put back at its HEAD with its edits.
fn carried(
    p: &Pool,
    (held, stood): (&Tree, &Before),
    start: &str,
    holder: &str,
    new: &[&str],
    env: &Env,
) -> Result<String, String> {
    let tree = &held.tree;
    let msg = format!("468 T201: {holder}'s uncommitted work, carried onto {start}");
    let Some(cut::Kept { work, old, edited }) = cut::begun(held, stood, &msg) else {
        return Err(format!("builder-tree: refused - {}'s uncommitted work could not be kept (git commit-tree failed), so it was not grown to {holder}\n", tree.display()));
    };
    // where the tree could not be put back, the ref stands and the next take puts it back
    let back = || {
        if cut::put_back(tree, &work, &old).is_ok() {
            cut::ended(tree);
        }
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

// Why `tree`, held by `was`, cannot grow to `holder` from its unmerged paths as read ([`keep::unmerged_of`]): one held, or a read that
// failed; none where it holds none.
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

fn short(sha: &str) -> &str {
    sha.get(..10).unwrap_or(sha)
}

// The grow's `take` line of `tree`'s hold by `holder`, marked `"grown": true`. A grow keeps the hold, so the tasks handed in from it
// before stay handed in: the hand-in's reading of the pool's log (`pool_log::handed`) goes past such a line to the hold's first take.
// A plain take there would drop their `done` lines, so they would be handed in again and the tree never released.
fn grown_take(p: &Pool, env: &Env, tree: &Path, holder: &str) {
    log_line(
        p,
        &serde_json::json!({"utc": env.now, "event": "take", "tree": tree, "detail": holder, "builders": env.builders, "lights": env.lights, "grown": true}),
    );
}
