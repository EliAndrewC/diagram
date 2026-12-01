//! THE BATCH RUN (feature 461 T14, plan D5, D6 step 1, D8, D14; data-model.md): the runner's batch step and its resume, plugged into
//! T12's loop ([`super::work`]). A step forms D5's batch ([`crate::batch::form`]) where no batch is open, writes its `batch` line
//! (the changes' full shas, read once, so a later hand-in moves no running batch - D14; a RESUMED batch drops a change a later
//! hand-in superseded, [`resume`], 461 T77), and runs it:
//!
//! 1. the lane's tree brought to `origin/main` (`builder-tree lane`, T13's call through `builder_tree::cli`), its launcher's
//!    `l7r-gate` built there where stale (T54: so a batch that carries nothing leaves the next start no build), and the changes
//!    `origin/main` already holds dropped (a resumed batch whose set was pushed: data-model.md, "Recovery"), with those whose every
//!    task it ticks, read as landed (`log::landed_on`, 461 T79: never run, so never ejected for a first pass's `already ticked`);
//! 2. each change carried onto the tree, oldest first, by `make carry COMMIT=<sha>` in the tree - the lane carries the batch's OWN
//!    shas, where `make land`'s own carry (`carry_done`) would read the done refs afresh and take a hand-in that moved one after the
//!    batch formed; in the lane's linked tree the carry keeps the done refs (451 T404), and the lane deletes them after the push;
//!    one `carry` line;
//! 3. `make land F=<feature> T="<tasks>" NOTE="<the changes' subjects> - landed by the lane, batch <b>"` there - the gate, the ticks
//!    and the push are the landing's own; a set of SEVERAL features' changes (461 T101) is still ONE landing, one gate and one push:
//!    `F="<f1> <f2>"`, each task written with its feature, `T="<f1>:<task> <f2>:<task>"` ([`tokens`]), the first feature's spec the
//!    one the landing's Phase lines are filed under and the attribution reads; a first-pass row names a task as `T=` wrote it, so
//!    two features' tasks of one id are told apart - its output the attempt's own file, `l7r-lane/attempts/<batch>-<n>.log` (D6 step 1,
//!    never overwritten: `n` continues from the batch's `run` lines); one `run` line, and one `push` line where it pushed - exit 0,
//!    or any other with every change on `origin/main` once fetched: the landing's exit 3 (pushed, other sessions' edits merged)
//!    reaches the runner as make's 2, as every failed recipe's does;
//! 4. each landed change's done ref deleted where it still names the batch's sha (`update-ref -d <ref> <sha>`: a later hand-in that
//!    moved it keeps its ref), then the `landed` line and ONE `owed` line, the status `make lane-wait` will print (T20).
//!
//! The environment `make` gets (contracts/lane-cli.md): `SPECIFY_FEATURE` (and its `_DIRECTORY`), `L7R_LANE_BATCH`, and
//! `L7R_LAND_ALONE=1` (the tree is the landing: the variable the checks read a landing's build by, named for the retired
//! `land-alone.sh`) and `SYNC_BACKUP=off`; with the caller's `MSG`, `GUARD`, `T`, `F`, `L7R_GATE_TREE` and make's own `MAKEFLAGS`, `MAKEOVERRIDES`,
//! `MFLAGS` and `MAKELEVEL` removed ([`STRIPPED`]) - a runner a hand-in started inherits `make builder-done`'s, and a variable given
//! on that make's command line reaches a grandchild make through `MAKEFLAGS`. `L7R_FEATURE_DIRECTORY` is removed too (461 T15): the
//! event log's writer files a check's Phase line under that variable's feature before `SPECIFY_FEATURE`'s, so a caller's stale one
//! would file the attempt's lines where the attribution never reads them.
//!
//! A RED ATTEMPT (461 T15, D6 step 2 and "By phase", D7): its output and the gate's Phase lines of its span in the lane's tree are
//! read by [`crate::attribute`]; the `run` line names the red units, an `attribute` line the candidates, and the ejection follows -
//! each change the record places a repair entry of its own (`why` `red`) - written to `l7r-lane/repairs.jsonl` ([`crate::repairs`]) before the change's `eject` line, one `owed` line an entry.
//! The rest runs again as the next attempt on the tree brought to `origin/main` anew; a batch that ejects everything ends with a
//! `landed` line that lands nothing. An ejected change's done ref is kept: its repair's hand-in supersedes it (D7, D14).
//!
//! A BATCH RED ONLY IN WHAT ONE PASS FIXES EJECTS NOTHING (461 T120, [`fixup`]): it waits, open, for its fix-up builder's one commit
//! on `refs/l7r/batch/<id>`, which is its next attempt; the rules above and below are for every other red, read without the
//! one-pass reds a change holds - a halving ejects no change red only in those, before the batch's fix-up (461 T165, [`fixup`]'s doc).
//!
//! A RED THE RECORD CANNOT PLACE IS HALVED (461 T24, D6 step 3; [`crate::halve`]), in place of phase 2's whole-batch ejection: its
//! `attribute` line (`how` `none`) names every change that ran, and each set the halving names runs as an attempt of its own, its own
//! `run` line; a green one pushes at once (its `push` line), a red one is halved again with no `attribute` line, and a change is
//! ejected `red` after its own one-change red run or `inferred` when left last, each its own repair entry naming the attempt its red
//! rests on. Where every red unit names a change and some several (461 T78, D6 step 2), the `attribute` line (`how` `candidates`)
//! names those, the halving runs over them alone and the batch's other changes ride with each set it runs until one is green.
//! A runner killed mid-halving resumes what is left as one attempt (the easier route: the halving starts again from its
//! red). A halving's set whose push fails twice is the batch's `integrate` entry (T19), its changes not yet run left `waiting`.
//!
//! A GREEN ATTEMPT WHOSE PUSH FAILED (461 T19; plan, Risks, "Two writers of main", D7's table): told by the landing's own line
//! ([`PUSH_FAILED`]) in the attempt's output with the set not on `origin/main` once fetched; no attribution runs, and the `run` line
//! is followed by a `push` line with `"failed": true`. The first such failure of a batch (a resumed batch's earlier ones counted
//! from its `push` lines) runs the same set again on the tree brought to the new `origin/main`; the second files the set as ONE
//! repair entry of kind `integrate`, `why` `push`, before its `eject` lines, and ends the batch with its `landed` line and ONE
//! `owed` line, the entry's - never `stopped`.
//!
//! A CARRY THAT STOPS IN CONFLICT (461 T25, D7's table): the lane's tree put back where that carry found it (the pick aborted, the
//! tree reset to its HEAD before it), the change filed as ONE repair entry of kind `integrate`, `why` `conflict`, `units` the
//! conflicting files, `attempt` the carry's own output (`attempts/<batch>-carry-<sha>.log`), then its `eject` line and one `owed`
//! line, and the set's other changes carried and landed; a set whose every carry conflicts runs no landing. A change's carry that
//! fails with no unmerged path, but not on the lane's own tree, is ejected the same way, `why` `carry`, `units` its stop lines. A
//! halving whose set lost a change so ends, the rest run as one (`Run::conflicted`).
//!
//! THE SEAMS LEFT: a carry refused on the lane's own tree ([`CARRY_REFUSED`]) ends the step with an error after its line, and a `make` that cannot
//! start (exit -1, no change's fault) or a first pass that refused with a row naming no change of the batch (461 T15's plan review)
//! after its `owed` line, the batch left OPEN - the runner stops (`error: ...`) rather than form or run again every poll, and the
//! next `make lane-start` resumes it as a new attempt. A refusal BEFORE THE TICKS ([`TICKS`], after a green gate) stops it the same
//! way, never halved or ejected (461 T109, the round arbiter's ruling on `ask:lane-T301`) - but the ledger row's, the batch's first,
//! is answered by the lane: the same set run again once on the tree brought to `origin/main`, carried anew ([`again`], 461 T117).
//!
//! A FIRST-PASS HOLD IS A WAIT (461 T109): the changes a hold names by task leave the set, neither landed nor ejected, a halving under
//! way ends, and the rest run again; the batch ends, so the holding task's own hand-in is not stuck behind it, its `landed` line
//! carrying the hold and one `owed` line a hold naming the waiters and the row's `make land` commands; the runner goes on, and its
//! step puts the waiters off until `origin/main` moves or their recheck is due ([`held`], 461 T123).
//!
//! UNDER THE STAGED SETTING (464 T01, [`snapshot`]): once no hand-in made at `origin` waits, the step's batch is `develop`'s frozen
//! snapshot, landed from its candidate (origin/main with `develop`'s tip merged in) rather than carried; its resume is the snapshot's.
//!
//! THE TRIPWIRE BY TASK (461 T18, `crate::tripwire`): an ejection that pins a task a second time files no repair - the change held by
//! its `eject` line, the arbiter asked, the batch's `stop` line, the runner stopped ([`trip`]) - and each step first files the repair
//! of every hold whose ruling the clone now records ([`file_ruled`]).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use l7r_gate_task::builder_done::{held_by, REFS};
use l7r_shared::guards::event_log_hooks::{log_path_in, now_stamp};
use serde_json::{json, Value};

use crate::attribute::{self, Change, Refusal, Verdict};
use crate::halve::{self, Halving, Next};
use crate::log::{self, Batch, HandIn, World};
use crate::{batch, tree_lock};
use bring::{bring, outrun};

/// What `make` in the lane's tree never inherits from the runner's caller (the module's doc).
pub const STRIPPED: [&str; 11] = [
    "MSG",
    "GUARD",
    "T",
    "F",
    "L7R_GATE_TREE",
    "MAKEFLAGS",
    "MAKEOVERRIDES",
    "MFLAGS",
    "MAKELEVEL",
    "L7R_FEATURE_DIRECTORY",
    super::LOCK_FD,
];
/// The attempts' directory, in the lane's directory.
pub const ATTEMPTS: &str = "attempts";

/// What a batch run reads: the clone's git common directory and the clock (seconds since the epoch), for a run's minutes.
pub struct Lane<'a> {
    pub common: &'a Path,
    pub now: &'a dyn Fn() -> f64,
    /// The environment the gate's event log is found by (`L7R_EVENTS_DIR`), as the landing's own `make` inherits it, and the runner's
    /// build's id is read from (`L7R_GATE_BUILD`, 461 T153): the process's in the runner (`work_cli`'s `env`), a test's own (451
    /// T38: no session's export reaches a test).
    pub env: &'a dyn Fn(&str) -> Option<String>,
    /// Set by a step or a resume that found the tree's tool no longer this runner's build (461 T153, [`outrun`]); the runner's
    /// loop reads it and ends, and the runner replaces itself with the tree's.
    pub moved: &'a std::cell::RefCell<Option<super::Moved>>,
}

impl Lane<'_> {
    /// The clone: the common directory's work tree.
    fn clone_dir(&self) -> PathBuf {
        self.common.parent().unwrap_or(self.common).to_path_buf()
    }

    fn append(&self, event: &str, fields: &Value) -> Result<(), String> {
        log::append(
            self.common,
            &l7r_gate_core::record::repo::utc_now(),
            event,
            fields,
        )
    }
}

/// `git -C dir args`: its exit, stdout and stderr.
fn git(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    l7r_gate_core::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).map_or(
        (None, String::new(), String::new()),
        |o| {
            (
                o.status.code(),
                String::from_utf8_lossy(&o.stdout).into_owned(),
                String::from_utf8_lossy(&o.stderr).into_owned(),
            )
        },
    )
}

/// The done refs' names and commits.
fn done_refs(common: &Path) -> Vec<(String, String)> {
    git(
        common,
        &["for-each-ref", "--format=%(refname) %(objectname)", REFS],
    )
    .1
    .lines()
    .filter_map(|l| l.split_once(' '))
    .map(|(r, s)| (r.to_owned(), s.to_owned()))
    .collect()
}

/// Every hand-in of the pool's log.
fn all_hand_ins(common: &Path) -> Vec<HandIn> {
    log::hand_ins(&log::lines_of(&common.join(l7r_shared::builder_queue::LOG)))
}

/// THE BATCH STEP: where no batch is open, D5's batch formed, its `batch` line written and the batch run; true where one ran.
/// First the lane's tree's lock (461 T113, [`crate::tree_lock`]), tried: a hand landing holding the tree puts the whole step off to
/// the next poll (false), so no batch is formed, no `batch` line sits open and the tree is not brought under it; held, it names the
/// batch it runs for a hand landing's wait to say.
///
/// # Errors
///
/// The run's own (the module's doc), a line that could not be written, or the lock's file that cannot be opened.
pub fn step(l: &Lane) -> Result<bool, String> {
    let pid = std::process::id();
    let who = format!("the lane's runner (pid {pid}), forming a batch");
    let Some(mut held) = tree_lock::take(l.common, &who)? else {
        tree_held(l)?;
        return Ok(false);
    };
    let filed = file_ruled(l)?;
    let lane = log::read(l.common);
    let batches = log::batches(&lane);
    if let Some(open) = batches.iter().find(|b| b.open()) {
        // an open batch is run by its resume alone - but one whose fix-up's commit arrived is taken here (461 T120)
        // ... and one held for its tier review whose reply is recorded (464 T09)
        return Ok(fixup::poll(l, open)? || snapshot::review::poll(l, open)? || filed);
    }
    let named = done_refs(l.common);
    let refs: BTreeSet<String> = named.iter().map(|(_, s)| s.clone()).collect();
    let all = all_hand_ins(l.common);
    let hand_ins = log::on_lane(all.clone(), &refs, &lane);
    let on_main = log::landed_on(&l.clone_dir(), "origin/main", &hand_ins, &lane);
    other_route::at_step(l, &hand_ins, &on_main)?;
    // A HAND-IN READ LANDED WITH NO BATCH (461 T79's plan review): its done ref deleted, as a batch's step 4 deletes a landed change's,
    // so the Stop rule - which asks no rev (`lane_wake`) - reads no waiting hand-in that no batch will ever take
    for (name, sha) in named.iter().filter(|(_, s)| on_main.contains(s)) {
        let _ = git(l.common, &["update-ref", "-d", name, sha]);
    }
    // UNDER THE STAGED SETTING (464 T01, [`snapshot`]): the hand-ins made at `origin` still waiting are landed first as `origin`
    // batches; once none is, the batch is `develop`'s snapshot
    let staged = snapshot::staged(l.common);
    let at_origin = if staged {
        snapshot::at_origin(l.common, &hand_ins)
    } else {
        hand_ins.clone()
    };
    // A HELD CHANGE PUT OFF (461 T123, [`held`]): formed again only once origin/main moves or its recheck is due
    let off = held::put_off(l, &lane);
    let at_origin: Vec<HandIn> = at_origin
        .into_iter()
        .filter(|h| !off.contains(&h.commit))
        .collect();
    let w = World {
        hand_ins: &at_origin,
        all: &all,
        on_main: &on_main,
        log: &lane,
        batches: &batches,
    };
    let picked: Vec<HandIn> = batch::form(&w, batch::LANE_MAX)
        .into_iter()
        .cloned()
        .collect();
    if picked.is_empty() {
        if staged {
            held.name(&format!(
                "the lane's snapshot of develop (runner pid {pid})"
            ));
            return Ok(snapshot::step(l, &hand_ins, &all, &on_main, &lane)? || filed);
        }
        return Ok(filed);
    }
    let id = batch::next_id(&lane);
    if outrun(l, &id)? {
        return Ok(filed);
    }
    let shas: Vec<&str> = picked.iter().map(|h| h.commit.as_str()).collect();
    l.append("batch", &json!({"batch": id, "changes": shas}))?;
    held.name(&format!("the lane's batch {id} (runner pid {pid})"));
    run_batch(l, &id, &picked)?;
    Ok(true)
}

/// THE STEP PUT OFF BY ANOTHER HOLDER OF THE TREE (461 T116): a `tree-held` line naming it, once a holding - none where the log's last
/// `tree-held`, `batch` or `start` line is a `tree-held` naming the same holder - so `lane.jsonl` says why a hand-in waits.
fn tree_held(l: &Lane) -> Result<(), String> {
    let holder = tree_lock::holder(l.common);
    let lane = log::read(l.common);
    let marks = ["tree-held", "batch", "start"];
    let last = lane
        .iter()
        .rev()
        .find(|x| marks.iter().any(|m| x["event"] == *m));
    if last.is_some_and(|x| x["event"] == "tree-held" && x["holder"] == holder.as_str()) {
        return Ok(());
    }
    l.append("tree-held", &json!({"holder": holder}))
}

/// RECOVERY's run (data-model.md): the open batch `b` of a killed or stopped runner, its `remaining` changes run as a new attempt on
/// the tree brought to `origin/main` again - once the lane's tree's lock is had (461 T113): WAITED for, not tried, as the batch is
/// open and only this resume runs it (the step passes an open batch by) - but a change a later hand-in of its task superseded
/// (`log::superseded`, 461 T77), dropped from the batch: that hand-in is the fix that answers the stop, and the next batch takes it.
/// A batch left with none ends with its `landed` line, nothing landed (462-2 ran 0075e5fa37 three times more after cf6a3887ee
/// superseded it, 2026-11-28).
///
/// # Errors
///
/// A remaining change no hand-in of the pool's log names, the run's own, or the lock's file that cannot be opened.
pub fn resume(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    let who = format!(
        "the lane's batch {}, resumed (runner pid {})",
        b.id,
        std::process::id()
    );
    if fixup::waits(l, b) || snapshot::review::waits(l.common, b) {
        return Ok(());
    }
    let _held = tree_lock::wait(l.common, &who)?;
    if outrun(l, &b.id)? {
        return Ok(());
    }
    again(l, b, remaining)
}

/// [`resume`]'s run, the lane's tree's lock the caller's: the batch's `remaining` changes found in the pool's log and run.
fn again(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    if snapshot::is_snapshot(b) {
        return snapshot::again(l, b, remaining);
    }
    let all = all_hand_ins(l.common);
    let changes = remaining
        .iter()
        .map(|c| {
            all.iter()
                .find(|h| log::names(&h.commit, c))
                .cloned()
                .ok_or_else(|| {
                    format!(
                        "lane: batch {}'s change {c} is no hand-in of the pool's log",
                        b.id
                    )
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let changes: Vec<HandIn> = changes
        .into_iter()
        .filter(|h| !log::superseded(h, &all))
        .collect();
    run_batch(l, &b.id, &changes)
}

/// The short sha a `run` or `push` line's `set` holds.
fn short(sha: &str) -> String {
    sha.chars().take(10).collect()
}

/// A command in the lane's tree, its environment as the module's doc says.
fn in_tree(tree: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut c = Command::new("make");
    c.args(args).current_dir(tree).stdin(Stdio::null());
    for k in STRIPPED {
        c.env_remove(k);
    }
    c.envs(env.iter().copied());
    c
}

/// The batch `id` of `changes` (of any features, 461 T101) run on the lane's tree (the module's doc, steps 1-4): attempts until every change is
/// landed or ejected - a red attempt the record places ejecting its changes and the rest run again on the tree brought to
/// `origin/main` anew; one it cannot place halved ([`crate::halve`], 461 T24), each set its halving names run as an attempt of its
/// own, a green one pushed at once. Every red ejects a change or narrows a halving - or, once on one content of the tree, runs its
/// set again for a suite that passed alone ([`flaky`], 461 T125) - so the loop ends.
fn run_batch(l: &Lane, id: &str, changes: &[HandIn]) -> Result<(), String> {
    let mut b = Run {
        left: changes.to_vec(),
        landed: Vec::new(),
        halving: None,
        tree: PathBuf::new(),
        waited: Vec::new(),
        holds: (Vec::new(), Vec::new(), String::new()),
        fix: fixup::Fix::read(l, id),
    };
    let earlier = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|x| x.id == id)
        .map_or(Vec::new(), |x| x.lines);
    let mut runs = earlier.iter().filter(|x| x["event"] == "run").count();
    // a resumed batch's failed pushes count (461 T19): the batch runs again ONCE after a failed push, whichever runner ran it
    let mut push_failures = earlier
        .iter()
        .filter(|x| x["event"] == "push" && x["failed"] == true)
        .count();
    // the batch's one `owed` line where an `integrate` repair ended it, in place of the landed line's
    let mut said: Option<String> = None;
    while let Some(set) = b.next_set(l, id)? {
        let tree = bring(l, id)?;
        b.tree.clone_from(&tree);
        let shas: Vec<String> = set.iter().map(|h| h.commit.clone()).collect();
        let on_main = log::landed_on(&tree, "HEAD", &set, &log::read(l.common));
        other_route::tick(l, &tree, id, &set, &on_main)?;
        // read landed ONCE: a halving asks again for a change read landed beside a red sibling (repair r11 of 461 T77/T79)
        let fresh = |s: &&String| on_main.contains(*s) && !b.landed.contains(*s);
        let fresh: Vec<String> = shas.iter().filter(fresh).cloned().collect();
        b.landed.extend(fresh);
        b.left.retain(|h| !on_main.contains(&h.commit));
        let todo: Vec<&HandIn> = set
            .iter()
            .filter(|h| !on_main.contains(&h.commit))
            .collect();
        if todo.is_empty() {
            // a halving's set wholly landed before its run (461 T79): dropped, or the halving answers the same set again forever
            // (repair r5: told only after a carry, where a lost carry has already ended the halving, it never was - batch 461-4's
            // coverage run hung 4 h 32 min on this loop)
            if let Some((h, _, _)) = b.halving.as_mut() {
                h.landed();
            }
            continue;
        }
        // a change whose carry stopped in conflict is ejected by the carry (461 T25); the rest goes on, and a halving whose set lost
        // one ends - its knowledge of that set is moot - the rest run as one
        let carried = carry(l, id, &tree, &todo)?;
        if carried.len() < todo.len() {
            b.conflicted(&todo, &carried);
        }
        let todo = carried;
        if todo.is_empty() {
            continue;
        }
        b.fix.top(l, id, &tree)?;
        runs += 1;
        match land(l, id, &tree, &todo, (runs, b.halving.is_some()))? {
            Attempt::Pushed => b.pushed(&todo, runs),
            // THE LEDGER ROW'S REFUSAL BEFORE THE TICKS (461 T117): the set runs again, as a failed push's first time does; A GATE
            // THE TREE'S LOCK REFUSED (464 T88, [`gate_lock`]): its holder waited out, the same set runs again
            Attempt::Again | Attempt::Waited => {}
            // THE PUSH FAILED AFTER A GREEN GATE (461 T19; plan, Risks, "Two writers of main"): the first time, the same set runs again
            // on the tree brought to the new `origin/main` (a halving asks the same set again, its result not recorded); the second,
            // the set is one `integrate` repair and the batch ends, a halving's changes not yet run left `waiting` for the next batch
            Attempt::PushFailed { line, attempt } => {
                push_failures += 1;
                if push_failures >= 2 {
                    said = Some(integrate(l, id, &tree, &todo, &line, &attempt)?);
                    break;
                }
            }
            Attempt::Held {
                waiting,
                rows,
                commands,
                attempt,
            } => b.held(&todo, &waiting, rows, commands, attempt),
            Attempt::Refused(out, named) => b.refused(l, id, &tree, &todo, &out, &named)?,
            Attempt::Red(out) => flaky::red(l, id, &tree, &todo, out, &mut b)?,
            // a snapshot batch's alone (`unowned::read`), so never met here: the batch ends
            Attempt::Unowned(line) => {
                said = line;
                break;
            }
        }
    }
    if b.fix.waiting {
        return Ok(());
    }
    fixup::ended(l, id);
    let hold = held::record(l, &log::read(l.common), &b);
    ended_batch(l, id, changes, &b.landed, said, runs, hold.as_ref())?;
    hold.map_or(Ok(()), |h| held::say(l, id, &b, &h))
}

/// A batch's run in progress: the changes neither landed nor ejected, those landed, and the halving under way.
struct Run {
    left: Vec<HandIn>,
    landed: Vec<String>,
    /// The halving, its changes (the indices it names) and each red attempt it read, by its number.
    halving: Option<(Halving, Vec<HandIn>, Vec<Redden>)>,
    /// The lane's tree as the last attempt left it, where a halving's ejection asks the round arbiter (461 T18).
    tree: PathBuf,
    /// The changes a hold left waiting (461 T109), with the hold's rows, commands and attempt file, said at the batch's end ([`held`]).
    waited: Vec<HandIn>,
    holds: (Vec<String>, Vec<String>, String),
    /// The batch's fix-up (461 T120, [`fixup`]).
    fix: fixup::Fix,
}

impl Run {
    /// The next set to run: the halving's (its ejections made on the way), else every change left; none once all are landed or
    /// ejected.
    fn next_set(&mut self, l: &Lane, id: &str) -> Result<Option<Vec<HandIn>>, String> {
        if self.fix.waiting {
            return Ok(None);
        }
        while let Some((h, pool, reds)) = self.halving.as_mut() {
            match h.advance() {
                Next::Run(ix) => return Ok(Some(ix.iter().map(|&i| pool[i].clone()).collect())),
                Next::Eject { change, why, at } => {
                    let h = &pool[change];
                    let red = reds.iter().find(|r| r.n == at).unwrap_or(&reds[0]);
                    let group: Group = (vec![h], red.units.clone(), why.as_str());
                    let out = file_groups(l, id, &self.tree, red, &[group])?;
                    self.left.retain(|x| !out.contains(&x.commit));
                }
                Next::Done => self.halving = None,
            }
        }
        Ok((!self.left.is_empty()).then(|| self.left.clone()))
    }

    /// A set some of whose carries stopped in conflict (461 T25): those of `todo` not `carried` leave the batch (ejected by the
    /// carry), and a halving under way ends - the set it asked for no longer runs as asked, and a result recorded for the survivors
    /// would be read as the whole set's - so the rest run as one, a red of theirs read afresh (the easier route).
    fn conflicted(&mut self, todo: &[&HandIn], carried: &[&HandIn]) {
        let gone = |h: &HandIn| {
            todo.iter().any(|t| t.commit == h.commit)
                && !carried.iter().any(|c| c.commit == h.commit)
        };
        self.left.retain(|h| !gone(h));
        self.halving = None;
    }

    /// A set a hold refused (461 T109): its held changes leave the batch, neither landed nor ejected, so they read `waiting` once it
    /// ends; a halving under way ends, as at a conflict (its set no longer runs as asked), and the rest run as one.
    fn held(
        &mut self,
        todo: &[&HandIn],
        waiting: &[usize],
        rows: Vec<String>,
        commands: Vec<String>,
        attempt: String,
    ) {
        let out: Vec<HandIn> = waiting.iter().map(|&i| todo[i].clone()).collect();
        self.left
            .retain(|h| !out.iter().any(|o| o.commit == h.commit));
        self.waited.extend(out);
        self.holds = (rows, commands, attempt);
        self.halving = None;
    }

    /// A set first-pass rows refused, naming changes of it (461 T109): each change named routed as a repair entry of its own, `why`
    /// `refusal`, its rows whole - no pin - and a halving under way ended, as at a hold.
    fn refused(
        &mut self,
        l: &Lane,
        id: &str,
        tree: &Path,
        todo: &[&HandIn],
        out: &Redden,
        named: &[(usize, Vec<String>)],
    ) -> Result<(), String> {
        let groups: Vec<Group> = named
            .iter()
            .map(|(i, rows)| (vec![todo[*i]], rows.clone(), REFUSAL))
            .collect();
        let gone = file_groups(l, id, tree, out, &groups)?;
        self.left.retain(|h| !gone.contains(&h.commit));
        self.halving = None;
        Ok(())
    }

    /// A pushed set: landed, and a halving told it was green.
    fn pushed(&mut self, todo: &[&HandIn], n: usize) {
        self.landed.extend(todo.iter().map(|h| h.commit.clone()));
        self.left
            .retain(|h| !todo.iter().any(|t| t.commit == h.commit));
        if let Some((h, _, _)) = self.halving.as_mut() {
            h.record(true, n);
        }
    }

    /// A red set: a halving told it (461 T24: a red half is halved again, its record not read again); else the record read -
    /// placed changes ejected and the rest run again, a refusal's named changes ejected as one entry (461 T15), and a red it
    /// cannot place halved over every change that ran.
    fn red(
        &mut self,
        l: &Lane,
        id: &str,
        tree: &Path,
        todo: &[&HandIn],
        out: Redden,
    ) -> Result<(), String> {
        if let Some((h, _, reds)) = self.halving.as_mut() {
            // red only in one-pass reds placed on its changes, before the batch's fix-up: read green, its changes kept (461 T165 (d))
            h.record(!self.fix.spent && fixup::held(&out), out.n);
            reds.push(out);
            return Ok(());
        }
        let Verdict::Placed(placed) = &out.verdict else {
            // the candidates a red unit names halved, the others riding (461 T78); else every change that ran
            let (named, how) = match &out.verdict {
                Verdict::Candidates(c) => (c.clone(), "candidates"),
                _ => ((0..todo.len()).collect(), "none"),
            };
            let riders: Vec<usize> = (0..todo.len()).filter(|i| !named.contains(i)).collect();
            let candidates: Vec<&str> = named.iter().map(|&i| todo[i].commit.as_str()).collect();
            l.append(
                "attribute",
                &json!({"batch": id, "candidates": candidates, "how": how}),
            )?;
            let pool: Vec<HandIn> = todo.iter().map(|&h| h.clone()).collect();
            let halving = Halving::narrowed(named, riders, out.n, halve::LANE_RETRY);
            self.halving = Some((halving, pool, vec![out]));
            return Ok(());
        };
        let ejected = eject(l, id, tree, todo, &out, placed)?;
        self.left.retain(|h| !ejected.contains(&h.commit));
        Ok(())
    }
}

/// Step 2: each of `todo` carried onto `tree`, oldest first, by `make carry COMMIT=`; one `carry` line, its `conflict` the paths of
/// every change ejected. A CARRY THAT STOPS IN CONFLICT (461 T25, D7's table): the tree put back where that carry found it, then the
/// change ejected by [`conflicted`] and the next carried - the changes carried, returned; a carry that failed with no unmerged path
/// (its verified end failed) is ejected the same way, `why` `carry`. One on the lane's own tree (a `make` that could not start, the
/// carry's [`CARRY_REFUSED`]) names no change: the step's error after its line, the batch left open.
fn carry<'h>(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&'h HandIn],
) -> Result<Vec<&'h HandIn>, String> {
    let mut carried = Vec::new();
    let mut conflicts: Vec<String> = Vec::new();
    for h in todo {
        let before = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
        let arg = format!("COMMIT={}", h.commit);
        // a make that cannot be started is a carry that stopped (exit -1), its line written as any other's
        let (code, out, err) =
            outcome(in_tree(tree, &["--no-print-directory", "carry", &arg], &[]).output());
        if code == 0 {
            carried.push(*h);
            continue;
        }
        let conflict: Vec<String> = git(tree, &["diff", "--name-only", "--diff-filter=U"])
            .1
            .lines()
            .map(str::to_owned)
            .collect();
        let output = format!("{out}{err}");
        // THE LANE'S OWN STOP (461 T25 Decision 4): a make that could not start, or the carry's refusal of a tree holding unfinished
        // work before it picked anything, names no change - the runner stops with the batch open; any other failure of this one
        // change's carry is its own and ejects it
        if conflict.is_empty() && (code == -1 || output.contains(CARRY_REFUSED)) {
            l.append("carry", &json!({"batch": id, "code": code, "conflict": []}))?;
            return Err(format!(
                "lane: batch {id}: the carry of {} stopped (exit {code}) on the lane's own tree, no change named - the batch stays open, resumed at the next make lane-start: {}",
                short(&h.commit),
                err.trim()
            ));
        }
        // the tree put back BEFORE any line is written: a runner killed after it leaves no conflict markers for the next start's build
        // (T55 resets only after a carry line with a code not 0, which this path never writes); the reset, not the abort alone, since
        // the real carry resolves some paths by rule before it stops
        let _ = git(tree, &["cherry-pick", "--abort"]);
        let _ = git(tree, &["reset", "-q", "--hard", &before]);
        conflicted(l, id, tree, h, &conflict, &output)?;
        conflicts.extend(conflict);
    }
    l.append(
        "carry",
        &json!({"batch": id, "code": 0, "conflict": conflicts}),
    )?;
    Ok(carried)
}

/// The feature's spec directory's name in `tree`, as a repair entry names its feature.
fn spec_of(tree: &Path, id: &str, feature: &str) -> Result<String, String> {
    l7r_gate_task::tick::spec_dir(tree, feature)
        .and_then(|d| Some(d.file_name()?.to_string_lossy().into_owned()))
        .ok_or_else(|| {
            format!(
                "lane: batch {id}: no single specs/{feature}-* directory in the lane's tree {}",
                tree.display()
            )
        })
}

/// Whether `origin/main`, fetched, holds every one of `shas` (Recovery's rule): how a landing whose `make` did not end 0 is read -
/// GNU make ends 2 for any recipe that failed, so the landing's own exit 3 (pushed, other sessions' edits merged) arrives as 2.
/// EJECTED BEFORE LANDED (461 T136, plan D21's table): held by the ref and not ejected (`lane_log::less_ejected`, over `log`, the
/// lane's) - under the staged setting an ejected change and its revert both reach main.
fn on_origin(tree: &Path, shas: &[&str], log: &[Value]) -> bool {
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    let wanted: Vec<String> = shas.iter().map(|s| (*s).to_owned()).collect();
    let held = held_by(tree, "refs/remotes/origin/main", &wanted);
    l7r_shared::lane_log::less_ejected(held, log).len() == wanted.len()
}

/// The carry's own line where the lane's tree held unfinished work before it picked anything (`land/carry.rs`'s `carry: refused -
/// nothing carried; <tree> holds unfinished work`): the lane's stop, not the change's (461 T25 Decision 4).
pub const CARRY_REFUSED: &str = "carry: refused - nothing carried";

/// The landing's own line for a push that failed after a green gate (`land.rs`'s `land: the push failed (exit <rc>) - ...`), read
/// from the attempt's output as the suites' and the first pass's lines are (461 T19).
pub const PUSH_FAILED: &str = "land: the push failed (exit ";

/// The landing's own line for a refusal after a green gate, before anything is ticked (`land.rs`: the ledger refusal and the writer
/// refusal), read from the attempt's output as [`PUSH_FAILED`] is (461 T109; the round arbiter's ruling on `ask:lane-T301`).
pub const TICKS: &str = "land: refused before the ticks - ";

/// How an attempt ended (step 3).
enum Attempt {
    /// Refused by a first-pass hold (461 T109): the changes held, by their indices in the set, the hold's rows, the `make land`
    /// commands they name, and the attempt file.
    Held {
        waiting: Vec<usize>,
        rows: Vec<String>,
        commands: Vec<String>,
        attempt: String,
    },
    /// Its gate green, refused before the ticks on the ledger row's refusal, the batch's first (461 T117, [`again`]), or a spec row
    /// `staging` fixed taken onto the candidate (465 T11, [`spec_taken`]): the same set run again on the tree brought anew.
    Again,
    /// Its `make done` refused by the tree's gate lock while another live gate held it (464 T88, [`gate_lock`]): that gate waited
    /// out, the same set run again - no red, nothing halved or ejected.
    Waited,
    /// Its push went out.
    Pushed,
    /// Its gate green, its push failed: the landing's [`PUSH_FAILED`] line and the attempt file.
    PushFailed { line: String, attempt: String },
    /// Refused by first-pass rows each naming changes of the set (461 T109): the attempt, and each change named with its rows whole.
    Refused(Redden, Vec<(usize, Vec<String>)>),
    /// Red, for its ejection.
    Red(Redden),
    /// Refused on files no change holds (468 T11, [`unowned`]): the batch ends, its one `owed` line (none where said already).
    Unowned(Option<String>),
}

/// A red attempt, as its ejection reads it.
struct Redden {
    n: usize,
    attempt: String,
    units: Vec<String>,
    /// Those of `units` one pass of a fix-up builder fixes (461 T120, `attribute::Red::one_pass`).
    one_pass: Vec<String>,
    verdict: Verdict,
    /// The tier review's units of `units` (464 T20, T32: a red review the snapshot gated alone, `snapshot::review`), each with the
    /// index among the set of the change its finding names, where the set holds it; empty outside a red review.
    review: Vec<(Option<usize>, String)>,
    /// Those of `units` the batch's fix-up's own delta names and no change does, and the first-pass rows naming a file of it (461
    /// T156, T168, `fixup::own`).
    own: Vec<String>,
    /// The verdict on the reds no fix-up answers alone (461 T165, `fixup::stray`).
    stray: Verdict,
}

/// The landing's `NOTE=`: the subjects of `shas` in `tree`, and the batch `id`.
fn note_of(tree: &Path, id: &str, shas: &[&str]) -> String {
    let mut args = vec!["log", "--no-walk=unsorted", "--format=%s"];
    args.extend(shas.iter().copied());
    let subjects: Vec<String> = git(tree, &args).1.lines().map(str::to_owned).collect();
    format!(
        "NOTE={} - landed by the lane, batch {id}",
        subjects.join("; ")
    )
}

/// Attempt `n`'s own file of batch `id`, created: its path and two handles on it, the landing's stdout and stderr.
fn attempt_file(
    l: &Lane,
    id: &str,
    n: usize,
) -> Result<(PathBuf, std::fs::File, std::fs::File), String> {
    let attempt = l
        .common
        .join(log::DIR)
        .join(ATTEMPTS)
        .join(format!("{id}-{n}.log"));
    let (file, err) = std::fs::create_dir_all(attempt.parent().unwrap_or(l.common))
        .and_then(|()| std::fs::File::create(&attempt))
        .and_then(|f| Ok((f.try_clone()?, f)))
        .map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    Ok((attempt, file, err))
}

/// Step 3: `make land` in `tree` over `todo`, attempt `n`; its `run` line, and its `push` line where it pushed, or where its push
/// failed after a green gate (`"failed": true`, 461 T19: no red to read, so no attribution); a red attempt read against the gate's
/// record (`attribute`, T15) and handed back for its ejection.
fn land(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    (n, halving): (usize, bool),
) -> Result<Attempt, String> {
    // the run's own minutes, from here: the batch's are their sum (`ended_batch`, 461 T99)
    let began = (l.now)();
    let args = LandArgs::of(tree, id, todo)?;
    let (spec, mixed) = (args.spec.as_str(), args.mixed);
    let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let (attempt, file, err) = attempt_file(l, id, n)?;
    let t0 = now_stamp(SystemTime::now());
    let status = args
        .command(tree, id, &[])
        .stdout(file)
        .stderr(err)
        .status();
    let t1 = now_stamp(SystemTime::now());
    // a make that cannot be started, or one killed, is exit -1: no change's fault, so nothing is ejected - the runner stops, the batch
    // open
    let code = status.map_or(-1, |s| s.code().unwrap_or(-1));
    let set: Vec<String> = shas.iter().map(|s| short(s)).collect();
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let at = attempt.to_string_lossy().into_owned();
    let pushed = code == 0 || on_origin(tree, &shas, &log::read(l.common));
    let output = std::fs::read_to_string(&attempt).unwrap_or_default();
    let push_failed = (!pushed && code != -1)
        .then(|| output.lines().find(|x| x.contains(PUSH_FAILED)))
        .flatten()
        .map(|x| x.trim().to_owned());
    // the gate lock's refusal is no red (464 T88): read before the reds, which it would leave placed on no change
    let lock = (!pushed && code != -1 && push_failed.is_none())
        .then(|| gate_lock::refusal(&output))
        .flatten();
    let red = (!pushed && code != -1 && push_failed.is_none() && lock.is_none()).then(|| {
        let events = log::lines_of(&log_path_in(tree, spec, l.env));
        let reds = attribute::reds(&events, (&t0, &t1), tree, &output);
        let changes: Vec<Change> = todo.iter().map(|h| change_of(tree, h, mixed)).collect();
        let verdict = attribute::attribute(&reds, &changes);
        let refused = attribute::refusal(&reds, &changes);
        let one_pass = fixup::one_pass(&reds);
        let own = fixup::own(l, id, tree, &reds, &changes);
        let stray = fixup::stray(&reds, &changes);
        let units = reds.into_iter().map(|r| r.unit).collect::<Vec<_>>();
        ((units, one_pass, own, stray), verdict, refused)
    });
    let units = red.as_ref().map_or(Vec::new(), |(u, _, _)| u.0.clone());
    l.append(
        "run",
        &json!({"batch": id, "n": n, "set": set, "code": code, "minutes": minutes, "attempt": at, "red": units}),
    )?;
    if pushed {
        l.append("push", &json!({"batch": id, "set": set, "code": code}))?;
        return Ok(Attempt::Pushed);
    }
    if let Some(line) = push_failed {
        l.append(
            "push",
            &json!({"batch": id, "set": set, "code": code, "failed": true}),
        )?;
        return Ok(Attempt::PushFailed { line, attempt: at });
    }
    if let Some(line) = lock {
        return gate_lock::wait(l, id, n, tree, line, &at).map(|()| Attempt::Waited);
    }
    let Some(((units, one_pass, own, stray), verdict, refused)) = red else {
        return stopped(
            l,
            id,
            format!("lane: batch {id}: make land ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}"),
        );
    };
    read_refusal(
        l,
        (id, tree),
        (n, halving),
        &output,
        refused,
        Redden {
            n,
            attempt: at,
            units,
            one_pass,
            verdict,
            review: Vec::new(),
            own,
            stray,
        },
    )
}

/// `make land`'s arguments over `todo`, as step 3 runs it in `tree` (and the snapshot's gated attempt its first pass, 464 T67).
struct LandArgs {
    /// The filing feature's spec directory's name: every feature of the set has its spec directory in the tree, asked before
    /// anything runs; the first is the filing feature.
    spec: String,
    /// The set holds several features' changes (461 T101).
    mixed: bool,
    f_arg: String,
    t_arg: String,
    note: String,
}

impl LandArgs {
    fn of(tree: &Path, id: &str, todo: &[&HandIn]) -> Result<Self, String> {
        // the features and tasks it ticks, each hand-in's its message completes (461 T250): the first feature is the filing one
        let (features, mixed, tasks) = ticked(tree, todo);
        let specs = features
            .iter()
            .map(|f| spec_of(tree, id, f))
            .collect::<Result<Vec<_>, _>>()?;
        let shas: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
        Ok(Self {
            spec: specs.into_iter().next().unwrap_or_default(),
            mixed,
            f_arg: format!("F={}", features.join(" ")),
            t_arg: format!("T={}", tasks.join(" ")),
            note: note_of(tree, id, &shas),
        })
    }

    /// `make land` in `tree` for batch `id`, its environment the module's doc's and `more`.
    fn command(&self, tree: &Path, id: &str, more: &[(&str, &str)]) -> Command {
        let spec_dir = format!("specs/{}", self.spec);
        let mut env = vec![
            ("SPECIFY_FEATURE", self.spec.as_str()),
            ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
            ("L7R_LANE_BATCH", id),
            ("L7R_LAND_ALONE", "1"),
            ("SYNC_BACKUP", "off"),
        ];
        env.extend(more.iter().copied());
        let args = [
            "--no-print-directory",
            "land",
            &self.f_arg,
            &self.t_arg,
            &self.note,
        ];
        in_tree(tree, &args, &env)
    }
}

/// A red attempt's first-pass refusal and its landing's output read for the road it takes (the module's doc, 461 T15, T109): the
/// runner stopped, a hold's wait, a refusal routed, or a red for its ejection.
fn read_refusal(
    l: &Lane,
    (id, tree): (&str, &Path),
    (n, halving): (usize, bool),
    output: &str,
    refused: Refusal,
    red: Redden,
) -> Result<Attempt, String> {
    let at = red.attempt.clone();
    // A FIRST-PASS ROW OVER THE FIX-UP'S OWN DELTA IS THE FIX-UP'S (461 T168, `fixup`'s doc): read as its red, which drops it and runs
    // the set again (`flaky::red`), before any row is routed to a change or stops the runner
    if !matches!(refused, Refusal::None)
        && red.own.iter().any(|u| u.starts_with(attribute::ROW_UNIT))
    {
        return Ok(Attempt::Red(red));
    }
    // A FIRST-PASS REFUSAL NAMING NO CHANGE EJECTS NOTHING (461 T15's plan review, round 1): a lock or an owed round is no change's
    // fault and refuses their repairs again - and every half a halving ran, so halving it would eject every change one by one (461
    // T24) - so the runner stops with the batch open, as at exit -1; a hold waits, and a refusal whose rows name changes routes them
    // (461 T109, below)
    if let Refusal::Unnamed(rows) = &refused {
        // ... but a spec or archive row `staging` has fixed since the snapshot is taken from it, the attempt run again (465 T11)
        if spec_taken::took(l, id, tree, rows)? {
            return Ok(Attempt::Again);
        }
        // ... and a bisection's prefix refused on a spec row a later commit of the batch fixed is no red of it: read as a refusal
        // naming no change, which the bisection gates alone and never pushes (465 T16, lane-53's finding f88)
        if spec_taken::fixed_later(l, id, tree, rows) {
            return Ok(Attempt::Refused(red, Vec::new()));
        }
        // ... and a refusal a fix-up can fix is the batch's one fix-up's (462 T627, [`fixup::refused`])
        if !halving && fixup::refused(l, id, rows, &red) {
            return Ok(Attempt::Red(red));
        }
        // ... and one on files no change holds ends a snapshot batch, naming each and its owner (468 T11, [`unowned`]), else stops
        return unowned::read(l, (id, tree), (n, halving), rows, (output, &at));
    }
    // A HOLD IS A WAIT (461 T109): the changes it holds wait for the task holding them to land, the rest run again
    if let Refusal::Held {
        rows,
        commands,
        waiting,
    } = refused
    {
        return Ok(Attempt::Held {
            waiting,
            rows,
            commands,
            attempt: at,
        });
    }
    // A REFUSAL BEFORE THE TICKS IS BOOKKEEPING (461 T109, T117; the round arbiter's ruling on `ask:lane-T301`): its gate ran green, so
    // it is no change's red - never halved, ejected or pinned; the ledger row's is run again once on main taken anew, any other stops
    // the runner with the batch open ([`again`])
    if let Some(line) = output.lines().find(|x| x.contains(TICKS)) {
        return again::before_ticks(l, id, n, line.trim(), &at);
    }
    // A FIRST-PASS ROW NAMING ITS CHANGE IS ROUTED, NOT RED (461 T109; the round arbiter's ruling on `ask:lane-T301`, batch 462-10's
    // r15): each change any row names ejected `refusal` with those rows whole, their commands its builder's answer - never halved,
    // never a pin; a row naming several changes routes each (the algorithmically easier route: a refusal is no judgment of the
    // code, and a change it names wrongly answers it by handing in again, at no pin)
    if let Refusal::Named(named) = refused {
        return Ok(Attempt::Refused(red, named));
    }
    Ok(Attempt::Red(red))
}

/// The runner stopped with batch `id` open: its own `owed` line, `"stopped": true` so no death line follows it (`wake::dead`), and
/// the line as the step's error.
fn stopped<T>(l: &Lane, id: &str, line: String) -> Result<T, String> {
    l.append(
        "owed",
        &json!({"batch": id, crate::wake::STOPPED: true, "line": line}),
    )?;
    Err(line)
}

mod again;
mod bring;
mod eject;
pub(crate) mod fixup;
mod flaky;
mod gate_lock;
mod held;
mod landed;
mod names;
mod other_route;
pub(crate) mod snapshot;
mod spec_taken;
mod unowned;
pub(crate) use eject::ask_in;
use eject::{conflicted, eject, file_groups, file_ruled, integrate, outcome, Group, REFUSAL};
pub(crate) use fixup::holds as fixup_holds;
pub use fixup::REF as BATCH_REF;
use landed::ended_batch;
pub(crate) use landed::landed_line;
use names::{change_of, features, mixed, named, ticked, tokens};

#[cfg(test)]
mod tests;
