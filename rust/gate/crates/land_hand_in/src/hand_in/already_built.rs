// A task its builder found already built: `make builder-done T= F= ALREADY_BUILT="<commit or evidence>"`, from the builder's own
// tree, closes the task in one command. Without it the session would release the tree, withdraw the task (refused while the tree is
// held) and file the withdrawal onto `staging` by hand.
//
// 1. Refused, nothing done: no evidence; a tree that carries any change of its own, since that is work to hand in and not a
//    withdrawal ([`carried`]); a hand-in base off `staging` (the knob `hand-in-base` at `origin` or `clone`), the
//    commands to run by hand named. That last one is a decision: at the other settings a hand-in goes to a lane this does not feed.
// 2. The tree is detached at `staging`'s tip, where the task's line is read, and the withdrawal written as `make task-withdraw`
//    writes it, its reason `already built - <evidence>`. Every refusal of a withdrawal stands but the hold and the start that are
//    this tree's own, and a commit of the task's own that `staging` holds, which the box names (`task_withdraw::in_own_tree`). A
//    refusal puts the tree back at its HEAD.
// 3. It is committed there and `staging` moved to it by the swap (`branches::advance`), as a hand-in's commit moves it. Its subject
//    is `withdrawn as already built: <feature> <tasks> (<evidence>)`, never the `<feature> T<n>:` head a task's own code carries. A
//    lost swap writes the withdrawal again on the tip that stands, at most [`HAND_IN_TRIES`] times, then stops with nothing done.
//    No first pass is asked: a withdrawal changes only the feature's tasks.md and plan.md.
// 4. `Found::withdrawn`: a `withdrawn` line on the pool's log and no done ref, since the lane has nothing of it to land; the tree
//    released, its starts ended, one line printed.
//
// Four cases a withdrawal cannot close are closed here:
// - A task whose box `staging` holds ticked already, by another hand-in that built it inside its own task (`Built here:`, `ALSO=`)
//   while this builder was at work. Nothing is owed of its box, so nothing is written for it, and where every task is so nothing is
//   committed and the tree is freed all the same (`Found::stood`). Refused, it would leave the tree held by a builder with no way to end.
// - The feature's last open boxes (`task_withdraw::last_boxes`), which a withdrawal refuses because the last tick runs the closing
//   check. In step 2 the feature report is written where none stands ([`closing_report::written`]) and each task ticked as `make tick` ticks it, its note `already
//   built - <evidence>`, then committed and swapped as in step 3 with the subject `ticked as already built: ...`.
// - A task whose own commit `staging` holds and whose plan section is filled in or reviewed (`task_withdraw::built`): each is
//   ticked as above with no report, so its section stays and the plan gate is asked of it. The gate asks it here because the
//   promotion's gate would ask it all the same and stop the batch; `PLAN_REVIEW_OK` is its recorded escape.
// - A lane repair (the tree briefed with `REPAIR=`, `Found::repair`), which has no tasks.md to withdraw from. It is answered moot
//   as `make repair-moot` answers it (the lane's verb, reached through [`Close::moot`]), and `Found::mooted` frees the tree. A
//   refused moot (its change on neither main nor staging, say) is said, nothing done, the tree still held. Its tasks are then
//   ticked onto `staging` where every change of the moot is on origin/main ([`moot::moot_ticked`]).

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_task_add::task_add::lookups;
use l7r_gate_task_add::task_withdraw::{self, already_ticked, in_own_tree, last_boxes, Built};
use l7r_gate_task_brief::builder_done::{self, Found, Words};
use l7r_gate_task_tick::tick;
use l7r_gate_task_tree::builder_tree::{self, every_path};
use l7r_text::builder_pool::{self, Base};

use super::super::branches::{self, Swap, STAGING};
use super::super::closing_report;
use super::staged::{self, HAND_IN_TRIES};
use super::unclosed::{self, Unclosed};
use super::{followed, git, git_dir, must, said, staging};

mod moot;
use moot::moot_ticked;

// What closes the two cases a withdrawal cannot (the module's doc): the process's own in [`super::cli_held`], a test's stand-ins.
pub(in super::super) struct Close<'a> {
    // A repair answered moot: `(repair, reason)`, `make repair-moot`'s reply.
    pub moot: &'a dyn Fn(&str, &str) -> Reply,
    // The feature report written into a tree: `(tree, feature)`, its refusal said.
    pub report: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

// `make builder-done T= F= ALREADY_BUILT="<evidence>"`: `args` the hand-in's (`<tasks> <feature>`), `base` the knob's reading, `model` the
// session's, which the commit names.
pub fn built(
    args: &[String],
    cwd: &Path,
    (evidence, model): (&str, &str),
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
    let words = Words {
        msg: &subject,
        guard: "",
        model,
    };
    let f = match builder_done::found(args, cwd, words) {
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
        // a filing alone (`make task-add`'s spec files) is no work to hand in, so its builder is told to put it back and leave the
        // filing to the session through its report
        let t = tree.display();
        let route = if filed {
            format!(" - a filing alone is not handed in here: put it back (`DISCARD_OK=\"a filing put back for the session\" git -C {t} checkout -- specs/ && git -C {t} clean -fdq -- specs/`, the escape the discard guard asks of a checkout over a changed file), list the task in your report's CANDIDATES as NOT filed for the session to file, and run this again; work of your own,")
        } else {
            String::new()
        };
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT closes a task whose tree carries no change, and {t} carries a change: {change}{route} - hand the work in instead: make builder-done T={tasks} F={feature} MSG=\"<subject>\"\n"), 2));
    }
    let why = format!("already built - {evidence}");
    // a lane repair is answered moot, which asks no base; its tasks are then ticked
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
            out.stdout += &t.unclosed;
            out.stderr.insert_str(0, &t.refusal);
            out
        });
    }
    let base = followed(f, knob);
    if !staged::onto(base) {
        return Ok(said(format!("builder-done: refused - nothing done: ALREADY_BUILT files the withdrawal onto {STAGING}, and hand-in-base is {} for {} - close it by hand: make builder-tree-release T={tasks} F={feature}, then make task-withdraw F={feature} T={tasks} WHY=\"already built - {evidence}\" and scripts/sync-with-main.sh done in the clone\n", staged::word(base), tree.display()), 2));
    }
    let left: RefCell<Vec<Unclosed>> = RefCell::default();
    let write = |tree: &Path| {
        // what another hand-in ticked meanwhile needs nothing; read at each tip, since a lost swap may be that very hand-in
        let (stood, open): (Vec<String>, Vec<String>) = f
            .tasks()
            .iter()
            .cloned()
            .partition(|t| already_ticked(tree, feature, t));
        if open.is_empty() {
            return Ok(None);
        }
        // the feature's lookups go first where these tasks are all else it has open, so that they are its last boxes
        let env = |k: &str| std::env::var(k).ok();
        let went = lookups::let_go(tree, feature, &open, &env).map_err(|e| {
            format!("builder-done: refused - nothing done: {feature}'s last open tasks only look something up, and could not be made standalone:\n{e}")
        })?;
        // the task's line is read at staging's tip, so whether it is the feature's last box is asked there
        let last = last_boxes(tree, feature, &open);
        let all = task_withdraw::built(tree, feature, &open, &why)?;
        let ticks: Vec<Built> = all.iter().filter(|b| last || b.decided).cloned().collect();
        // the withdrawals first: they are refused where they would leave no open box, which a tick made before them could do
        let rest: Vec<String> = all
            .iter()
            .filter(|b| !last && !b.decided)
            .map(|b| b.task.clone())
            .collect();
        if !rest.is_empty() {
            in_own_tree(tree, feature, &rest, &why)?;
        }
        let place = if last { LAST } else { DECIDED };
        let mut wrote = false;
        if !ticks.is_empty() {
            wrote = ticked(tree, feature, &ticks, close, place)?;
            let done = f.tasks().iter().map(|t| (feature.to_owned(), t.clone()));
            left.replace(unclosed::found(tree, &done.collect::<Vec<_>>()));
        }
        let moved = if last {
            let report = if wrote { "written" } else { "kept" };
            format!(", {STAGING} moved to it; ticked, the feature's last box, its report {report}")
        } else if !ticks.is_empty() {
            let ids: Vec<&str> = ticks.iter().map(|b| b.task.as_str()).collect();
            format!(
                ", {STAGING} moved to it; {} ticked, its plan section kept",
                ids.join(" ")
            )
        } else {
            format!(", {STAGING} moved to it")
        };
        // a lookup a builder has keeps the feature open, which is said; the move's own words are its commit's
        let stays = went.filter(|s| s.contains(" stays open: "));
        let moved = moved + &stays.map_or_else(String::new, |s| format!("; {}", s.trim_end()));
        let moved = if stood.is_empty() {
            moved
        } else {
            format!("{moved}; {} ticked there already", stood.join(" "))
        };
        Ok(Some((subject(f.message(), rest.is_empty()), moved)))
    };
    Ok(match onto_staging(f, &write)? {
        Onto::Moved(sha, moved) => {
            let mut done = f.withdrawn(&sha, evidence, &moved);
            done.stdout += &unclosed::notice(Some(f.common()), &sha, &left.borrow());
            done
        }
        Onto::Refused(refusal) => said(refusal, 2),
        Onto::Nothing => f.stood(evidence, STAGING),
        Onto::Lost => lost(),
        Onto::Base(refusal) => refusal,
    })
}

// What [`onto_staging`] came to.
pub(super) enum Onto {
    // Committed as the sha and `staging` moved to it, with what the reply says of it.
    Moved(String, String),
    // The write refused, the tree back at its HEAD.
    Refused(String),
    // Nothing to write at the tip that stands (every task already ticked), the tree back at its HEAD.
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

// [`written`], and the tree put back at its HEAD after anything but a move of `staging`, whichever step it stopped at: a step that
// left its writes in the tree would have the next run refused for a change the builder never made.
fn onto_staging(f: &Found, write: &Write) -> Result<Onto, String> {
    let tree = f.tree();
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let came = written(f, write);
    if matches!(came, Ok(Onto::Moved(..))) {
        return came;
    }
    if let Err(why) = back(tree, &head) {
        return Err(left(tree, &head, &stopped(&came), &why));
    }
    came.map_err(|why| {
        format!("{why}\nnothing committed, the tree back at its HEAD and still held; run it again")
    })
}

// Steps 2 and 3 (the module's doc): the tree of `f` detached at `staging`'s tip, `write` asked there, its writes committed and
// `staging` swapped to them. A lost swap writes again on the tip that stands, at most [`HAND_IN_TRIES`] times. The tree is left
// where it stopped, for [`onto_staging`] to put back.
fn written(f: &Found, write: &Write) -> Result<Onto, String> {
    let tree = f.tree();
    let file = git_dir(tree)?.join("already-built-message");
    for _ in 0..=HAND_IN_TRIES {
        let tip = match staged::base(tree)? {
            Ok(tip) => tip,
            Err(refusal) => return Ok(Onto::Base(refusal)),
        };
        must(tree, &["checkout", "-q", "--detach", &tip])?;
        let (message, moved) = match write(tree) {
            Ok(Some(w)) => w,
            Ok(None) => return Ok(Onto::Nothing),
            Err(refusal) => return Ok(Onto::Refused(refusal)),
        };
        super::io(std::fs::write(&file, message))?;
        // the last box ticked closes the feature, which goes to the closed ones in the same commit
        if let Err(why) = l7r_records::features::shelf::settle_uncommitted(tree) {
            return Ok(Onto::Refused(format!(
                "builder-done: refused - nothing done: {why}\n"
            )));
        }
        staging::all(tree)?;
        must(tree, &["commit", "-q", "-F", &file.to_string_lossy()])?;
        let sha = must(tree, &["rev-parse", "HEAD"])?;
        staged::between();
        // refused where git's lock on the ref is held past the wait
        if let Swap::Moved = branches::advance(tree, STAGING, &sha, &tip)? {
            return Ok(Onto::Moved(sha, moved));
        }
    }
    Ok(Onto::Lost)
}

// What stopped a withdrawal, in the words it would have been answered with.
pub(super) fn stopped(came: &Result<Onto, String>) -> String {
    let why = match came {
        Err(why) | Ok(Onto::Refused(why)) => why,
        Ok(Onto::Base(refusal)) => &refusal.stderr,
        Ok(Onto::Lost) => return format!("the swap of {STAGING} was lost every time"),
        Ok(_) => "nothing was left to write",
    };
    why.trim_end().to_owned()
}

// A put-back that failed too (`why`; git waited for a taken index lock already): what `stopped` the withdrawal, each path left in
// `tree`, and the commands that put it back at `head`.
fn left(tree: &Path, head: &str, stopped: &str, why: &str) -> String {
    let paths = git(tree, &["status", "--porcelain", "-uall"])
        .map_or_else(|e| e, |(_, out)| out.trim_end().to_owned());
    let t = tree.display();
    format!("{stopped}\nthe withdrawal is not made, and {t} could not be put back at its HEAD: {why}\nleft in it, none of it yours:\n{paths}\nonce no git runs there, put it back with `DISCARD_OK=\"a stopped withdrawal put back\" git -C {t} checkout -q -f --detach {head} && git -C {t} clean -fdq`, then run it again")
}

// The commit's message: the withdrawal's, or where every task was `ticked` the tick's subject in its place.
fn subject(message: String, ticked: bool) -> String {
    if ticked {
        message.replacen("withdrawn as already built:", "ticked as already built:", 1)
    } else {
        message
    }
}

// What a task ticked here is, as its tick's refusal says it.
const LAST: &str = "the feature's last open box";
const DECIDED: &str = "a built task with a plan section of its own";
const REPAIRED: &str = "a moot repair's task";

// PROCESS: FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report
// Each of `tasks` ticked in `tree` as `make tick` ticks it, its reason the note; where they are the feature's last boxes (`place`
// is [`LAST`]) and it holds no report, its report is written first, since the last tick asks the closing check: true where it was. The first
// refusal is said.
fn ticked(
    tree: &Path,
    feature: &str,
    tasks: &[Built],
    close: &Close,
    place: &str,
) -> Result<bool, String> {
    let ids: Vec<String> = tasks.iter().map(|b| b.task.clone()).collect();
    let wrote = closing_report::written(tree, feature, &ids, close.report).map_err(|e| {
        format!(
            "builder-done: refused - nothing done: the feature report could not be written: {e}"
        )
    })?;
    let root = tick::repo_root(tree);
    let dir = tick::spec_dir(&root, feature).ok_or_else(|| {
        format!(
            "builder-done: refused - nothing done: no single feature {feature} under {}\n",
            root.display()
        )
    })?;
    let env = |k: &str| std::env::var(k).ok();
    for Built { task, why, .. } in tasks {
        let ask = tick::Ask::with_env(&root, &dir, task, why, &env);
        let r = tick::tick(&ask, false, false);
        if r.code != 0 {
            return Err(format!("builder-done: refused - nothing done: {task} is {place}, and its tick refused:\n{}{}", r.stdout, r.stderr));
        }
    }
    Ok(wrote)
}

// The tree put back at `head`: what a refused step wrote, tracked or not, dropped (the tree carried no change when it began).
fn back(tree: &Path, head: &str) -> Result<(), String> {
    must(tree, &["checkout", "-q", "-f", "--detach", head])?;
    must(tree, &["clean", "-q", "-f", "-d"])?;
    Ok(())
}

// The change `tree` carries, said, and whether it is a filing alone (every path under `specs/`), or none: the paths `git status`
// names, or the commits since the start the registry records. A commit `staging` holds is not counted: a tree a stopped hand-in
// left at staging's tip carries nothing of its own.
fn carried(f: &Found, tree: &Path) -> Result<Option<(String, bool)>, String> {
    let ask = |new: &str| git(tree, &["status", "--porcelain", new]);
    let (_, status) = every_path(ask, |said| {
        said.as_ref().map_or(&[][..], |(_, out)| out.as_bytes())
    })?;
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
