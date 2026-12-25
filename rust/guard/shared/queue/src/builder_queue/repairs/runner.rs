// THE REPAIRS THE LANE'S RUNNERS OWN: the entries the queue's offer and the pool-idle guard pass over as the runner's, and the
// trees its builders hold outside the builder count. `repairs` re-exports every public name.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use super::{key_of, linted, open_in, staged, Repair};
use l7r_base::builder_pool::Tree;

// Why [`offer`](super::offer) passes over an entry the lane's runner owns ([`runner_owned`]).
pub const RUNNER_OWNS: &str = "the lane's runner owns it (lane-dispatch=runner): its builder started or due, or its lint head start running - it wakes the session if that builder hands in nothing";

// THE REPAIRS THE LANE'S RUNNER OWNS under `common`, by the rules of [`runner_owned_why`]: a hand brief of one would start a second
// builder for it. None where the session dispatches, read for nothing.
#[must_use]
pub fn runner_owned(common: &Path) -> Vec<String> {
    runner_owned_why(common)
        .into_iter()
        .map(|(r, _)| r)
        .collect()
}

// Why [`offer`](super::offer) passes over a taking of main's conflict the correctness tier's runner has not owed yet ([`runner_owned_why`]).
pub const RUNNER_DUE: &str = "the correctness tier's runner owns it (lane-dispatch=runner): it starts its builder at its next step, where its taking of main meets this conflict again - it wakes the session if that builder hands in nothing";

// Each repair a runner owns, with why ([`RUNNER_OWNS`], [`RUNNER_DUE`]), at `lane-dispatch` `runner`:
// - one whose LAST `owed` line naming it (`repair`) is moved: its builder started by the runner, or due at its gate's end (a
//   deferred fix-up, which holds no tree yet to show it). A later line naming it unmoved - its builder ended with nothing handed
//   in, or its brief was refused - gives it back to the session;
// - one whose brief the runner has under way (`lane_wake::briefing`), whatever its last `owed` line says;
// - a fix-up whose lint head start the runner is making, from its `fixup` line until a `linted` or `owed` line names it, or an
//   UNBUILT `owed` line names its batch - while the lane's runner lives;
// - a TAKING OF MAIN'S CONFLICT (a `take-main` line naming the entry with its `conflict`) that no `owed` line names yet, while the
//   correctness tier's runner lives (its lock, `lane_wake::CHECK_LOCK`): that runner owes and starts it at its next step (the
//   lane's `snapshot.rs`, `conflict`). Where it does not live no step comes, and the entry is the session's.
#[must_use]
pub fn runner_owned_why(common: &Path) -> Vec<(String, &'static str)> {
    runner_owned_read(&l7r_lane::lane_wake::Reading::new(common.to_path_buf()))
}

// [`runner_owned_why`] over the caller's reading `read`, the lane's log parsed only where the runner dispatches. Kept in the
// reading: the runners' count, the ranking's offer and the handout's owed repairs all ask it in one Stop.
pub(crate) fn runner_owned_read(
    read: &l7r_lane::lane_wake::Reading,
) -> Vec<(String, &'static str)> {
    read.runner_owned(|| {
        let common = read.common();
        if !super::super::memo::shared_knob_is(common, l7r_lane::tiers::LANE_DISPATCH, "runner") {
            return Vec::new();
        }
        runner_owned_in(common, read.lane())
    })
    .to_vec()
}

// The `why` of the lane runner's `owed` line for a fix-up owed past its ceiling with no commit (the lane crate's
// `lane_batch::run::fixup::stuck::UNBUILT` is this one): it names the batch, never the repair, and gives the batch's head start
// back to the session ([`runner_owned_in`]).
pub const FIXUP_UNBUILT: &str = "fixup-unbuilt";

#[cfg(test)]
thread_local! {
    // How many times [`runner_owned_in`] read the lane's log on this thread: a test's count of a Stop's reads.
    // PROCESS: NONE (a test build's counter)
    pub(crate) static OWNED_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// [`runner_owned_why`] over the lane's log `lane` as the caller parsed it, where the runner dispatches: its one caller,
// [`runner_owned_read`], has asked that already.
pub(super) fn runner_owned_in(common: &Path, lane: &[Value]) -> Vec<(String, &'static str)> {
    #[cfg(test)]
    OWNED_READS.set(OWNED_READS.get() + 1);
    let mut last: std::collections::BTreeMap<&str, bool> = std::collections::BTreeMap::new();
    for l in lane.iter().filter(|l| l["event"] == "owed") {
        if let Some(r) = l["repair"].as_str().filter(|r| !r.is_empty()) {
            last.insert(r, l[l7r_lane::lane_wake::agent::MOVED] == true);
        }
    }
    let mut out: Vec<(String, &'static str)> = last
        .iter()
        .filter(|(_, moved)| **moved)
        .map(|(r, _)| ((*r).to_owned(), RUNNER_OWNS))
        .collect();
    // a repair whose brief the runner has under way is the runner's before its moved `owed` line, which is written minutes after
    // the brief has taken its tree
    for r in l7r_lane::lane_wake::briefing::under_way(common) {
        if !out.iter().any(|(o, _)| *o == r) {
            out.push((r, RUNNER_OWNS));
        }
    }
    // a fix-up the runner is making its lint head start for is the runner's from its `fixup` line: no `owed` line names it until
    // the head start ends (its `linted` line)
    let linted: std::collections::BTreeSet<&str> = lane
        .iter()
        .filter(|l| l["event"] == linted::EVENT)
        .filter_map(|l| l["repair"].as_str())
        .collect();
    // and only while the lane's runner lives and until an UNBUILT `owed` line of its batch: a runner dead or stopped (`NOW=1`) in
    // the middle of a head start writes neither line naming the repair, and the UNBUILT line names only the batch
    let mut heads: Vec<(&str, &str)> = Vec::new();
    for l in lane {
        if l["event"] == "fixup" {
            if let Some(r) = l["repair"].as_str().filter(|r| !r.is_empty()) {
                heads.push((l["batch"].as_str().unwrap_or_default(), r));
            }
        } else if l["event"] == "owed" && l["why"] == FIXUP_UNBUILT {
            heads.retain(|(b, _)| l["batch"] != *b);
        }
    }
    let mut lane_lives = None;
    for (_, r) in heads {
        if !last.contains_key(r)
            && !linted.contains(r)
            && !out.iter().any(|(o, _)| o == r)
            && *lane_lives.get_or_insert_with(|| l7r_lane_facts::runner::runner_lives(common))
        {
            out.push((r.to_owned(), RUNNER_OWNS));
        }
    }
    // the lock asked once, and only where a taking's conflict no owed line names is found
    let mut lives = None;
    for l in lane
        .iter()
        .filter(|l| l["event"] == "take-main" && l.get("conflict").is_some())
    {
        let Some(r) = l["repair"].as_str().filter(|r| !r.is_empty()) else {
            continue;
        };
        if last.contains_key(r) {
            continue;
        }
        if *lives.get_or_insert_with(|| {
            l7r_lane_facts::runner::lock_held(common, l7r_lane::lane_wake::CHECK_LOCK)
        }) {
            out.push((r.to_owned(), RUNNER_DUE));
        }
    }
    out
}

// THE TREES THE LANE'S RUNNERS' OWN BUILDERS HOLD under `common`, of `trees`, and those of repairs briefed by hand. A fix-up or
// repair builder stands outside the builder count, whoever started it: its start and its work that compiles nothing are light, and
// its compiles and tests are rationed by the build slots and the memory line already. These are each held tree whose holder is an
// open repair that
// - [`runner_owned`] names, from the start of its brief; or
// - the run list's sweep sent a builder to and has not seen end (`silent::repairs_sent`: its `run-dispatch` move, with no moved
//   `owed` line); or
// - the tree's last brief named, a hand brief's as well as the runner's (`lane_log::DoneLines::repair_briefed`).
//
// The handout's count and cap, `make builder-next`'s "N of M in flight" and the pool-idle Stop's idle rule pass these over. Matched
// by holder, never by the tree an `owed` line names: a moved line outlives its repair's hand-in, and the tree it names is handed
// out again.
// PROCESS: MEASURED_MAX_BUILDERS.repair_tree_uncounted
#[must_use]
pub fn runner_held<'a>(common: &Path, trees: &'a [Tree]) -> Vec<&'a Tree> {
    runner_held_in(
        &l7r_lane::lane_wake::Reading::new(common.to_path_buf()),
        trees,
    )
}

// [`runner_held`] over the reading `read` of its git common directory, which the pool-idle Stop's rules share, so that neither log
// is parsed twice in a Stop. The runners' open repairs are kept in the reading, so a second ask makes no git read again.
#[must_use]
pub fn runner_held_in<'a>(read: &l7r_lane::lane_wake::Reading, trees: &'a [Tree]) -> Vec<&'a Tree> {
    runner_held_for(read, trees)
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

// [`runner_held_in`]'s trees, each with the repair its builder works: the status line marks each by its kind.
#[must_use]
pub fn runner_held_for<'a>(
    read: &l7r_lane::lane_wake::Reading,
    trees: &'a [Tree],
) -> Vec<(&'a Tree, Repair)> {
    // the runners' repairs are asked for the held trees' features alone, for speed
    let keys: BTreeSet<String> = trees
        .iter()
        .filter(|t| !t.free())
        .map(|t| t.feature.clone())
        .collect();
    let theirs = read.runners(&keys, &|keys| runners_open(read, keys));
    // a repair briefed by hand stands outside the count in the tree its brief holds, never in another
    let runs = runners_of(read);
    let done = read.done_lines();
    trees
        .iter()
        .filter(|t| !t.free())
        .filter_map(|t| {
            let briefed = done.repair_briefed(&t.tree.to_string_lossy());
            let r = theirs.iter().find(|r| {
                t.feature == r.key
                    && t.tasks.iter().any(|x| r.tasks.contains(x))
                    && (runs.contains(&r.id) || briefed == Some(r.id.as_str()))
            })?;
            Some((t, r.clone()))
        })
        .collect()
}

// The repairs the lane's runners' builders work: those the run list's sweep started (`silent::repairs_sent`) and those the runner
// owns ([`runner_owned_read`]).
fn runners_of(read: &l7r_lane::lane_wake::Reading) -> Vec<String> {
    let mut runners = l7r_lane::lane_wake::silent::repairs_sent(read.lane());
    runners.extend(runner_owned_read(read).into_iter().map(|(r, _)| r));
    runners
}

// The open repairs ([`open`](super::open)) the lane's runners' builders work ([`runners_of`]) or a tree's brief names, that a tree
// of a feature of `keys` could hold: none read where there is none. Only those entries are asked, each of a held tree's feature or
// with `main` among them, since each entry asked costs git reads and the ledger holds hundreds. No open entry is missed so: its key
// is its entry's feature's or `main`, and it is open or not by its own lines.
fn runners_open(read: &l7r_lane::lane_wake::Reading, keys: &BTreeSet<String>) -> Vec<Repair> {
    // A repair the run list's sweep started is read in [`runners_of`] and not in [`runner_owned_in`], whose other readers (the
    // sweep's own brief of it again, the offer) it would turn away. One a tree's brief names, briefed by hand, is added here, and
    // [`runner_held_for`] keeps it to the tree its brief holds
    let mut runners = runners_of(read);
    runners.extend(
        read.done_lines()
            .repairs_briefed()
            .into_iter()
            .map(str::to_owned),
    );
    if runners.is_empty() {
        return Vec::new();
    }
    let main = keys.contains(staged::MAIN_KEY);
    let entries: Vec<Value> = read
        .repairs()
        .iter()
        .filter(|e| {
            e["repair"]
                .as_str()
                .is_some_and(|id| runners.iter().any(|r| r == id))
        })
        .filter(|e| main || keys.contains(&key_of(e["feature"].as_str().unwrap_or_default())))
        .cloned()
        .collect();
    if entries.is_empty() {
        return Vec::new();
    }
    let common = read.common();
    let mut ticks =
        l7r_records::features::tasks::TextsAt::new(common, l7r_base::work_base::of(common));
    open_in(common, &mut ticks, entries, read.lane(), read.pool())
}

// [`open`](super::open) over the reading `read`, built at its first ask and kept in it, since the runners' trees and the ranking's
// offer ([`offer_in`](super::offer_in)) both read it in a Stop. With no entry no log is read.
#[must_use]
pub fn open_read(read: &l7r_lane::lane_wake::Reading) -> &[Repair] {
    read.open_repairs(|| {
        let common = read.common();
        let entries = read.repairs().to_vec();
        if entries.is_empty() {
            return Vec::new();
        }
        let mut ticks =
            l7r_records::features::tasks::TextsAt::new(common, l7r_base::work_base::of(common));
        open_in(common, &mut ticks, entries, read.lane(), read.pool())
    })
}
