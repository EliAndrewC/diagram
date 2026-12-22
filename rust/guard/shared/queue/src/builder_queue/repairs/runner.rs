// THE REPAIRS THE LANE'S RUNNERS OWN (468 T141, T153, T219, T238, T248; 470 T135, T143, T149): the entries the queue's offer and the
// pool-idle guard pass over as the runner's, and the trees its builders hold outside the builder count. Split out of
// `repairs.rs` by 477 T152, past the 1,000-line bar; `repairs` re-exports every public name, so no caller changes.

use std::collections::BTreeSet; // GUARD_EDIT_OK: 477 T323 - the held trees' features
use std::path::Path;

use serde_json::Value;

use super::{key_of, linted, open_in, staged, Repair};
use l7r_base::builder_pool::Tree;

// GUARD_EDIT_OK: feature 468 T141 - a repair the lane's runner owns is passed over by the queue and the pool-idle guard
// Why [`offer`](super::offer) passes over an entry the lane's runner owns ([`runner_owned`]).
pub const RUNNER_OWNS: &str = "the lane's runner owns it (lane-dispatch=runner): its builder started or due, or its lint head start running - it wakes the session if that builder hands in nothing";

// THE REPAIRS THE LANE'S RUNNER OWNS under `common` (468 T141): at `lane-dispatch` `runner` (`tiers::runner_dispatches`), each
// entry whose LAST `owed` line naming it (`repair`) is moved - its builder started by the runner, or due at its gate's end (a
// deferred fix-up) - so a hand brief would start a second builder for it. A line naming it written unmoved after (the runner's wake:
// its builder ended with nothing handed in, or its brief refused) gives it back to the session. 468 T238 (f283) adds a third rule:
// a fix-up whose lint head start the runner is running, from its `fixup` line until a `linted` or `owed` line names it - while the lane's runner lives and until an UNBUILT `owed` line of its batch (468 T248, f285). WHY: on 2026-12-03 pool-idle offered
// the deferred fix-ups r187 and r188 while the runner was to brief them at their gate's end, and main r198 twice (15:57Z, 15:58Z);
// its tree held, a started builder was already passed over as in flight, but a deferred one holds no tree yet. 497 T08 adds a
// fourth: a repair whose brief the runner has under way (`lane_wake::briefing`), whatever its last `owed` line says. None at the
// session's dispatch, read for nothing.
#[must_use]
pub fn runner_owned(common: &Path) -> Vec<String> {
    runner_owned_why(common)
        .into_iter()
        .map(|(r, _)| r)
        .collect()
}

// GUARD_EDIT_OK: feature 468 T153 - a taking of main's conflict the correctness tier's runner will start is passed over too
// Why [`offer`](super::offer) passes over a taking of main's conflict the correctness tier's runner has not owed yet ([`runner_owned_why`]).
pub const RUNNER_DUE: &str = "the correctness tier's runner owns it (lane-dispatch=runner): it starts its builder at its next step, where its taking of main meets this conflict again - it wakes the session if that builder hands in nothing";

// [`runner_owned`], each id with why ([`RUNNER_OWNS`], [`RUNNER_DUE`]). 468 T153 adds the second rule: a TAKING OF MAIN'S CONFLICT
// (a `take-main` line naming the entry with its `conflict`) that no `owed` line names yet, while the correctness tier's runner lives
// (its lock, `lane_wake::CHECK_LOCK`) - that runner owes and starts it at its next step (the lane's `snapshot.rs`, `conflict`), so
// the entry is its from the filing, not from its `owed` line. WHY: on 2026-12-04 r213 was filed 13:06:29Z by a taking outside that
// runner, whose next step owed and started it at 13:12:05Z; between them pool-idle named it READY, the session briefed it into b2
// and the runner's builder came to the same tree. Where that runner does not live no step comes: the entry is the session's.
#[must_use]
pub fn runner_owned_why(common: &Path) -> Vec<(String, &'static str)> {
    runner_owned_read(&l7r_lane::lane_wake::Reading::new(common.to_path_buf()))
}

// GUARD_EDIT_OK: feature 470 T135 - the runner's repairs read over the offer's lane log
// GUARD_EDIT_OK: feature 470 T143 - the lane's log parsed only where the runner dispatches, from the caller's one reading
// [`runner_owned_why`] over the caller's reading `read` (470 T143), its lane's log parsed only where the runner dispatches.
// GUARD_EDIT_OK: feature 477 T249 - reached by handout::owed_in over the Stop's one reading
// GUARD_EDIT_OK: feature 477 T265 - the runner's repairs read once a Stop, kept in its reading
// Read once a reading (477 T265): the runners' count, the ranking's offer and the handout's owed repairs each read them again, six
// reads of 32M a pool-idle Stop (callgrind 2026-12-09); the lock and the runner's life are asked once a Stop with them.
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

// GUARD_EDIT_OK: feature 468 T248 (f285) - the UNBUILT `owed` line's `why`, read here and written by the lane's runner
// The `why` of the lane runner's `owed` line for a fix-up owed past its ceiling with no commit (the lane crate's
// `lane_batch::run::fixup::stuck::UNBUILT`, which is this): it names the batch, never the repair, and gives the batch's head start back
// to the session ([`runner_owned_in`]).
pub const FIXUP_UNBUILT: &str = "fixup-unbuilt";

// GUARD_EDIT_OK: feature 477 T265 - the runner's repairs read over the lane's log, counted in a test build
#[cfg(test)]
thread_local! {
    // How many times [`runner_owned_in`] read the lane's log on this thread: a test's count of a Stop's reads (477 T265).
    // PROCESS: NONE (a test build's counter)
    // GUARD_EDIT_OK: feature 477 T265 - the counter's citation
    pub(crate) static OWNED_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// [`runner_owned_why`] over the lane's log `lane` as the caller parsed it (470 T135), where the runner dispatches: its one
// caller, [`runner_owned_read`], has asked `tiers::runner_dispatches` already (477 r429: the second ask here was never reached).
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
    // GUARD_EDIT_OK: feature 497 T08 - a repair whose brief the runner has under way is the runner's before its moved `owed` line:
    // the brief's tree is held minutes before that line (r646's b9 from 18:00:15Z, its line at 18:12:00Z, 2026-12-19)
    for r in l7r_lane::lane_wake::briefing::under_way(common) {
        if !out.iter().any(|(o, _)| *o == r) {
            out.push((r, RUNNER_OWNS));
        }
    }
    // GUARD_EDIT_OK: feature 468 T238 (f283) - a fix-up the runner is making its lint head start for is the runner's from its
    // `fixup` line: no `owed` line names it until the head start ends (its `linted` line), and on 2026-12-05 pool-idle named r264
    // the session's pick in between (fixup 23:48:34Z, briefed into b2 23:50:43Z, linted 23:56:30Z)
    let linted: std::collections::BTreeSet<&str> = lane
        .iter()
        .filter(|l| l["event"] == linted::EVENT)
        .filter_map(|l| l["repair"].as_str())
        .collect();
    // GUARD_EDIT_OK: feature 468 T248 (f285) - and only while the lane's runner lives and until an UNBUILT `owed` line of its batch:
    // a runner dead or stopped (`NOW=1`) mid head start writes neither line naming the repair, and the UNBUILT line names none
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
            && *lane_lives.get_or_insert_with(|| l7r_lane::lane_wake::runner_lives(common))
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
            l7r_lane::lane_wake::lock_held(common, l7r_lane::lane_wake::CHECK_LOCK)
        }) {
            out.push((r.to_owned(), RUNNER_DUE));
        }
    }
    out
}

// GUARD_EDIT_OK: feature 468 T219 - the lane's runners' own builders stand outside the builder count (the GM, 2026-12-05)
// THE TREES THE LANE'S RUNNERS' OWN BUILDERS HOLD under `common`, of `trees` (468 T219; the GM 2026-12-05: a runner-started fix-up
// or repair builder is outside the builder count, its start and non-compile work light, its compiles and tests rationed by the
// build slots and the memory line already): each held tree whose holder is an open repair [`runner_owned`] names - the lane's
// fix-up builders and the correctness tier's repair builders alike, both writing their `owed` line moved once started,
// and from the start of their brief (497 T08), or whose builder the run list's sweep started and has not seen end
// (`silent::repairs_sent`, 497 T40: its `run-dispatch` move, no `owed` line of it moved), or (499 T81) whose last brief named
// the open repair or fix-up it holds, a hand brief's as well as the runner's (`lane_log::DoneLines::repair_briefed`). The
// handout's count and cap, `make builder-next`'s "N of M in flight" and the pool-idle Stop's idle rule pass these over. A repair
// the runner gives back (its line written unmoved) is the session's again, and its tree counts as any. Matched by holder, never by
// the tree an `owed` line names: a moved line outlives its repair's hand-in, and the tree it names is handed out again.
#[must_use]
pub fn runner_held<'a>(common: &Path, trees: &'a [Tree]) -> Vec<&'a Tree> {
    runner_held_in(
        &l7r_lane::lane_wake::Reading::new(common.to_path_buf()),
        trees,
    )
}

// GUARD_EDIT_OK: feature 470 T143 - the runners' trees counted over the Stop's one reading of the lane's and the pool's logs
// [`runner_held`] over the reading `read` of its git common directory: the pool-idle Stop's, which its full rule, its idle rule
// and its lane and hold rules share (470 T143: this parsed the lane's log twice and the pool's once a call, 654M of a
// 913M-instruction Stop on 2026-12-05). The runners' open repairs are kept in the reading, so the idle rule after the full rule
// asks the repairs and their git reads no second time.
#[must_use]
pub fn runner_held_in<'a>(read: &l7r_lane::lane_wake::Reading, trees: &'a [Tree]) -> Vec<&'a Tree> {
    runner_held_for(read, trees)
        .into_iter()
        .map(|(t, _)| t)
        .collect()
}

// GUARD_EDIT_OK: feature 489 T72 - adding an operation: each tree outside the count with the repair it holds, for the status line
// [`runner_held_in`]'s trees, each with the repair its builder works: the status line marks each by its kind (489 T72).
#[must_use]
pub fn runner_held_for<'a>(
    read: &l7r_lane::lane_wake::Reading,
    trees: &'a [Tree],
) -> Vec<(&'a Tree, Repair)> {
    // GUARD_EDIT_OK: 477 T323 - the runners' repairs asked for the held trees' features alone
    let keys: BTreeSet<String> = trees
        .iter()
        .filter(|t| !t.free())
        .map(|t| t.feature.clone())
        .collect();
    let theirs = read.runners(&keys, &|keys| runners_open(read, keys));
    // GUARD_EDIT_OK: feature 499 T81 - a repair briefed by hand stands outside the count in the tree its brief holds, never another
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

// GUARD_EDIT_OK: feature 499 T81 - the runners' repairs, read apart from the hand-briefed ones
// The repairs the lane's runners' builders work: those the run list's sweep started (`silent::repairs_sent`, 497 T40) and those
// the runner owns ([`runner_owned_read`]).
fn runners_of(read: &l7r_lane::lane_wake::Reading) -> Vec<String> {
    let mut runners = l7r_lane::lane_wake::silent::repairs_sent(read.lane());
    runners.extend(runner_owned_read(read).into_iter().map(|(r, _)| r));
    runners
}

// GUARD_EDIT_OK: 477 T323 - only the entries a held tree could hold asked, where every entry was with its git reads
// The open repairs the lane's runners own ([`runner_owned`], [`open`](super::open)) or the run list's sweep started, over the reading `read` that a tree of a
// feature of `keys` could hold: none read where no runner owns one. Only those entries are asked (477 T323): each the runner's,
// of a held tree's feature or with `main` among them - every open repair's key is its entry's feature's or `main`, and each
// entry is open or not by its own lines. WHY: the count asked every entry of the ledger (434 on 2026-12-09) with their git
// reads, 0.3-2.9 s of a pool-idle Stop at load 45-62, for the few trees the runners' builders hold.
fn runners_open(read: &l7r_lane::lane_wake::Reading, keys: &BTreeSet<String>) -> Vec<Repair> {
    // GUARD_EDIT_OK: feature 497 T40 - a repair the run list's sweep started stands outside the count too: on 2026-12-20 r655 had a
    // `run-dispatch` move and no moved `owed` line, so b9 counted seventh of six. Read here and not in [`runner_owned_in`], whose
    // other readers (the sweep's own brief of it again, the offer) it would turn away
    // GUARD_EDIT_OK: feature 499 T81 - and a repair or fix-up a tree's brief names, briefed by hand (`make builder-brief REPAIR=`,
    // `REPAIR_HAND_OK` where the runner's builder is gone): on 2026-12-21 r673, briefed by hand into b1 at 03:56:11Z, counted as one
    // of six for hours (the GM ~04:55Z: repairs and fix-ups should not count against the builder total) - [`runner_held_for`] keeps
    // it to the tree its brief holds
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
    let mut ticks = l7r_records::features::tasks::TextsAt::new(common, "origin/main");
    open_in(common, &mut ticks, entries, read.lane(), read.pool())
}

// [`open`](super::open) over the reading `read`, built at its first ask and kept in it (470 T149): the runners' count ([`runners_open`]) and the
// ranking's offer ([`offer_in`](super::offer_in)) each built them, the repairs read and their git reads twice a Stop. No entry reads no log.
pub(super) fn open_read(read: &l7r_lane::lane_wake::Reading) -> &[Repair] {
    read.open_repairs(|| {
        let common = read.common();
        // GUARD_EDIT_OK: 477 T323 - the ledger as the reading parsed it once
        let entries = read.repairs().to_vec();
        if entries.is_empty() {
            return Vec::new();
        }
        let mut ticks = l7r_records::features::tasks::TextsAt::new(common, "origin/main");
        open_in(common, &mut ticks, entries, read.lane(), read.pool())
    })
}
