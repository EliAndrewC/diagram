// The run of a batch. The step that forms or resumes a batch and drives this run is in `rust/gate/crates/lane_snapshot/src/run.rs`;
// so is the snapshot batch, `develop`'s frozen tip landed whole and not change by change, whose parts read here are
// [`snapshot_base`]. An `origin` batch, of hand-ins whose `done` lines name no `staged` base, runs as follows:
//
// 1. The lane's tree is brought to `origin/main` and its tool built there ([`bring`]). The changes main already holds are dropped,
//    as when a killed runner's set was already pushed. So are those whose every task main ticks: they are read as landed
//    (`log::landed_on`), since main has their work from another commit and there is nothing left to run.
// 2. Each change is carried onto the tree, oldest first, by `make carry COMMIT=<sha>` there, and one `carry` line written
//    ([`carry`]). The lane carries the batch's own shas, because `make land`'s own carry (`carry_done`) reads the done refs afresh
//    and would take a hand-in that moved one after the batch formed.
// 3. `make land F=<feature> T="<tasks>" NOTE="<the changes' subjects> - landed by the lane, batch <b>"` runs there ([`attempt`]);
//    the gate and the push are the landing's own. A set of several features' changes is still one landing, one gate and one push:
//    `F="<f1> <f2>"` and `T="<f1>:<task> <f2>:<task>"` ([`tokens`]). The landing's Phase lines are filed under the first feature's
//    spec, where the attribution reads them. A first-pass row names a task as `T=` wrote it, so two features' tasks of one id are
//    told apart. The output is the attempt's own file, `karo-lane/attempts/<batch>-<n>.log`, and is never overwritten, since `n`
//    goes on from the batch's `run` lines. One `run` line is written, and one `push` line where it pushed: exit 0, or any other
//    with every change on `origin/main` once fetched, since the landing's exit 3 (pushed, other sessions' edits merged) reaches the
//    runner as make's 2.
// 4. The done ref of each landed change is deleted where it still names the batch's sha; a later hand-in that moved it keeps its
//    ref. Then the `landed` line is written and, but for a hold said once already, one `owed` line. `make lane-wait` wakes the
//    session on that line only where it asks something of it; a plain landing is told with the next line that does.
//
// `make` gets in its environment the feature's spec (`SPECIFY_FEATURE` and its `_DIRECTORY`), `KARO_LANE_BATCH`, `KARO_LAND_ALONE=1`,
// by which the checks know a landing's build, and `SYNC_BACKUP=off`, since the clone's commits are backed up when its session
// stops. What the runner's own caller set for its `make` (`T`, `F`, `MSG`, `MAKEFLAGS` and the like) is taken off it, and only the
// crates changed since main are linted (`rust/gate/crates/lane_base/src/ask.rs`).
//
// How an attempt can end otherwise:
//
// - Red. Its output and the gate's Phase lines of its span are read by [`crate::attribute`]; the `run` line names the red units and
//   an `attribute` line the candidates. Each change the record places is ejected: a repair entry of its own (`why` `red`) goes to
//   `karo-lane/repairs.jsonl` ([`crate::repairs`]) before its `eject` line, with one `owed` line an entry. The rest run again as the
//   next attempt, on the tree brought to `origin/main` anew. A batch that ejects everything ends with a `landed` line that lands
//   nothing. An ejected change keeps its done ref, since its repair's hand-in supersedes it.
// - Red only in what one pass fixes. Nothing is ejected: the batch waits, open, for its fix-up builder's one commit, which is its
//   next attempt ([`fixup`]). Every other rule here reads a red without the one-pass reds that a change holds.
// - Red where the record places nothing. The batch is halved ([`crate::halve`]): the `attribute` line (`how` `none`) names every
//   change that ran, and each set the halving names runs as an attempt with its own `run` line and, where green, its own push.
//   Where every red unit names a change and some name several, the line's `how` is `candidates` and the halving runs over those
//   alone, the other changes riding with its sets until one is green. A runner killed mid-halving resumes what is left as one
//   attempt, the algorithmically easier route: the halving starts again from its red. A red that names no unit at all is not
//   halved: the set is filed as `integrate` repairs, one a feature.
// - Its gate green, its push failed. The landing's own line says so ([`PUSH_FAILED`]), with the set not on `origin/main` once
//   fetched. No attribution runs, and a `push` line with `"failed": true` follows the `run` line. A batch's first such failure, an
//   earlier runner's counted, runs the same set again on the new `origin/main`. The second files the set as `integrate` repairs,
//   one a feature, `why` `push`, and ends the batch, a halving's changes not yet run left `waiting`.
// - A carry that stops in conflict. The tree is put back where that carry found it, and the change is filed as one `integrate`
//   repair, `why` `conflict`, `units` the conflicting files, `attempt` the carry's own output (`attempts/<batch>-carry-<sha>.log`),
//   and ejected. The set's other changes are carried and landed; a set whose every carry conflicts runs no landing. A carry that
//   fails with no unmerged path, but not on the lane's own tree, ejects its change so too, `why` `carry`. A halving whose set lost
//   a change so ends, and the rest run as one ([`sets`]).
// - Refused by a first-pass hold. The changes that the hold names by task leave the set, neither landed nor ejected, a halving
//   under way ends, and the rest run again. The batch then ends, so that the holding task's own hand-in is not stuck behind it. Its
//   `landed` line carries the hold, and the step puts the waiters off ([`held`]).
// - Stopped for what is no change's fault: a carry refused on the lane's own tree ([`CARRY_REFUSED`]), a `make` that cannot start,
//   a first pass refused on rows that name no change (but see [`unowned`]), or a refusal after a green gate and before the push
//   ([`BEFORE_PUSH`]; the ledger row's is first run once more, [`again`]). The runner stops with the batch open, rather than run it
//   again at every poll, and the next `make lane-start` resumes it as a new attempt.
//
// An ejection that pins a task a second time files no repair (`crate::tripwire`): the change is held by its `eject` line, the
// arbiter is asked, the batch's `stop` line is written and the runner stops. Each step first files the repair of every hold whose
// ruling the clone now records ([`file_ruled`]).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_task_base::held::held_by;
use karo_text::layout::log_path_in;
use serde_json::{json, Value};

use crate::ask::{in_tree, outcome, ATTEMPTS};
use crate::attribute::afresh::Afresh;
use crate::attribute::{self, Change, Red, Refusal, Verdict};
use crate::lines::landed_line;
use crate::log::{self, HandIn};

pub use bring::{bring, outrun};

// What a batch run reads: the clone's git common directory and the clock (seconds since the epoch), for a run's minutes.
pub struct Lane<'a> {
    pub common: &'a Path,
    pub now: &'a dyn Fn() -> f64,
    // The environment that the gate's event log is found by (`KARO_EVENTS_DIR`), as the landing's own `make` inherits it, and that
    // the runner's build id is read from (`KARO_GATE_BUILD`): the process's in the runner (`work_cli`'s `env`), and a test's own, so
    // that no session's export reaches a test.
    pub env: &'a dyn Fn(&str) -> Option<String>,
    // Set by a step or a resume that found the tree's tool no longer this runner's build ([`outrun`]). The runner's loop reads it
    // and ends, and the runner replaces itself with the tree's.
    pub moved: &'a std::cell::RefCell<Option<crate::built::Moved>>,
}

impl Lane<'_> {
    // The coordinator's tree, as the layout resolver names it (`karo_text::layout`): where `specs/`, its rulings and its
    // `origin/main` are read. It is never the common directory's parent, which is the main checkout.
    #[must_use]
    pub fn coordinator_tree(&self) -> PathBuf {
        karo_text::layout::Layout::from_common(self.common).coordinator()
    }

    pub fn append(&self, event: &str, fields: &Value) -> Result<(), String> {
        log::append(
            self.common,
            &karo_gate_core::record::repo::utc_now(),
            event,
            fields,
        )
    }
}

// `git -C dir args`: its exit, stdout and stderr.
#[must_use]
pub fn git(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    karo_gate_core::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).map_or(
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

// The hand-in refs' full names and commits: the done refs and the task branches ([`karo_lane::task_refs::read`]). None where the
// read failed.
#[must_use]
pub fn done_refs(common: &Path) -> Vec<(String, String)> {
    let mut refs: Vec<(String, String)> = karo_lane::task_refs::read(common)
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.refname, r.commit))
        .collect();
    refs.dedup();
    refs
}

// Every hand-in of the pool's log.
#[must_use]
pub fn all_hand_ins(common: &Path) -> Vec<HandIn> {
    log::hand_ins(&crate::log::pool(common))
}

// The short sha a `run` or `push` line's `set` holds.
#[must_use]
pub fn short(sha: &str) -> String {
    sha.chars().take(10).collect()
}

// The feature's spec directory's name in `tree`, as a repair entry names its feature.
pub fn spec_of(tree: &Path, id: &str, feature: &str) -> Result<String, String> {
    karo_gate_task_base::place::spec_dir(tree, feature)
        .and_then(|d| Some(d.file_name()?.to_string_lossy().into_owned()))
        .ok_or_else(|| {
            format!(
                "lane: batch {id}: no single feature {feature} in the lane's tree {}",
                tree.display()
            )
        })
}

// Whether `origin/main`, fetched, holds every one of `shas`. A landing whose `make` did not end 0 is read by this, because GNU make
// ends 2 for any recipe that failed, so the landing's own exit 3 (pushed, other sessions' edits merged) arrives as 2. A change that
// the lane's log reads as ejected does not count as held (`lane_log::less_ejected`, over `log`): its commit can reach main though
// it has not landed.
#[must_use]
pub fn on_origin(tree: &Path, shas: &[&str], log: &[Value]) -> bool {
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    let wanted: Vec<String> = shas.iter().map(|s| (*s).to_owned()).collect();
    let held = held_by(tree, "refs/remotes/origin/main", &wanted);
    karo_lane::lane_log::less_ejected(held, log).len() == wanted.len()
}

// The carry's own line for a refusal before it picked anything (`rust/gate/crates/land_carry/src/carry.rs`), as where the lane's
// tree holds unfinished work: the lane's stop, not the change's.
pub const CARRY_REFUSED: &str = "carry: refused - nothing carried";

// The landing's own line for a push that failed after a green gate (`rust/gate/crates/land_run/src/ticks.rs`), read from the
// attempt's output.
pub const PUSH_FAILED: &str = "land: the push failed (exit ";

// The landing's own line for a refusal after a green gate and before the push, read from the attempt's output: the ledger row's
// (`rust/gate/crates/land_run/src/lib.rs`) or a writer's (`ticks.rs` there).
pub const BEFORE_PUSH: &str = "land: refused before the push - ";

// An older landing's wording of the same line. It is still read, because the runner and the `make land` it runs in the lane's tree
// are two builds, and need not be of one age.
pub const BEFORE_TICKS: &str = "land: refused before the ticks - ";

// Is `line` the landing's refusal before the push, in either wording?
#[must_use]
pub fn before_push(line: &str) -> bool {
    line.contains(BEFORE_PUSH) || line.contains(BEFORE_TICKS)
}

// How an attempt ended (step 3).
pub enum Attempt {
    // Refused by a first-pass hold: the changes held, by their indices in the set, the hold's rows, the `make land` commands they
    // name, and the attempt file.
    Held {
        waiting: Vec<usize>,
        rows: Vec<String>,
        commands: Vec<String>,
        attempt: String,
    },
    // Refused before the push on the ledger row, the batch's first time ([`again`]), or on a spec row that `staging` has fixed, now
    // taken onto the candidate ([`spec_taken`]): the same set runs again on the tree brought anew.
    Again,
    // Its `make done` refused by the tree's gate lock ([`gate_lock`]) or by the disk floor ([`disk_floor`]), and that gate waited
    // out or the space freed: the same set runs again. There is no red, and nothing is halved or ejected.
    Waited,
    // Its push went out.
    Pushed,
    // Its gate green, its push failed: the landing's [`PUSH_FAILED`] line and the attempt file.
    PushFailed {
        line: String,
        attempt: String,
    },
    // Refused by first-pass rows that each name changes of the set: the attempt, and each change named with its rows whole.
    Refused(Redden, Vec<(usize, Vec<String>)>),
    // Red, for its ejection.
    Red(Redden),
    // Refused on files that no change holds ([`unowned`]): the batch ends, with its one `owed` line (none where it was said
    // already).
    Unowned(Option<String>),
}

// A red attempt, as its ejection reads it.
pub struct Redden {
    pub n: usize,
    pub attempt: String,
    pub units: Vec<String>,
    // The reds `units` were read from. A unit without one here is a phase that failed naming no red, or a review's finding.
    pub reds: Vec<Red>,
    // Those of `units` that one pass of a fix-up builder fixes (`attribute::Red::one_pass`).
    pub one_pass: Vec<String>,
    pub verdict: Verdict,
    // Those of `units` that are a red tier review's, each with the index among the set of the change its finding names, where the
    // set holds it. Empty but where the snapshot gated a candidate alone after a red review (`snapshot::review`).
    pub review: Vec<(Option<usize>, String)>,
    // Those of `units` that are the batch's fix-up's own (`fixup::own`): a red that names its delta and no change, and a first-pass
    // row that names a file of it.
    pub own: Vec<String>,
    // The verdict on the reds that no fix-up answers alone (`fixup::stray`).
    pub stray: Verdict,
    // Its red `lint` and `format` lines, their crates each once (`attribute::Red::lint_crates`): what the lane's own lint fix runs
    // over before it asks for the fix-up. Their units say whether that head start may be the whole fix-up.
    pub lint: fixup::head::Lint,
}

impl Redden {
    // The runs that ask this red again with no kept green answering, over the crates `tree` holds.
    #[must_use]
    pub fn afresh(&self, tree: &Path) -> Afresh {
        let read = |u: &String| self.reds.iter().find(|r| r.unit == *u);
        Afresh::of(self.units.iter().map(read), tree)
    }
}

pub mod again;
pub mod attempt;
pub mod bring;
pub mod carry;
pub mod declines;
pub mod disk_floor;
pub mod eject;
pub mod fixup;
pub mod flaky;
pub mod gate_lock;
pub mod held;
pub mod landed;
pub mod last_wrote;
pub mod names;
pub mod orphan;
pub mod park;
pub mod red;
pub mod repeat;
// whether a batch stands stopped at its repeat or its bar, which the runner's supervisor reads
pub use repeat::stopped_before;
pub mod seam;
pub mod sets;
pub mod snapshot_base;
pub mod spec_taken;
pub mod stream;
pub mod unowned;
pub use attempt::{
    attempt_file, attempt_named, land, read_refusal, said, stopped, stopped_quietly, LandArgs,
};
pub use eject::{conflicted, eject, file_groups, file_ruled, integrate, Group, REFUSAL};
pub use landed::ended_batch;
pub use names::{change_of, features, mixed, named, ticked, tokens};

// the lane and hand-ins of the run's tests, for this crate's and the snapshot crate's
#[cfg(any(test, feature = "testkit"))]
pub mod bare;
