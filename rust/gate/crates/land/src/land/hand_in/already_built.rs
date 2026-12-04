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
//!
//! TWO CASES A WITHDRAWAL CANNOT CLOSE, closed here as the session closed them by hand (468 T143; on 2026-12-03 464 T178 and 474 T51
//! were ticked by hand with a feature report, and repairs r198 and r199 mooted by hand with `make repair-moot`):
//! - THE FEATURE'S LAST OPEN BOXES (`task_withdraw::last_boxes`), which a withdrawal refuses because the last tick runs the closing
//!   check: in step 2 the feature report written (`make feature-report F= WRITE=1`'s, [`report`]) and each task TICKED as `make tick`
//!   ticks it, its note `already built - <evidence>` - the closing check asked at the last - then committed and swapped as step 3,
//!   its subject `ticked as already built: ...`; a refusal puts the tree back at its HEAD, what it wrote cleaned away.
//! - A LANE REPAIR (the tree briefed with `REPAIR=`, `Found::repair`), which has no tasks.md to withdraw from: answered moot as
//!   `make repair-moot R= REASON="already built - <evidence>"` answers it (the lane's verb, reached through [`Close::moot`]), no
//!   commit and no base asked, then `Found::mooted` frees the tree; the moot's refusal (its change not on main nor staging) is said,
//!   nothing done, the tree still held.
//!
//! A tree's CHANGE (step 1) is a commit since its start that `staging` does not hold: a repair builder whose hand-in stopped on a
//! conflict and took staging's side whole stands at staging's tip, and r198's 11 commits of staging were read as its change.

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::{self, Found};
use l7r_gate_task::builder_tree;
use l7r_gate_task::task_withdraw::{in_own_tree, last_boxes};
use l7r_gate_task::tick;
use l7r_shared::builder_pool::{self, Base};

use super::super::branches::{self, Swap, STAGING};
use super::staged::{self, HAND_IN_TRIES};
use super::{followed, git, git_dir, must, said};

/// What closes the two cases a withdrawal cannot (468 T143, the module's doc): the process's own in [`super::cli`], a test's stand-ins.
pub(in super::super) struct Close<'a> {
    /// A repair answered moot: `(repair, reason)`, `make repair-moot`'s reply.
    pub moot: &'a dyn Fn(&str, &str) -> Reply,
    /// The feature report written into a tree: `(tree, feature)`, its refusal said.
    pub report: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

/// `make feature-report F=<feature> WRITE=1` run in process over `tree` (the tick that closes a feature asks its report.md).
///
/// # Errors
/// The report's refusal, as it said it.
pub(in super::super) fn report(tree: &Path, feature: &str) -> Result<(), String> {
    use l7r_gate_measure::measure::{events, feature_report};
    let args: Vec<String> = [feature, "--write", "--root", &tree.to_string_lossy()]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    let env = l7r_gate_reviews::reviews::ledger_passes::Env::of_process();
    let r = feature_report::cli(&args, &env, Path::new(events::CLONES));
    (r.code == 0).then_some(()).ok_or(r.stderr)
}

/// `make builder-done T= F= ALREADY_BUILT="<evidence>"`: `args` the hand-in's (`<tasks> <feature>`), `base` the knob's reading.
pub(in super::super) fn built(
    args: &[String],
    cwd: &Path,
    evidence: &str,
    base: &Result<Base, String>,
    close: &Close,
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
    closed(&f, knob, evidence, close)
        .unwrap_or_else(|why| said(format!("builder-done: {why}\n"), 1))
}

/// Steps 1 (the tree and the base) to 4.
fn closed(f: &Found, knob: Base, evidence: &str, close: &Close) -> Result<Reply, String> {
    let tree = f.tree();
    let (tasks, feature) = (f.tasks().join(","), f.feature());
    f.sweep();
    if let Some(change) = carried(f, tree)? {
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT closes a task whose tree carries no change, and {} carries a change: {change} - hand the work in instead: make builder-done T={tasks} F={feature} MSG=\"<subject>\"\n", tree.display()), 2));
    }
    let why = format!("already built - {evidence}");
    // 468 T143: a lane repair, answered moot - no tasks.md, no commit, so no base asked
    if let Some(repair) = f.repair() {
        let r = (close.moot)(&repair, &why);
        if r.code != 0 {
            return Ok(said(
                format!(
                    "builder-done: refused - nothing done, {} still held: {}",
                    tree.display(),
                    r.stderr
                ),
                r.code,
            ));
        }
        return Ok(f.mooted(&repair, evidence, &r.stdout));
    }
    let base = followed(f, knob);
    if !staged::onto(f, base) {
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT files the withdrawal onto {STAGING}, and hand-in-base is {} for {} - close it by hand: make builder-tree-release T={tasks} F={feature}, then make task-withdraw F={feature} T={tasks} WHY=\"already built - {evidence}\" and scripts/sync-with-main.sh done in the clone\n", staged::word(f, base), tree.display()), 2));
    }
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let message = git_dir(tree)?.join("already-built-message");
    for _ in 0..=HAND_IN_TRIES {
        let tip = match staged::base(f, tree)? {
            Ok(tip) => tip,
            Err(refusal) => return Ok(refusal),
        };
        must(tree, &["checkout", "-q", "--detach", &tip])?;
        // the task's line is read at staging's tip, so whether it is the feature's last box is asked there (468 T143)
        let last = last_boxes(tree, feature, f.tasks());
        let written = if last {
            ticked(tree, feature, f.tasks(), &why, close)
        } else {
            in_own_tree(tree, feature, f.tasks(), &why)
        };
        if let Err(refusal) = written {
            back(tree, &head)?;
            return Ok(said(refusal, 2));
        }
        super::io(std::fs::write(&message, subject(f.message(), last)))?;
        must(tree, &["add", "-A"])?;
        let committed = must(tree, &["commit", "-q", "-F", &message.to_string_lossy()]);
        if let Err(why) = committed {
            back(tree, &head)?;
            return Err(format!(
                "{why} - nothing committed, the tree back at its HEAD and still held"
            ));
        }
        let sha = must(tree, &["rev-parse", "HEAD"])?;
        staged::between();
        if branches::advance(tree, STAGING, &sha, &tip)? == Swap::Moved {
            let moved = if last {
                format!(
                    ", {STAGING} moved to it; ticked, the feature's last box, its report written"
                )
            } else {
                format!(", {STAGING} moved to it")
            };
            return Ok(f.withdrawn(&sha, evidence, &moved));
        }
    }
    back(tree, &head)?;
    Ok(said(format!("builder-done: STOPPED - nothing done: the swap of {STAGING} was lost {} times running; the tree is back at its HEAD and still held - run it again\n", HAND_IN_TRIES + 1), 1))
}

/// The commit's message: the withdrawal's, or for the feature's last boxes (`last`) the tick's subject in its place.
fn subject(message: String, last: bool) -> String {
    if last {
        message.replacen("withdrawn as already built:", "ticked as already built:", 1)
    } else {
        message
    }
}

/// THE FEATURE'S LAST BOXES TICKED (468 T143): its report written into `tree`, then each of `tasks` ticked as `make tick` ticks it
/// with the note `why`, the closing check asked at the last; the first refusal said.
fn ticked(
    tree: &Path,
    feature: &str,
    tasks: &[String],
    why: &str,
    close: &Close,
) -> Result<String, String> {
    (close.report)(tree, feature).map_err(|e| {
        format!(
            "builder-done: refused - nothing done: the feature report could not be written: {e}"
        )
    })?;
    let root = tick::repo_root(tree);
    let dir = tick::spec_dir(&root, feature).ok_or_else(|| {
        format!(
            "builder-done: refused - nothing done: no single specs/{feature}* directory under {}\n",
            root.display()
        )
    })?;
    let env = |k: &str| std::env::var(k).ok();
    let mut out = String::new();
    for task in tasks {
        let mut ask = tick::Ask::with_env(&root, &dir, task, why, &env);
        ask.tree = tree.to_path_buf();
        let r = tick::tick(&ask, false, false);
        if r.code != 0 {
            return Err(format!("builder-done: refused - nothing done: {task} is the feature's last open box, and its tick refused:\n{}{}", r.stdout, r.stderr));
        }
        out.push_str(&r.stdout);
    }
    Ok(out)
}

/// The tree put back at `head`: what a refused step wrote, tracked or not, dropped (the tree carried no change when it began).
fn back(tree: &Path, head: &str) -> Result<(), String> {
    must(tree, &["checkout", "-q", "-f", "--detach", head])?;
    must(tree, &["clean", "-q", "-f", "-d"])?;
    Ok(())
}

/// The change `tree` carries, said, or none: the paths `git status` names, or the commits since the start the registry records
/// that `staging` does not hold (468 T143: a tree a stopped hand-in left at staging's tip carries none of its own).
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
        &[
            "rev-list",
            "--count",
            "HEAD",
            "--not",
            &at.base,
            "--ignore-missing",
            STAGING,
        ],
    )?;
    let n = count.trim();
    Ok((rc == 0 && n != "0").then(|| format!("{n} commit(s) since its start {}", at.base)))
}
