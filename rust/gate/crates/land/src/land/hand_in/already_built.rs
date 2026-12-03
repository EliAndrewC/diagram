//! A TASK ITS BUILDER FOUND ALREADY BUILT (468 T104; the GM 2026-12-03 asked it prioritized): `make builder-done T= F=
//! ALREADY_BUILT="<commit or evidence>"`, from the builder's own tree, closes the task as the session did by hand with three
//! commands - `make builder-tree-release`, `make task-withdraw` (refused while the tree was held, 451 T366) and `make file-staged`.
//! On 2026-12-03 3 of the first 9 verification tasks (474 T20, 475 T07, 475 T08), and 7+ handouts on 12-02, ended that way.
//!
//! 1. REFUSED, NOTHING DONE: no evidence; a tree that carries any change - a path `git status` names, or a commit since the start
//!    the registry records for it (a carry by hand) - since that is work to hand in, not a withdrawal; a hand-in base off `staging`
//!    (the knob `hand-in-base` at `origin` or `clone`, or a build half, which stays off `staging`), naming the three commands by
//!    hand: a DECISION - the case the task names is the staged setting's, and the others hand in to a lane this does not feed.
//! 2. The tree detached at `staging`'s tip (the task's line is read there: a brief reads it from `staging` while the tree stands
//!    at `develop`, 464 T144) and the withdrawal written as `make task-withdraw` writes it, WHY `already built - <evidence>`, every
//!    refusal of its standing but the hold and the start that are this tree's own (`task_withdraw::in_own_tree`); a refusal puts
//!    the tree back at its HEAD.
//! 3. Committed there - its subject `withdrawn as already built: <feature> <tasks> (<evidence>)`, never the `<feature> T<n>:` head
//!    a task's own code carries - and `staging` moved to it by the swap (`branches::advance`), as a hand-in's commit moves it; a
//!    lost swap writes the withdrawal again on the tip that stands, at most [`HAND_IN_TRIES`] times, then stops with nothing done.
//!    No first pass: a withdrawal changes only the feature's tasks.md and plan.md, as `make file-staged`'s filings do.
//! 4. `Found::withdrawn`: a `withdrawn` line on the pool's log and NO done ref (the lane has nothing of it to land), the tree
//!    released, its starts ended, ONE line printed.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::{self, Found};
use l7r_gate_task::builder_tree;
use l7r_gate_task::task_withdraw::in_own_tree;
use l7r_shared::builder_pool::{self, Base};

use super::super::branches::{self, Swap, STAGING};
use super::staged::{self, HAND_IN_TRIES};
use super::{followed, git, git_dir, must, said};

/// `make builder-done T= F= ALREADY_BUILT="<evidence>"`: `args` the hand-in's (`<tasks> <feature>`), `base` the knob's reading.
pub(in super::super) fn built(
    args: &[String],
    cwd: &Path,
    evidence: &str,
    base: &Result<Base, String>,
) -> Reply {
    let evidence = evidence.trim();
    if evidence.is_empty() {
        return said("builder-done: refused - nothing done: ALREADY_BUILT names the commit or the evidence that the task is built: make builder-done T=<task> F=<feature> ALREADY_BUILT=\"<commit, or where it is built>\"\n".to_owned(), 2);
    }
    let knob = match base {
        Ok(b) => *b,
        Err(why) => return said(format!("hand-in: refused - nothing done: {why}\n"), 2),
    };
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let (tasks, feature) = (
        builder_tree::task_list(arg(0)),
        builder_tree::feature_key(arg(1)),
    );
    let subject = format!(
        "withdrawn as already built: {feature} {} ({evidence})",
        tasks.join(" ")
    );
    let f = match builder_done::found(args, cwd, &subject, "") {
        Ok(f) => f,
        Err(refusal) => return refusal,
    };
    closed(&f, knob, evidence).unwrap_or_else(|why| said(format!("builder-done: {why}\n"), 1))
}

/// Steps 1 (the tree and the base) to 4.
fn closed(f: &Found, knob: Base, evidence: &str) -> Result<Reply, String> {
    let tree = f.tree();
    let (tasks, feature) = (f.tasks().join(","), f.feature());
    f.sweep();
    if let Some(change) = carried(f, tree)? {
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT closes a task whose tree carries no change, and {} carries a change: {change} - hand the work in instead: make builder-done T={tasks} F={feature} MSG=\"<subject>\"\n", tree.display()), 2));
    }
    let base = followed(f, knob);
    if !staged::onto(f, base) {
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT files the withdrawal onto {STAGING}, and hand-in-base is {} for {} - close it by hand: make builder-tree-release T={tasks} F={feature}, then make task-withdraw F={feature} T={tasks} WHY=\"already built - {evidence}\" and scripts/sync-with-main.sh done in the clone\n", staged::word(f, base), tree.display()), 2));
    }
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let why = format!("already built - {evidence}");
    let message = git_dir(tree)?.join("already-built-message");
    super::io(std::fs::write(&message, f.message()))?;
    for _ in 0..=HAND_IN_TRIES {
        let tip = match staged::base(f, tree)? {
            Ok(tip) => tip,
            Err(refusal) => return Ok(refusal),
        };
        must(tree, &["checkout", "-q", "--detach", &tip])?;
        if let Err(refusal) = in_own_tree(tree, feature, f.tasks(), &why) {
            must(tree, &["checkout", "-q", "-f", "--detach", &head])?;
            return Ok(said(refusal, 2));
        }
        must(tree, &["add", "-A"])?;
        let committed = must(tree, &["commit", "-q", "-F", &message.to_string_lossy()]);
        if let Err(why) = committed {
            must(tree, &["checkout", "-q", "-f", "--detach", &head])?;
            return Err(format!(
                "{why} - nothing committed, the tree back at its HEAD and still held"
            ));
        }
        let sha = must(tree, &["rev-parse", "HEAD"])?;
        staged::between();
        if branches::advance(tree, STAGING, &sha, &tip)? == Swap::Moved {
            return Ok(f.withdrawn(&sha, evidence, &format!(", {STAGING} moved to it")));
        }
    }
    must(tree, &["checkout", "-q", "-f", "--detach", &head])?;
    Ok(said(format!("builder-done: STOPPED - nothing done: the swap of {STAGING} was lost {} times running; the tree is back at its HEAD and still held - run it again\n", HAND_IN_TRIES + 1), 1))
}

/// The change `tree` carries, said, or none: the paths `git status` names, or the commits since the start the registry records.
fn carried(f: &Found, tree: &Path) -> Result<Option<String>, String> {
    let (_, status) = git(tree, &["status", "--porcelain", "-uall"])?;
    let paths: Vec<&str> = status.lines().filter_map(|l| l.get(3..)).collect();
    if !paths.is_empty() {
        return Ok(Some(paths.join(", ")));
    }
    let Some(at) = builder_pool::started(f.common(), tree) else {
        return Ok(None);
    };
    let (rc, count) = git(
        tree,
        &["rev-list", "--count", &format!("{}..HEAD", at.base)],
    )?;
    let n = count.trim();
    Ok((rc == 0 && n != "0").then(|| format!("{n} commit(s) since its start {}", at.base)))
}
