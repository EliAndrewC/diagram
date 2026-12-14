//! THE BLOCKING CLASS'S DIRECT ROUTE (feature 461 T232, T228's part 3; the GM 2026-11-29: "if there are e.g. test failures, future
//! runs will catch them and this is blocking EVERYTHING"): where the correctness tier moves `develop` (a green snapshot, or a green
//! prefix of a bisection) over a hand-in of a `[blocking]` task, main is fast-forwarded to `develop`'s new tip at once, not left for
//! the develop-to-main batch. This is what the coordinating session did by hand on 2026-11-29/30 under those words.
//!
//! 1. THE BLOCKING HAND-INS of the move: each commit of the first-parent chain `from`..`to` that a hand-in of the pool's log names
//!    (its `done` line, `handed_in`), whose feature's tasks as `to` holds them tag one of its tasks `[blocking]`
//!    (`l7r_shared::builder_queue::policy::blocking`, T228's tag). None: nothing is done and nothing written.
//! 2. `origin/main` FETCHED (a failure is no stop: the last fetched is read) and asked: already holding `to`, or holding every
//!    blocking change `develop` holds that it lacks, nothing is done; naming no commit, NO PUSH - a `direct` line with `pushed` false
//!    and its `why`, the batch landing it. Never forced, never a merge: main takes `develop`'s tip, a pick of the blocking changes
//!    alone (WHAT MAIN TAKES, below; also where main moved since `staging` took it, so is no ancestor of the tip), or nothing.
//! 3. THE PUSH, `git push origin <to>:refs/heads/main` in the tier's tree (not forced, so origin itself refuses anything but a
//!    fast-forward - a push that loses a race to the lane's own is refused there and recorded, the batch's to land), then THE MIRROR
//!    REFRESHED (`Tier::mirror`; in production `scripts/sync-with-main.sh mirror`, its `mirror_refresh`, 464 T106), and ONE `direct`
//!    line: `tier`, `id`, `develop` (`to`), `main` (what it stood at), `tasks` (`<feature> <tasks>` a blocking hand-in), `pushed`,
//!    and `why` where it did not push, `mirror` (whether the refresh ended clean) where it did.
//!
//! 4. THE TICKS (461 T233): once the push went out, every hand-in it put on main - a fast-forward's of the move's chain, less those
//!    superseded or ejected, or the blocking ones a pick took - has each task the tree still holds open ticked in the tier's tree
//!    by the tick `make land` ticks with (`l7r_gate_task::tick::tick`, `--landing`: the landed check left out, as main holds the work),
//!    no gate (the tier's checks ran green on `to`), ONE tick commit on `to` pushed to main the same way, its done refs deleted, and
//!    THEN the mirror refreshed. The `direct` line gains `ticked` (`<feature> <task>`, chain order) and, where any tick or the ticks'
//!    push did not go, `tick_why` and ONE `owed` line (`why` [`TICK_OWED`]) naming the `make tick` to run. WHY: the develop-to-main
//!    batch drops every change `origin/main` already holds (`runner/run/snapshot.rs` step 1), so before this a hand-in the route put on
//!    main was never ticked and its done ref stood (the hand direct routes of 2026-11-29/30 left the same gap, 464 T97).
//!    A round arbiter's tooling fix pending on a ticked task (`make builder-done ... ARBITER_FIX=`, `make arbiter-fix-done
//!    LANDING=`) gets its done row in the same tick commit, as `make land`'s does (464 T161, [`tick_held`]'s `settle`).
//!    A fix made in one feature's task for another's ruling is excused for its HOME's hold, and its row written, only once its
//!    carrier's tick has gone in this move (468 T167): a home refused by that hold alone is ticked again after the move's other
//!    ticks, and one whose carrier is refused stays held, its row never written.
//!
//! AN OPEN BATCH AWAITING ITS FIX-UP does not hold the route (468 T61, `docs/process/process-decisions.md`, "The direct route lands over a
//! batch awaiting its fix-up"): main takes `develop`'s tip, the lane ends that batch as superseded, and the next fix-up it asks
//! folds the superseded one's reds and parks its commit as a head start (468 T58, `runner/run/fixup/fold.rs`). Waiting would hold a
//! blocking hand-in - often the carry of the batch before - for the fix-up's rest and one more gate.
//!
//! WHAT MAIN TAKES (468 T199): `develop`'s whole tip only where that carries no change but blocking ones - every hand-in of
//! `origin/main..<to>` (as a develop-to-main batch forms, less those superseded, ejected or held by main by the carried rule) is
//! blocking - and main is an ancestor of the tip. Else main takes THE BLOCKING CHANGES ALONE: each such blocking hand-in picked onto
//! `origin/main` in chain order (`git cherry-pick`, which keeps the author's time and subject, so `builder_done::held_by` reads main
//! as holding it and the next batch drops it), that pick pushed and ticked, the `direct` line naming it `picked` and the changes it
//! left `left` - those stay on `develop` for the next develop-to-main batch, its gate and its tier review. A pick that stops (the
//! blocking change built on a change it left) pushes nothing: `why` says so and the batch lands it. WHY: on 2026-12-05 468 T198's
//! hand-in (check-1199) fast-forwarded main over 463 T194, which reached main with no gate and no batch review, and lane-208, gating
//! it, was ended as superseded with its review owed no more. A move with no blocking change of its own still pushes nothing.
//!
//! WHAT THE ROUTE'S GATE RAN (477 T32): the correctness tier's checks alone, and on `develop`'s tip, not on what main takes - the
//! tests of the crates whose own files changed (`rust test --own develop`; not the crates built on them) and the changed guards'
//! suites. No coverage, no lint and no dependent crate run before main moves: the GM's ruling that files the route accepts it
//! ("if there are e.g. test failures, future runs will catch them", 461 T232). The cost: check-1504 (2026-12-06 23:49:57Z) picked
//! 477 T22 onto main as dd2ebaec16 with `speckit/tasks.rs` line 110 uncovered, and every batch after it went red in its cover-run
//! (lane-253 landed nothing; 477 T28 covered the line). The later run that catches such a red is the next batch's gate, which since
//! 477 T30 names it the base's (`runner/run/snapshot/red.rs`'s `base_red`: one repair keyed `main-<tip>`, no batch blamed). Gating the route
//! on coverage would be the GM's to rule, as it reverses that acceptance: a coverage run of the picked changes' crates on the pick,
//! before the push, at each blocking hand-in's cost in minutes.
//!
//! A PICK'S TASK WHOSE BOX MAIN LACKS (468 T278): a blocking hand-in's box a spec-only filing put on `develop` (468 T192) is not on
//! the pick, so the tick on main has nothing to tick. Such a task is ticked on `develop`'s tip instead, by the same tick, and that
//! commit carried onto `develop` under `staging` as a spec-only filing goes (`fast_track::carried`), its done ref dropped; the `direct`
//! line names it `carried`, a refusal joins `tick_why` and the `owed` line. Main takes the box and its tick together at the next
//! develop-to-main batch. The filing is never picked with the change: the route rule takes onto main the blocking changes alone, and a
//! filing below one can sit under non-blocking hand-ins and commits no tier ran in that place. WHY: check-1384 (2026-12-06) picked
//! 468 T275's 7e0db4ddf3 onto main as bbffb1a8d4 without cb7ceedb3b, which filed its box, and its tick refused "no open task T275
//! in tasks.md", owed to the session, which ticked it by hand on `staging` (e9e255616c).

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_land::land::branches::{self, short, MAIN};
use l7r_gate_land::land::closing_report;
use l7r_gate_land::land::pick_copy;
use l7r_gate_reviews::reviews::closing::landing;
use l7r_shared::builder_queue::policy::on_main;
use serde_json::{json, Value};

use super::{chain, line, Tier};
use crate::log;

/// The lane log's event of a direct landing (data-model.md's row).
pub const EVENT: &str = "direct";
/// The `why` of the `owed` line a tick the route could not make writes.
pub const TICK_OWED: &str = "direct-tick";

/// git in `tree`: its exit 0 and its stdout and stderr joined.
pub(super) fn git(tree: &Path, args: &[&str]) -> (bool, String) {
    let done = l7r_gate_core::spawn::output(Command::new("git").arg("-C").arg(tree).args(args));
    done.map_or((false, String::new()), |o| {
        let mut said = String::from_utf8_lossy(&o.stdout).into_owned();
        said.push_str(&String::from_utf8_lossy(&o.stderr));
        (o.status.success(), said)
    })
}

/// The title of task `id` in a feature's tasks text: the line after `- [ ] <id> ` (or `- [x] `), "" where none is.
fn title<'a>(text: &'a str, id: &str) -> &'a str {
    entry(text, id).unwrap_or("")
}

/// The rest of task `id`'s box line in a feature's tasks text, open or ticked; none where it has no box.
fn entry<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    text.lines()
        .filter_map(|l| {
            ["- [ ] ", "- [x] ", "- [X] "]
                .iter()
                .find_map(|b| l.strip_prefix(b))
        })
        .find_map(|rest| {
            let (head, after) = rest.split_once(' ').unwrap_or((rest, ""));
            (head == id).then_some(after)
        })
}

/// Step 1: each hand-in of `chain` whose tasks, as `to` holds them, tag one `[blocking]` - `<feature> <tasks>` and its commit.
pub(super) fn blocking(
    tree: &Path,
    to: &str,
    chain: &[String],
    hand_ins: &[log::HandIn],
) -> Vec<(String, String)> {
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut out = Vec::new();
    for c in chain {
        let Some(h) = hand_ins.iter().rev().find(|h| log::names(&h.commit, c)) else {
            continue;
        };
        // each task's title in its own feature's tasks.md (464 T129)
        let mut any = false;
        for (f, t) in h.owned() {
            if !texts.iter().any(|(g, _)| *g == f) {
                let text = l7r_shared::speckit::tasks::all_text_at(tree, to, &f);
                texts.push((f.clone(), text));
            }
            let text = texts
                .iter()
                .find(|(g, _)| *g == f)
                .map_or("", |(_, x)| x.as_str());
            any |= l7r_shared::builder_queue::policy::blocking(title(text, &t));
        }
        if any {
            out.push((format!("{} {}", h.feature, h.tasks.join(",")), c.clone()));
        }
    }
    out
}

/// The production push (step 3): `git push origin <to>:refs/heads/main` in `tree`, never forced; `Err` its last line.
///
/// # Errors
///
/// The push's refusal or failure, its last line.
pub fn push(tree: &Path, to: &str) -> Result<(), String> {
    let (ok, said) = git(
        tree,
        &["push", "-q", "origin", &format!("{to}:refs/heads/main")],
    );
    if ok {
        return Ok(());
    }
    let last = said
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("git push failed");
    Err(last.trim().to_owned())
}

/// The production mirror refresh (step 3): `scripts/sync-with-main.sh mirror` in `tree` (its `mirror_refresh`, 464 T106); `Err`
/// its last line.
///
/// # Errors
///
/// The refresh's failure, its last line.
pub fn mirror(tree: &Path) -> Result<(), String> {
    let done = Command::new(tree.join("scripts/sync-with-main.sh"))
        .arg("mirror")
        .current_dir(tree)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if done.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&done.stderr).into_owned();
    Err(err
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("the mirror refresh failed")
        .trim()
        .to_owned())
}

/// The hand-ins of `chain` (newest hand-in a commit), less those superseded or ejected, in chain order.
pub(super) fn on_chain<'h>(
    common: &Path,
    chain: &[String],
    hand_ins: &'h [log::HandIn],
) -> Vec<&'h log::HandIn> {
    let found: Vec<&log::HandIn> = chain
        .iter()
        .filter_map(|c| hand_ins.iter().rev().find(|h| log::names(&h.commit, c)))
        .filter(|h| !log::superseded(h, hand_ins))
        .collect();
    let commits = found.iter().map(|h| h.commit.clone()).collect();
    let kept = l7r_shared::lane_log::less_ejected(commits, &log::read(common));
    found
        .into_iter()
        .filter(|h| kept.contains(&h.commit))
        .collect()
}

/// A refused tick's reason on one line: from its `tick: refused` head to the end of the output holding it (stderr read first), each
/// non-empty line trimmed and joined by ` | `; an output with no such head, its last non-empty line. WHY (477 T208, lane-331's f399):
/// the last line alone named 484 T34's open arbiter fix as just "overhaul: make arbiter-fix-declined ID=...", no trigger, no cause.
pub(crate) fn refusal_of(stdout: &str, stderr: &str) -> String {
    for out in [stderr, stdout] {
        let lines: Vec<&str> = out.lines().map(str::trim).collect();
        if let Some(at) = lines.iter().position(|l| l.starts_with("tick: refused")) {
            let kept: Vec<&str> = lines[at..]
                .iter()
                .copied()
                .filter(|l| !l.is_empty())
                .collect();
            return kept.join(" | ");
        }
    }
    let all = format!("{stdout}\n{stderr}");
    let last = all.lines().rev().find(|l| !l.trim().is_empty());
    last.unwrap_or("the tick failed").trim().to_owned()
}

/// One task ticked in `tree` by the landing's tick, in process; `Err` its refusal ([`refusal_of`]).
fn tick_one(
    tree: &Path,
    dir: &Path,
    task: &str,
    (own, batch): (&[String], &[landing::Ticked]),
    note: &str,
) -> Result<(), String> {
    let at = tree.to_string_lossy().into_owned();
    // nothing of the runner's environment (a session's PLAN_REVIEW_OK) reaches the tick: its tools are the tier's tree's
    let env = move |k: &str| (k == "L7R_GATE_TREE").then(|| at.clone());
    let mut ask = l7r_gate_task::tick::Ask::with_env(tree, dir, task, note, &env);
    ask.landing = own.to_vec();
    ask.batch = batch.to_vec();
    let said = l7r_gate_task::tick::tick(&ask, false, true);
    if said.code == 0 {
        return Ok(());
    }
    Err(refusal_of(&said.stdout, &said.stderr))
}

/// `h` with only the tasks its commit's message completes (461 T247, `l7r_gate_land::land::hand_in_completed`): a measurement's
/// `Leaves open:` task is never ticked from its done line; a message `dir` cannot read leaves the done line's tasks, as before. A
/// task the message builds inside it (`Built here: T<n>`, 451 T307's form, which `make builder-done ALSO=` writes, 468 T161) is
/// completed by it too, whatever its `Completes:` line names (477 T198: the promotion's tick adds such tasks to the hand-in's own).
/// So is a task its `Leaves open: X -> Y` lines leave open only to rests `dir`'s HEAD holds closed (477 T298,
/// `policy::completes::closed_rests`, the reading `make builder-next`'s owed list takes): 477 T01, left open to T270, stood open
/// after T270 was withdrawn, the lane's owed tick dropping it here.
pub(crate) fn completed(dir: &Path, h: &log::HandIn) -> log::HandIn {
    let (read, message) = git(dir, &["show", "-s", "--format=%B", &h.commit]);
    let tasks = if read {
        let kept = l7r_gate_land::land::hand_in_completed(&h.feature, &h.tasks, &message);
        let inside = on_main::inside(&h.feature, &message);
        let built = |t: &String| {
            let (f, id) = l7r_shared::lane_log::own(&h.feature, t);
            inside.iter().any(|(g, u, _)| g == f && u == id)
        };
        // 477 T298: or left open only to rests the tree's HEAD holds closed (ticked, or withdrawn), read only when one is asked
        let open =
            std::cell::RefCell::new(std::collections::BTreeMap::<String, Vec<String>>::new());
        let is_open = |(k, t): &(String, String)| {
            open.borrow_mut()
                .entry(k.clone())
                .or_insert_with(|| open_ids(dir, k))
                .contains(t)
        };
        let rest_closed = |t: &String| {
            let (f, id) = l7r_shared::lane_log::own(&h.feature, t);
            let own = (f.to_owned(), id.to_owned());
            l7r_shared::builder_queue::policy::completes::closed_rests(
                &h.feature, &own, &message, &is_open,
            )
            .is_some()
        };
        h.tasks
            .iter()
            .filter(|t| kept.contains(t) || built(t) || rest_closed(t))
            .cloned()
            .collect()
    } else {
        h.tasks.clone()
    };
    log::HandIn { tasks, ..h.clone() }
}

/// The open task ids of feature `key` as `dir`'s HEAD holds them (477 T298): none where its directory is missing.
fn open_ids(dir: &Path, key: &str) -> Vec<String> {
    l7r_shared::speckit::tasks::all_text_at(dir, "HEAD", key)
        .lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(l7r_shared::speckit::tasks::line_id)
        .map(str::to_owned)
        .collect()
}

/// THE TICKS OF HAND-INS MAIN HOLDS, made in `tree` (at main's tip) by the landing's tick, no gate: each of `hand_ins`' tasks still open
/// at `tree`'s HEAD and [`completed`] by its message (461 T247) ticked, ONE commit (`<what> ticked (<how>)`) pushed by `push`, the tree reset where that did not go - what was
/// ticked (`<feature> <task>`), why any was not, and the commits whose ticks reached main (every hand-in's whose spec directory was
/// found, where the push went). Step 4's (461 T233) and the lane runner's for a hand-in main reached by another route (461 T235).
pub(crate) fn tick_held(
    tree: &Path,
    hand_ins: &[&log::HandIn],
    note: &str,
    how: &str,
    push: &dyn Fn(&Path, &str) -> Result<(), String>,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (done, why, commits) = tick_held_by(tree, hand_ins, note, how, push);
    (done, why.into_iter().map(|(w, _)| w).collect(), commits)
}

/// Each refusal with the commits of the hand-ins that gave it ([`tick_held_by`]).
pub(crate) type Gave = Vec<(String, Vec<String>)>;

/// [`tick_held`] with each refusal carrying the commits of the hand-ins that gave it: a refusal of one hand-in's ticks its commit
/// alone, the push's or the fixes' that no tick of one hand-in gave every hand-in's (465 T18, lane-56's tier review, f92: the lane's
/// tick of a hand-in main reached by another route keys each refusal it says on the hand-ins that gave it, not on the step's whole set).
///
/// A PUSH THAT LOSES A RACE (468 T69) is not handed on: where the push is refused and `origin`'s main has moved on from the tree's
/// base, the tree is reset to that new main and the ticks made again there (a task main now ticks is ticked no more), up to
/// [`RACE_TRIES`] pushes in all; only where every one is refused is the refusal said, naming the race. WHY: on 2026-12-02, after the
/// direct push 4e986e34b5, one lost race handed 470 T34 T37, 471 T07 T08 T09 T20 T22 and 472 T23 to the session as eight `make tick`
/// calls (git's "Note about fast-forwards" hint), work the lane could redo in one fetch.
pub(crate) fn tick_held_by(
    tree: &Path,
    hand_ins: &[&log::HandIn],
    note: &str,
    how: &str,
    push: &dyn Fn(&Path, &str) -> Result<(), String>,
) -> (Vec<String>, Gave, Vec<String>) {
    let side = Side {
        name: "main",
        moved: &main_moved,
    };
    tick_held_on(tree, hand_ins, (note, how), push, &side)
}

/// The branch a tick goes to and how a race lost there is seen (468 T280): its name, as the refusal says it, and the tip it moved
/// on to from the tree's base (a descendant of it), or `None` where it did not move - no race, the refusal said as it came.
pub(crate) struct Side<'a> {
    pub(crate) name: &'a str,
    pub(crate) moved: &'a dyn Fn(&Path, &str) -> Option<String>,
}

/// [`tick_held_by`] on `side`: a push lost to a race there is made again on its new tip, up to [`RACE_TRIES`] pushes, and every
/// refusal names `side`. WHY (468 T280, lane-233's tier review, f304): the pick's ticks carried onto `develop` (468 T278) went
/// through the main side's retry, which looked only at origin's main, so a filing that moved `develop` meanwhile handed the tick to
/// the session as "did not reach main".
pub(crate) fn tick_held_on(
    tree: &Path,
    hand_ins: &[&log::HandIn],
    (note, how): (&str, &str),
    push: &dyn Fn(&Path, &str) -> Result<(), String>,
    side: &Side,
) -> (Vec<String>, Gave, Vec<String>) {
    let every: Vec<String> = hand_ins.iter().map(|h| h.commit.clone()).collect();
    let mut tries = 0;
    loop {
        let base = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
        let (done, mut gave, commits, lost) =
            tick_attempt(tree, hand_ins, (note, how, side.name), push, &every);
        let Some(e) = lost else {
            return (done, gave, commits);
        };
        tries += 1;
        let _ = git(tree, &["reset", "-q", "--hard", &base]);
        if tries < RACE_TRIES {
            if let Some(tip) = (side.moved)(tree, &base) {
                let _ = git(tree, &["reset", "-q", "--hard", &tip]);
                continue;
            }
        }
        let name = side.name;
        let race = if tries > 1 {
            format!(" ({name} moved under them: {tries} pushes, each lost a race)")
        } else {
            String::new()
        };
        gave.push((
            format!(
                "the ticks of {} did not reach {name}: {e}{race}",
                done.join(", ")
            ),
            every,
        ));
        return (Vec::new(), gave, Vec::new());
    }
}

/// How many pushes [`tick_held_on`] makes of its ticks, each after its branch moved under the last (468 T69): a race lost twice in
/// a row is rare (the 2026-12-02 one was one lost race), and a third try bounds the step's time where main moves without rest.
pub(crate) const RACE_TRIES: usize = 3;

/// `origin`'s main, fetched into `FETCH_HEAD` in `tree`, where it moved on from `base` (a descendant of it): a race lost, worth a
/// try on the new tip. A fetch that fails, or a main that did not move, is no race: the refusal is said as it came.
fn main_moved(tree: &Path, base: &str) -> Option<String> {
    if !git(tree, &["fetch", "-q", "origin", "main"]).0 {
        return None;
    }
    moved_to(tree, base, "FETCH_HEAD")
}

/// `rev`'s commit where it holds `base` and is not it - the tip a branch moved on to - else `None`.
fn moved_to(tree: &Path, base: &str, rev: &str) -> Option<String> {
    let tip = git(tree, &["rev-parse", rev]).1.trim().to_owned();
    (tip != base && git(tree, &["merge-base", "--is-ancestor", base, &tip]).0).then_some(tip)
}

/// One feature's tasks of one hand-in, ticked together: the hand-in's place in the move, the feature, its spec directory (none:
/// no single one, said and never ticked) and its tasks.
struct Group {
    at: usize,
    feature: String,
    dir: Option<PathBuf>,
    own: Vec<String>,
}

/// What a [`Group`]'s runs gave: the tasks ticked (`<feature> <task>`), its last run's refusals, the triggers its settled fixes
/// hand on, whether a tick of its last run was refused, and how many of the move's ticks had gone when it ran.
#[derive(Default)]
struct Ran {
    done: Vec<String>,
    why: Vec<String>,
    triggers: Vec<String>,
    refused: bool,
    seen: usize,
}

/// The groups of `hs`, in the move's order and each hand-in's features' order, and the commits of the hand-ins whose every feature
/// has its spec directory.
fn groups(tree: &Path, hs: &[log::HandIn]) -> (Vec<Group>, Vec<String>) {
    let (mut out, mut commits) = (Vec::<Group>::new(), Vec::new());
    for (at, h) in hs.iter().enumerate() {
        // each task in its own feature's tasks.md (464 T129: a repair spanning features names another's `<feature>:<task>`)
        let owned = h.owned();
        let mut found = true;
        for feature in owned.iter().fold(Vec::<&String>::new(), |mut fs, (f, _)| {
            if !fs.contains(&f) {
                fs.push(f);
            }
            fs
        }) {
            let dir = l7r_gate_task::tick::spec_dir(tree, feature);
            found &= dir.is_some();
            let own = owned
                .iter()
                .filter(|(f, _)| f == feature)
                .map(|(_, t)| t.clone())
                .collect();
            out.push(Group {
                at,
                feature: feature.clone(),
                dir,
                own,
            });
        }
        if found {
            commits.push(h.commit.clone());
        }
    }
    (out, commits)
}

/// One run of `g`'s ticks: the arbiter's fixes pending on them settled first, then each task still open ticked, those that go
/// added to `gone`. A fix pending on another feature's task is excused for its home's hold, and settled into the home's log, only
/// once that task's tick has gone (`gone`, 468 T167): the home of a fix whose carrier is refused stays held (379), its row never
/// written, so no row stands on main for a fix whose carrier is unticked.
fn run_group(
    tree: &Path,
    g: &Group,
    dir: &Path,
    gone: &mut Vec<landing::Ticked>,
    (note, homes): (&str, &mut Vec<PathBuf>),
) -> Ran {
    let mut ran = Ran::default();
    let name = l7r_gate_reviews::reviews::gm_review::name(dir);
    let text = l7r_shared::speckit::tasks::all_text_at(tree, "HEAD", &g.feature);
    let open: Vec<&String> = g
        .own
        .iter()
        .filter(|x| !l7r_shared::speckit::tasks::archived(&text, x))
        .filter(|x| !gone.contains(&(name.clone(), (*x).clone())))
        .collect();
    let batch = gone.clone();
    // THE ARBITER'S FIX PENDING ON THESE TASKS SETTLED FIRST (464 T161), as `make land` does before its ticks (451 T182)
    let fix = (!open.is_empty())
        .then(|| {
            let tasks = [landing::of(dir, &g.own), batch.clone()].concat();
            settle(tree, dir, &tasks, homes)
        })
        .transpose();
    let fix = fix.unwrap_or_else(|e| {
        ran.why.push(format!("{}: {e}", g.feature));
        None
    });
    // A CLOSING TICK'S FEATURE REPORT WRITTEN FIRST (468 T148, `land::closing_report`): the tick commit's add of the spec
    // directory takes it; one that cannot be written leaves the closing check's refusal to say what is owed
    let ticking: Vec<String> = open.iter().map(|t| (*t).clone()).collect();
    let _ = closing_report::written(tree, &g.feature, &ticking, &closing_report::write);
    for task in open {
        match tick_one(tree, dir, task, (&g.own, &batch), note) {
            Ok(()) => {
                ran.done.push(format!("{} {task}", g.feature));
                gone.push((name.clone(), task.clone()));
            }
            Err(e) => {
                ran.refused = true;
                ran.why.push(format!("{} {task}: {e}", g.feature));
            }
        }
    }
    after_ticks(
        fix,
        !ran.refused,
        &g.feature,
        &mut ran.why,
        &mut ran.triggers,
    );
    ran.seen = gone.len();
    ran
}

/// Each group of the move run ([`run_group`]), a refused group run again while ticks went since its last run - so a home whose
/// ticks a fix pending on a later hand-in's task held goes once that task's tick has (468 T167) - until a round runs none; each
/// group's ticks, last refusals and triggers, in group order.
///
/// THE MOVE'S TASKS ALREADY TICKED AT `tree`'s HEAD START AS GONE (468 T171, f236): such a task is never ticked again, so it would
/// never enter `gone`, and a fix it carries for another feature's home would hold that home on every later step though its carrier
/// is on main (an over-refusal the parent code excused); counted gone, the home's hold is excused and its fix settled.
fn run_groups(tree: &Path, groups: &[Group], note: &str, homes: &mut Vec<PathBuf>) -> Vec<Ran> {
    let mut gone: Vec<landing::Ticked> = Vec::new();
    for g in groups {
        let Some(dir) = &g.dir else { continue };
        let name = l7r_gate_reviews::reviews::gm_review::name(dir);
        let text = l7r_shared::speckit::tasks::all_text_at(tree, "HEAD", &g.feature);
        for t in g
            .own
            .iter()
            .filter(|t| l7r_shared::speckit::tasks::archived(&text, t))
        {
            let ticked = (name.clone(), t.clone());
            if !gone.contains(&ticked) {
                gone.push(ticked);
            }
        }
    }
    let mut ran: Vec<Option<Ran>> = groups.iter().map(|_| None).collect();
    loop {
        let mut moved = false;
        for (g, r) in groups.iter().zip(ran.iter_mut()) {
            if r.as_ref()
                .is_some_and(|r| !r.refused || r.seen == gone.len())
            {
                continue;
            }
            let Some(dir) = &g.dir else {
                let why = vec![format!(
                    "{}: no single specs/{}* directory",
                    g.feature, g.feature
                )];
                *r = Some(Ran {
                    why,
                    ..Ran::default()
                });
                continue;
            };
            moved = true;
            let mut now = run_group(tree, g, dir, &mut gone, (note, homes));
            if let Some(before) = r.take() {
                now.done.splice(0..0, before.done);
                now.triggers.splice(0..0, before.triggers);
            }
            *r = Some(now);
        }
        if !moved {
            return ran.into_iter().flatten().collect();
        }
    }
}

/// One try of [`tick_held_by`] at `tree`'s HEAD: what was ticked, each refusal with its hand-ins, the commits whose ticks reached
/// main, and the push's refusal where the tick commit was made but its push did not go (the tree left for the caller to reset).
fn tick_attempt(
    tree: &Path,
    hand_ins: &[&log::HandIn],
    (note, how, onto): (&str, &str, &str),
    push: &dyn Fn(&Path, &str) -> Result<(), String>,
    every: &[String],
) -> (Vec<String>, Gave, Vec<String>, Option<String>) {
    let hs: Vec<log::HandIn> = hand_ins.iter().map(|h| completed(tree, h)).collect();
    let (groups, commits) = groups(tree, &hs);
    let mut homes: Vec<PathBuf> = Vec::new();
    let ran = run_groups(tree, &groups, note, &mut homes);
    let (mut done, mut gave, mut triggers, mut dirs) =
        (Vec::new(), Gave::new(), Vec::new(), Vec::<PathBuf>::new());
    for (g, r) in groups.iter().zip(ran) {
        done.extend(r.done);
        triggers.extend(r.triggers);
        gave.extend(
            r.why
                .into_iter()
                .map(|w| (w, vec![hs[g.at].commit.clone()])),
        );
        if let Some(d) = g.dir.as_ref().filter(|d| !dirs.contains(d)) {
            dirs.push(d.clone());
        }
    }
    if done.is_empty() {
        return (done, gave, commits, None);
    }
    let mut add = vec!["add".to_owned(), "-A".to_owned(), "--".to_owned()];
    add.extend(
        dirs.iter()
            .chain(homes.iter())
            .map(|d| d.to_string_lossy().into_owned()),
    );
    let add: Vec<&str> = add.iter().map(String::as_str).collect();
    let message = format!("{} ticked ({how})", done.join(", "));
    let committed = git(tree, &add).0 && git(tree, &["commit", "-q", "-m", &message]).0;
    let head = git(tree, &["rev-parse", "HEAD"]).1;
    if !committed {
        let base = git(tree, &["rev-parse", "HEAD"]).1;
        let _ = git(tree, &["reset", "-q", "--hard", base.trim()]);
        gave.push((
            format!(
                "the ticks of {} did not reach {onto}: the tick commit could not be made",
                done.join(", ")
            ),
            every.to_vec(),
        ));
        return (Vec::new(), gave, Vec::new(), None);
    }
    if let Err(e) = push(tree, head.trim()) {
        return (done, gave, commits, Some(e));
    }
    // the fixes' rows are on main: pending no longer
    if let Err(e) = landing::forget(tree, &triggers) {
        gave.push((e, every.to_vec()));
    }
    (done, gave, commits, None)
}

/// The fixes [`settle`] settled for `feature`, once its ticks ran (464 T161): where `all_ticked` is false the fix stays pending for
/// the tick that goes, its rows put back at once, before the next settles (a log not put back said in `why`); else its triggers
/// added to `triggers`, forgotten once the ticks push. Out of [`tick_held`] so a log that cannot be put back is tested (465 T01).
pub(crate) fn after_ticks(
    fix: Option<landing::Settled>,
    all_ticked: bool,
    feature: &str,
    why: &mut Vec<String>,
    triggers: &mut Vec<String>,
) {
    match fix {
        Some(s) if !all_ticked => {
            if let Err(e) = s.undo() {
                why.push(format!("{feature}: {e}"));
            }
        }
        Some(s) => triggers.extend(s.triggers),
        None => {}
    }
}

/// The done row of each round-arbiter tooling fix pending on one of `own` (the group's own tasks and the move's ticks gone, qualified, 468 T167;
/// for feature `dir`, its own or one whose home it is) whose work `tree`'s HEAD holds, written
/// into its home's `arbiter.jsonl` in `tree` (`landing::settle_landing`, `make land`'s, 451 T182); each log written added to `homes`
/// for the tick commit. WHY (464 T161): the direct route (461 T233) and the lane's tick of a hand-in main reached by another route
/// (461 T235) ticked such a task, the tick leaving the fix out as carried, and never wrote the done row - so the fix stood open and
/// refused every later tick of the feature (ask:lane-43-end, pending on 464 T158, 2026-12-01).
fn settle(
    tree: &Path,
    dir: &Path,
    own: &[landing::Ticked],
    homes: &mut Vec<PathBuf>,
) -> Result<landing::Settled, String> {
    let now = l7r_gate_core::record::repo::utc_now();
    let held = &l7r_gate_task::builder_done::holds_at;
    let s = landing::settle_landing(tree, dir, own, &now, held)?;
    for (log, _) in &s.homes {
        if !homes.contains(log) {
            homes.push(log.clone());
        }
    }
    Ok(s)
}

/// The done refs and task branches under `common` that name one of `commits` (463 T155, the runner's `done_refs`), deleted.
pub(crate) fn drop_refs(common: &Path, commits: &[String]) {
    for (name, sha) in crate::runner::run::done_refs(common) {
        if commits.contains(&sha) {
            let _ = git(common, &["update-ref", "-d", &name, &sha]);
        }
    }
}

/// Step 4 (the module's doc): the ticks of the hand-ins `on` the push put on main made at `tree`'s HEAD, committed and pushed; what
/// was ticked, and why any was not.
fn ticks(
    t: &Tier,
    tree: &Path,
    id: &str,
    on: &[&log::HandIn],
    note: &str,
) -> (Vec<String>, Vec<String>) {
    let how = format!("the direct route, {id}");
    let (done, why, commits) = tick_held(tree, on, note, &how, &|tr, c| (t.push)(tr, c));
    if !done.is_empty() {
        drop_refs(t.common, &commits);
    }
    (done, why)
}

/// A PICK'S HAND-INS BY WHERE EACH TASK'S BOX STANDS (468 T278): each of `on` narrowed to the tasks whose box the pick (`tree`'s
/// HEAD) holds, ticked on main, and to those it lacks and `to` holds, ticked on develop ([`on_develop`]) - each list without a
/// hand-in left no task. WHY: a box a spec-only filing put on `develop` (468 T192) is not picked with the blocking change, so its
/// tick on main refused (check-1384, 468 T275: "no open task T275 in tasks.md"); picking the filing too would take onto main
/// commits no tier ran in that place, beside the non-blocking hand-ins between them (T257's measurement there).
fn by_box(tree: &Path, to: &str, on: &[&log::HandIn]) -> (Vec<log::HandIn>, Vec<log::HandIn>) {
    let (mut main, mut develop) = (Vec::new(), Vec::new());
    for h in on {
        let lacks = |t: &String| {
            let (f, id) = l7r_shared::lane_log::own(&h.feature, t);
            let at = |rev: &str| l7r_shared::speckit::tasks::all_text_at(tree, rev, f);
            entry(&at("HEAD"), id).is_none() && entry(&at(to), id).is_some()
        };
        let (off, kept): (Vec<String>, Vec<String>) = h.tasks.iter().cloned().partition(lacks);
        for (tasks, side) in [(kept, &mut main), (off, &mut develop)] {
            if !tasks.is_empty() {
                side.push(log::HandIn {
                    tasks,
                    ..(*h).clone()
                });
            }
        }
    }
    (main, develop)
}

/// THE TICKS OF A PICK'S TASKS MAIN HAS NO BOX FOR (468 T278, [`by_box`]): made in `tree` at `develop`'s tip `to` by the same tick
/// and carried onto `develop` under `staging` ([`ticked_on_develop`]), their done refs dropped; main takes the ticks with the filing
/// at the next develop-to-main batch. What was ticked, and why any was not.
fn on_develop(
    t: &Tier,
    tree: &Path,
    (id, to): (&str, &str),
    on: &[log::HandIn],
) -> (Vec<String>, Vec<String>) {
    if on.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let note = format!(
        "landed on main by the correctness tier's direct route ({id}) without the filing that put its box on develop - ticked on develop {}",
        short(to)
    );
    let how = format!("the direct route, {id}, on develop");
    let on: Vec<&log::HandIn> = on.iter().collect();
    let (done, why, commits) = ticked_on_develop(tree, to, &on, (&note, &how));
    if !done.is_empty() {
        drop_refs(t.common, &commits);
    }
    (done, why)
}

/// The ticks of `on` made in `tree` at `develop`'s tip `to` by the landing's tick, ONE commit (`<what> ticked (<how>)`) carried onto
/// `develop` under `staging` (`fast_track::carried`, as a spec-only filing goes), a swap lost to a filing made again on `develop`'s
/// new tip ([`tick_held_on`]): what was ticked, why any was not, and the commits whose ticks went. The pick's ticks (468 T278) and
/// the promotion's (477 T198, `promoted.rs`).
pub(super) fn ticked_on_develop(
    tree: &Path,
    to: &str,
    on: &[&log::HandIn],
    (note, how): (&str, &str),
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", to]);
    // the tip the carry's swap expects: `to`, then the tip a filing moved develop on to (468 T280)
    let at = std::cell::RefCell::new(to.to_owned());
    let carry = |tr: &Path, c: &str| l7r_gate_land::land::fast_track::carried(tr, &at.borrow(), c);
    let moved = |tr: &Path, base: &str| {
        let tip = moved_to(tr, base, branches::DEVELOP)?;
        at.replace(tip.clone());
        Some(tip)
    };
    let side = Side {
        name: "develop",
        moved: &moved,
    };
    let (done, why, commits) = tick_held_on(tree, on, (note, how), &carry, &side);
    (done, why.into_iter().map(|(w, _)| w).collect(), commits)
}

/// The hand-ins `to` holds that `main` lacks (`git rev-list --topo-order --reverse main..to`, as a develop-to-main batch forms), less
/// those superseded or ejected and those `main` holds by the carried rule, split (WHAT MAIN TAKES): the blocking ones, to pick, and
/// the rest, left for the batch - each in chain order.
fn split<'h>(
    common: &Path,
    tree: &Path,
    (main, to): (&str, &str),
    hand_ins: &'h [log::HandIn],
) -> (Vec<&'h log::HandIn>, Vec<&'h log::HandIn>) {
    let span: Vec<String> = git(
        tree,
        &[
            "rev-list",
            "--topo-order",
            "--reverse",
            &format!("{main}..{to}"),
        ],
    )
    .1
    .lines()
    .map(str::to_owned)
    .collect();
    let on = on_chain(common, &span, hand_ins);
    let names: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = l7r_gate_task::builder_done::held_by(tree, main, &names);
    let blocking: Vec<String> = blocking(tree, to, &span, hand_ins)
        .into_iter()
        .map(|(_, c)| c)
        .collect();
    on.into_iter()
        .filter(|h| !held.contains(&h.commit))
        .partition(|h| blocking.iter().any(|c| log::names(&h.commit, c)))
}

/// `<feature> <tasks>` of each hand-in.
fn named(hs: &[&log::HandIn]) -> Vec<String> {
    hs.iter()
        .map(|h| format!("{} {}", h.feature, h.tasks.join(",")))
        .collect()
}

/// THE BLOCKING CHANGES ALONE (WHAT MAIN TAKES): `tree` detached at `main` and each of `picks` picked onto it in turn by `land`'s
/// `pick_copy`, no box main holds laid again (477 T186) - its new HEAD, or why a pick stopped (aborted, the tree reset).
pub(super) fn pick(tree: &Path, main: &str, picks: &[&log::HandIn]) -> Result<String, String> {
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", main]);
    for h in picks {
        // a box main already holds is not laid again where git's merge would append it (477 T186, `land`'s `pick_copy`)
        if !matches!(pick_copy(tree, &h.commit), Ok(Some(_))) {
            let _ = git(tree, &["cherry-pick", "--abort"]);
            let _ = git(tree, &["reset", "-q", "--hard"]);
            return Err(format!(
                "the blocking change {} ({} {}) does not apply to {MAIN} ({}) without the change(s) develop holds ahead of it",
                short(&h.commit),
                h.feature,
                h.tasks.join(","),
                short(main)
            ));
        }
    }
    Ok(git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned())
}

/// The direct route over `develop`'s move `from` -> `to` of snapshot `id` (the module's doc): true where main was pushed (to `to`, or a pick of its blocking changes).
///
/// # Errors
///
/// A line that could not be written.
pub(super) fn after(t: &Tier, tree: &Path, id: &str, from: &str, to: &str) -> Result<bool, String> {
    let hand_ins = log::hand_ins(&log::lines_of(
        &t.common.join(l7r_shared::builder_queue::LOG),
    ));
    let found = blocking(tree, to, &chain(tree, from, to), &hand_ins);
    if found.is_empty() {
        return Ok(false);
    }
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    let main = branches::tip(tree, MAIN)?.unwrap_or_default();
    let ancestor = |a: &str, b: &str| git(tree, &["merge-base", "--is-ancestor", a, b]).0;
    if !main.is_empty() && ancestor(to, &main) {
        return Ok(false);
    }
    let (picks, left) = if main.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        split(t.common, tree, (&main, to), &hand_ins)
    };
    // main holds every blocking change develop holds that it lacks (picked there by another route): nothing to do
    if !main.is_empty() && picks.is_empty() {
        return Ok(false);
    }
    let tasks: Vec<&str> = found.iter().map(|(t, _)| t.as_str()).collect();
    let mut fields = json!({"id": id, "develop": to, "main": main, "tasks": tasks});
    let refused = |e: String| format!("the push was refused or failed: {e} - left to the batch");
    // what main took, the hand-ins the push put there and the ticks' note
    let pushed = if main.is_empty() {
        Err(format!(
            "{MAIN} names no commit - nothing to fast-forward; left to the batch"
        ))
    } else if left.is_empty() && ancestor(&main, to) {
        let note = format!(
            "landed on main by the correctness tier's direct route ({id}): develop {} fast-forwarded onto main, its checks green",
            short(to)
        );
        let on = on_chain(t.common, &chain(tree, from, to), &hand_ins);
        (t.push)(tree, to)
            .map_err(refused)
            .map(|()| (on, note, false))
    } else {
        fields["left"] = json!(named(&left));
        let note = format!(
            "landed on main by the correctness tier's direct route ({id}): picked onto {MAIN} {} alone from develop {}, its checks green, the change(s) develop holds ahead of it left to the batch",
            short(&main),
            short(to)
        );
        pick(tree, &main, &picks)
            .map_err(|e| format!("{e} - left to the batch"))
            .and_then(|head| {
                fields["picked"] = Value::from(head.as_str());
                (t.push)(tree, &head).map_err(refused)
            })
            .map(|()| (picks, note, true))
    };
    fields["pushed"] = Value::from(pushed.is_ok());
    match &pushed {
        Ok((on, note, picked)) => {
            // a pick's tasks whose box main lacks are ticked on develop (468 T278), after main's ticks and the mirror's refresh
            let (main_on, develop_on) = if *picked {
                by_box(tree, to, on)
            } else {
                (on.iter().map(|h| (*h).clone()).collect(), Vec::new())
            };
            let main_on: Vec<&log::HandIn> = main_on.iter().collect();
            let (ticked, mut why) = ticks(t, tree, id, &main_on, note);
            fields["ticked"] = json!(ticked);
            let refreshed = (t.mirror)(tree);
            fields["mirror"] = Value::from(refreshed.is_ok());
            if let Err(e) = refreshed {
                fields["mirror_why"] = Value::from(e);
            }
            let (carried, also) = on_develop(t, tree, (id, to), &develop_on);
            if !carried.is_empty() {
                fields["carried"] = json!(carried);
            }
            why.extend(also);
            if !why.is_empty() {
                fields["tick_why"] = json!(why);
                let said = format!(
                    "lane: the direct route ({id}) landed on main from develop {}, but not every hand-in's tick: {} - tick each by `make tick F= T= NOTE=`",
                    short(to),
                    why.join("; ")
                );
                line(
                    t.common,
                    "owed",
                    &json!({"id": id, "why": TICK_OWED, "line": said}),
                )?;
            }
        }
        Err(why) => fields["why"] = Value::from(why.as_str()),
    }
    line(t.common, EVENT, &fields)?;
    Ok(pushed.is_ok())
}
