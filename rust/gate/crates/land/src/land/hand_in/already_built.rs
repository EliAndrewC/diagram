// A TASK ITS BUILDER FOUND ALREADY BUILT (468 T104; the GM 2026-12-03 asked it prioritized): `make builder-done T= F=
// ALREADY_BUILT="<commit or evidence>"`, from the builder's own tree, closes the task as the session did by hand with three
// commands - `make builder-tree-release`, `make task-withdraw` (refused while the tree was held, 451 T366) and `make file-staged`.
// On 2026-12-03 3 of the first 9 verification tasks (474 T20, 475 T07, 475 T08), and 7+ handouts on 12-02, ended that way.
//
// 1. REFUSED, NOTHING DONE: no evidence; a tree that carries any change - a path `git status` names, or a commit since the start
//    the registry records for it (a carry by hand) - since that is work to hand in, not a withdrawal; a hand-in base off `staging`
//    (the knob `hand-in-base` at `origin` or `clone`, or a build half, which stays off `staging`), naming the three commands by
//    hand: a DECISION - the case the task names is the staged setting's, and the others hand in to a lane this does not feed.
// 2. The tree detached at `staging`'s tip (the task's line is read there: a brief reads it from `staging` while the tree stands
//    at `develop`, 464 T144) and the withdrawal written as `make task-withdraw` writes it, WHY `already built - <evidence>`, every
//    refusal of its standing but the hold and the start that are this tree's own (`task_withdraw::in_own_tree`); a refusal puts
//    the tree back at its HEAD.
// 3. Committed there - its subject `withdrawn as already built: <feature> <tasks> (<evidence>)`, never the `<feature> T<n>:` head
//    a task's own code carries - and `staging` moved to it by the swap (`branches::advance`), as a hand-in's commit moves it; a
//    lost swap writes the withdrawal again on the tip that stands, at most [`HAND_IN_TRIES`] times, then stops with nothing done.
//    No first pass: a withdrawal changes only the feature's tasks.md and plan.md, as `make file-staged`'s filings do.
// 4. `Found::withdrawn`: a `withdrawn` line on the pool's log and NO done ref (the lane has nothing of it to land), the tree
//    released, its starts ended, ONE line printed.
//
// TWO CASES A WITHDRAWAL CANNOT CLOSE, closed here as the session closed them by hand (468 T143; on 2026-12-03 464 T178 and 474 T51
// were ticked by hand with a feature report, and repairs r198 and r199 mooted by hand with `make repair-moot`):
// - THE FEATURE'S LAST OPEN BOXES (`task_withdraw::last_boxes`), which a withdrawal refuses because the last tick runs the closing
//   check: in step 2 the feature report written (`make feature-report F= WRITE=1`'s, [`report`]) and each task TICKED as `make tick`
//   ticks it, its note `already built - <evidence>` - the closing check asked at the last - then committed and swapped as step 3,
//   its subject `ticked as already built: ...`; a refusal puts the tree back at its HEAD, what it wrote cleaned away.
// - A LANE REPAIR (the tree briefed with `REPAIR=`, `Found::repair`), which has no tasks.md to withdraw from: answered moot as
//   `make repair-moot R= REASON="already built - <evidence>"` answers it (the lane's verb, reached through [`Close::moot`]), no
//   commit and no base asked, then `Found::mooted` frees the tree; the moot's refusal (its change not on main nor staging) is said,
//   nothing done, the tree still held. Its tasks are then ticked onto `staging` where every change of the moot is on origin/main
//   (468 T169, [`moot::moot_ticked`]).
//
// A tree's CHANGE (step 1) is a commit since its start that `staging` does not hold: a repair builder whose hand-in stopped on a
// conflict and took staging's side whole stands at staging's tip, and r198's 11 commits of staging were read as its change.

use std::path::Path;

use l7r_base::builder_pool::{self, Base};
use l7r_gate_core::Reply;
use l7r_gate_task::builder_done::{self, Found};
use l7r_gate_task::builder_tree;
use l7r_gate_task::task_withdraw::{in_own_tree, last_boxes};
use l7r_gate_task::tick;

use super::super::branches::{self, Swap, STAGING};
use super::staged::{self, HAND_IN_TRIES};
use super::{followed, git, git_dir, must, said};

mod moot;
use moot::moot_ticked;

// What closes the two cases a withdrawal cannot (468 T143, the module's doc): the process's own in [`super::cli`], a test's stand-ins.
pub(in super::super) struct Close<'a> {
    // A repair answered moot: `(repair, reason)`, `make repair-moot`'s reply.
    pub moot: &'a dyn Fn(&str, &str) -> Reply,
    // The feature report written into a tree: `(tree, feature)`, its refusal said.
    pub report: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

// `make feature-report F=<feature> WRITE=1` run in process over `tree` (468 T148 moved it to [`crate::land::closing_report`], which
// the landing shares).
pub(in super::super) use crate::land::closing_report::write as report;

// `make builder-done T= F= ALREADY_BUILT="<evidence>"`: `args` the hand-in's (`<tasks> <feature>`), `base` the knob's reading.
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

// Steps 1 (the tree and the base) to 4.
fn closed(f: &Found, knob: Base, evidence: &str, close: &Close) -> Result<Reply, String> {
    let tree = f.tree();
    let (tasks, feature) = (f.tasks().join(","), f.feature());
    f.sweep();
    if let Some((change, filed)) = carried(f, tree)? {
        // 477 T20: a filing alone (`make task-add`'s spec files) is no work to hand in - 476 T56's builder, its repair found already
        // built, listed its finding in its report's CANDIDATES for the session to file, the route named here
        let t = tree.display();
        let route = if filed {
            format!(" - a filing alone is not handed in here: put it back (`DISCARD_OK=\"a filing put back for the session\" git -C {t} checkout -- specs/ && git -C {t} clean -fdq -- specs/`, the escape the discard guard asks of a checkout over a changed file), list the task in your report's CANDIDATES as NOT filed for the session to file, and run this again; work of your own,")
        } else {
            String::new()
        };
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT closes a task whose tree carries no change, and {t} carries a change: {change}{route} - hand the work in instead: make builder-done T={tasks} F={feature} MSG=\"<subject>\"\n"), 2));
    }
    let why = format!("already built - {evidence}");
    // 468 T143: a lane repair, answered moot - no tasks.md, so no base asked of the moot itself; 468 T169: its tasks then ticked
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
        return moot_ticked(f, knob, &repair, &why, close).map(|t| {
            let mut out = f.mooted(
                &repair,
                evidence,
                &format!("{}{}", r.stdout.trim_end(), t.said),
                &t.owed,
            );
            out.stderr.insert_str(0, &t.refusal);
            out
        });
    }
    let base = followed(f, knob);
    if !staged::onto(f, base) {
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT files the withdrawal onto {STAGING}, and hand-in-base is {} for {} - close it by hand: make builder-tree-release T={tasks} F={feature}, then make task-withdraw F={feature} T={tasks} WHY=\"already built - {evidence}\" and scripts/sync-with-main.sh done in the clone\n", staged::word(f, base), tree.display()), 2));
    }
    let write = |tree: &Path| {
        // the task's line is read at staging's tip, so whether it is the feature's last box is asked there (468 T143)
        let last = last_boxes(tree, feature, f.tasks());
        if last {
            ticked(tree, feature, f.tasks(), &why, close, true)?;
        } else {
            in_own_tree(tree, feature, f.tasks(), &why)?;
        }
        let moved = if last {
            format!(", {STAGING} moved to it; ticked, the feature's last box, its report written")
        } else {
            format!(", {STAGING} moved to it")
        };
        Ok(Some((subject(f.message(), last), moved)))
    };
    Ok(match onto_staging(f, &write)? {
        Onto::Moved(sha, moved) => f.withdrawn(&sha, evidence, &moved),
        Onto::Refused(refusal) => said(refusal, 2),
        // a withdrawal always has its box to write, so `Nothing` never comes here: it reads as the lost swap it cannot be
        Onto::Lost | Onto::Nothing => lost(),
        Onto::Base(refusal) => refusal,
    })
}

// What [`onto_staging`] came to.
enum Onto {
    // Committed as the sha and `staging` moved to it, with what the reply says of it.
    Moved(String, String),
    // The write refused, the tree back at its HEAD.
    Refused(String),
    // Nothing to write at the tip that stands (468 T169: every task already ticked), the tree back at its HEAD.
    Nothing,
    // The swap lost every time, the tree back at its HEAD.
    Lost,
    // `staging`'s tip could not be read: its refusal.
    Base(Reply),
}

// A STOPPED SWAP's reply: nothing done, the tree held.
fn lost() -> Reply {
    said(format!("builder-done: STOPPED - nothing done: the swap of {STAGING} was lost {} times running; the tree is back at its HEAD and still held - run it again\n", HAND_IN_TRIES + 1), 1)
}

// What [`onto_staging`] asks at the tip: the commit's message and what the reply says of the move, none where nothing is to be
// written, or the refusal.
type Write<'a> = dyn Fn(&Path) -> Result<Option<(String, String)>, String> + 'a;

// STEPS 2 AND 3 (the module's doc): the tree of `f` detached at `staging`'s tip, `write` asked there (the commit's message and what
// the reply says of the move, or none where it has nothing to write), committed and `staging` swapped to it; a lost swap writes
// again on the tip that stands, at most [`HAND_IN_TRIES`] times. Anything but a move puts the tree back at its HEAD.
fn onto_staging(f: &Found, write: &Write) -> Result<Onto, String> {
    let tree = f.tree();
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let file = git_dir(tree)?.join("already-built-message");
    for _ in 0..=HAND_IN_TRIES {
        let tip = match staged::base(f, tree)? {
            Ok(tip) => tip,
            Err(refusal) => return Ok(Onto::Base(refusal)),
        };
        must(tree, &["checkout", "-q", "--detach", &tip])?;
        let (message, moved) = match write(tree) {
            Ok(Some(w)) => w,
            Ok(None) => {
                back(tree, &head)?;
                return Ok(Onto::Nothing);
            }
            Err(refusal) => {
                back(tree, &head)?;
                return Ok(Onto::Refused(refusal));
            }
        };
        super::io(std::fs::write(&file, message))?;
        must(tree, &["add", "-A"])?;
        let committed = must(tree, &["commit", "-q", "-F", &file.to_string_lossy()]);
        if let Err(why) = committed {
            back(tree, &head)?;
            return Err(format!(
                "{why} - nothing committed, the tree back at its HEAD and still held"
            ));
        }
        let sha = must(tree, &["rev-parse", "HEAD"])?;
        staged::between();
        match branches::advance(tree, STAGING, &sha, &tip) {
            Ok(Swap::Moved) => return Ok(Onto::Moved(sha, moved)),
            Ok(Swap::Lost(_)) => {}
            // a lock held past the wait (494 T53)
            Err(why) => {
                back(tree, &head)?;
                return Err(format!(
                    "{why}\nnothing committed, the tree back at its HEAD and still held; run it again"
                ));
            }
        }
    }
    back(tree, &head)?;
    Ok(Onto::Lost)
}

// The commit's message: the withdrawal's, or for the feature's last boxes (`last`) the tick's subject in its place.
fn subject(message: String, last: bool) -> String {
    if last {
        message.replacen("withdrawn as already built:", "ticked as already built:", 1)
    } else {
        message
    }
}

// THE FEATURE'S LAST BOXES TICKED (468 T143): where they are its `last` boxes, its report written into `tree`; then each of `tasks`
// ticked as `make tick` ticks it with the note `why`, the closing check asked at the last; the first refusal said.
fn ticked(
    tree: &Path,
    feature: &str,
    tasks: &[String],
    why: &str,
    close: &Close,
    last: bool,
) -> Result<String, String> {
    if last {
        (close.report)(tree, feature).map_err(|e| {
            format!(
                "builder-done: refused - nothing done: the feature report could not be written: {e}"
            )
        })?;
    }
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
            let place = if last {
                "the feature's last open box"
            } else {
                "a moot repair's task"
            };
            return Err(format!("builder-done: refused - nothing done: {task} is {place}, and its tick refused:\n{}{}", r.stdout, r.stderr));
        }
        out.push_str(&r.stdout);
    }
    Ok(out)
}

// The tree put back at `head`: what a refused step wrote, tracked or not, dropped (the tree carried no change when it began).
fn back(tree: &Path, head: &str) -> Result<(), String> {
    must(tree, &["checkout", "-q", "-f", "--detach", head])?;
    must(tree, &["clean", "-q", "-f", "-d"])?;
    Ok(())
}

// The change `tree` carries, said, and whether it is a filing alone (every path under `specs/`, 477 T20), or none: the paths
// `git status` names, or the commits since the start the registry records that `staging` does not hold (468 T143: a tree a stopped
// hand-in left at staging's tip carries none of its own).
fn carried(f: &Found, tree: &Path) -> Result<Option<(String, bool)>, String> {
    let (_, status) = git(tree, &["status", "--porcelain", "-uall"])?;
    let paths: Vec<&str> = status.lines().filter_map(|l| l.get(3..)).collect();
    if !paths.is_empty() {
        let filed = paths.iter().all(|p| p.starts_with("specs/"));
        return Ok(Some((paths.join(", "), filed)));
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
    Ok(
        (rc == 0 && n != "0")
            .then(|| (format!("{n} commit(s) since its start {}", at.base), false)),
    )
}
