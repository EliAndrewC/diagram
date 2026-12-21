// A RED THE HAND-INS LEFT BEHIND A RED MERGE OF MAIN (477 T79; the module's doc, step 3's merge): the bisection stops at the first
// red prefix, so where that is a merge that took main, every red of the snapshot was charged to main - and a red the hand-ins
// after the merge brought was nobody's. At check-1594 (2026-12-07, staging 2b515f7256) the merge 23edf0904f was red alone in
// `l7r-guard.sh` while the snapshot was red in `make-only-hooks.sh` and the land crate's tests too (479 T15's Makefile `$(KIND)`,
// T10's `dispute.rs` message), and the filed-once rule returned the merge's repair r315, handed in at 09:19: the owed line said
// "filed as integrate repair r315", `make lane` said "no repair open", and `develop` stood at d5b8a81e8b with nothing naming the red.
//
// So, at a red merge:
// - THE HAND-INS' RED is each red unit of the snapshot's output (`attribute::reds` of its attempt file) that the merge's own prefix
//   (`check-<n>-p<k>.log`) does not show; where the outputs name no unit, each red target of the snapshot the prefix's `run` line
//   does not hold. It is ONE `integrate` entry `why` [`WHY`], nothing ejected, held under `main` and handed out at `staging`'s tip
//   (the queue's `staged::WHY_HAND_INS`), so its builder sees the hand-ins' code, which `develop` lacks (477 T79's folded note:
//   479 T15's fix of check-1594 had to move its own tree from `develop` to `staging`); an owed repair ranks first of all (461 T234).
//   Its owed line names the hand-ins the record places the red on, where it places it.
// - A MERGE WHOSE REPAIR WAS HANDED IN (a `done` line of the pool's log answers the `main-<merge>` entry) is filed no more: its red
//   standing with the repair in the chain is no main repair's, and the whole red is the hand-ins' entry's. Only where the `done`
//   line's commit is on the snapshot's chain after the merge (477 T83, f342): a repair handed in after the snapshot was cut, or a
//   merge last in the chain, leaves main's red filed as before (filed once, onto the same entry), never the hand-ins'.
// - ONE ENTRY: an open [`WHY`] entry sharing a unit is joined by a line that owes nothing (`info`), no second entry or builder - the
//   next snapshot is red the same way until its hand-in lands on `staging`.
//
// DECISION (the easier route): the units are read from the two attempt files alone, never the event logs' Phase lines - the
// prefix's span is not kept - so a red only a Phase line names falls to the targets' comparison.

use std::path::Path;

use l7r_gate_land_base::branches::short;
use l7r_lane::lane_log::write;
use serde_json::{json, Value};

use super::{changes, hand_in, Snap, Tier, RED};
use crate::attribute::{self, Verdict};
use crate::log;
use crate::place::Place;
use crate::tier::line;

// The `why` of the hand-ins' repair entry (the queue's copy, which this crate builds on).
pub const WHY: &str = l7r_queue::builder_queue::repairs::staged::WHY_HAND_INS;

// The red merge `merge`, the first red prefix of length `k` (the module's doc): main's own red filed as before, unless its repair
// was handed in, and the hand-ins' red filed or joined.
//
// # Errors
//
// An entry or line that could not be written.
pub(super) fn merge_red(
    t: &Tier,
    snap: &Snap,
    lane: &[Value],
    hand_ins: &[log::HandIn],
    (merge, k, d): (&str, usize, &str),
) -> Result<(), String> {
    // 477 T83 (f342): answered only by a repair this snapshot holds - its hand-in on the chain after the merge (`chain[k..]`, none
    // where the merge is last), never one handed in after the snapshot was cut
    let answered = answered(t.common, merge, snap.chain.get(k..).unwrap_or_default());
    if answered.is_none() {
        super::main_red(t, snap, merge, d)?;
    }
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let place = Place::read(snap.tree, &[]);
    let all = attribute::reds(&[], ("", ""), &place, &output);
    // a merge last in the chain: its prefix is the snapshot itself, never run apart (`bisect::first_red` knows it red)
    let whole = k == snap.chain.len();
    let at = if whole {
        snap.attempt.to_path_buf()
    } else {
        snap.attempt.with_file_name(format!("{}-p{k}.log", snap.id))
    };
    let prefix = std::fs::read_to_string(&at).unwrap_or_default();
    let main: Vec<String> = attribute::reds(&[], ("", ""), &place, &prefix)
        .into_iter()
        .map(|r| r.unit)
        .collect();
    let keep = |u: &String| answered.is_some() || !main.contains(u);
    let named_none = all.is_empty();
    let reds: Vec<attribute::Red> = all.into_iter().filter(|r| keep(&r.unit)).collect();
    let mut units: Vec<String> = reds.iter().map(|r| r.unit.clone()).collect();
    if named_none {
        // the lane's log as it now stands: the prefixes' `run` lines are written after the caller read it
        let ran = if whole {
            snap.red.to_vec()
        } else {
            targets(&log::read(t.common), snap.id, k)
        };
        units = snap
            .red
            .iter()
            .filter(|u| answered.is_some() || !ran.contains(u))
            .cloned()
            .collect();
    }
    if units.is_empty() {
        return Ok(());
    }
    let changes = changes(snap.tree, snap.chain, lane, hand_ins);
    let placed = match attribute::attribute(&reds, &changes) {
        Verdict::Placed(p) => p.into_iter().map(|(i, _)| i).collect(),
        Verdict::Candidates(c) => c,
        Verdict::Unplaced => Vec::new(),
    };
    let named: Vec<String> = placed
        .iter()
        .map(|i| &snap.chain[*i])
        .map(|c| match hand_in(hand_ins, c) {
            Some(h) => format!("{} {} ({})", h.feature, h.tasks.join(" "), short(c)),
            None => short(c).clone(),
        })
        .collect();
    let head = format!(
        "lane: the correctness tier's snapshot {} ({}) turns red at {}, the merge that took main, and is red in {} {} - the hand-ins' red{}",
        snap.id,
        short(snap.s),
        short(merge),
        units.join(", "),
        answered.as_ref().map_or_else(
            || format!("that its prefix is not red in ({})", at.display()),
            |r| format!("though the merge's repair {r} was handed in")
        ),
        if named.is_empty() {
            String::new()
        } else {
            format!(", placed on {}", named.join(", "))
        }
    );
    owe(t, snap, &units, &head, d)
}

// The `main-<merge>` entry's id where a `done` line of the pool's log answers it with a commit of `after`, the snapshot's chain
// after the merge.
fn answered(common: &Path, merge: &str, after: &[String]) -> Option<String> {
    let batch = format!("main-{merge}");
    let dones = crate::log::pool(common);
    let held = |l: &Value| {
        l["commit"]
            .as_str()
            .is_some_and(|c| after.iter().any(|s| log::names(s, c)))
    };
    crate::repairs::read(common)
        .iter()
        .filter(|e| e["batch"] == batch.as_str())
        .filter_map(|e| e["repair"].as_str())
        .find(|id| {
            dones
                .iter()
                .any(|l| l["event"] == "done" && l["repair_of"] == *id && held(l))
        })
        .map(str::to_owned)
}

// The red targets of the first red prefix's run (length `k`, not run alone nor before a placed change, 499 T04) of snapshot `id`, from its `run` line.
fn targets(lane: &[Value], id: &str, k: usize) -> Vec<String> {
    lane.iter()
        .rev()
        .find(|l| {
            l["event"] == "run"
                && l["id"] == id
                && l["k"] == k
                && l["alone"] != true
                && l["before"] != true
        })
        .map(|l| {
            l["red"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

// The hand-ins' red `units` filed as ONE [`WHY`] entry, or the one sharing a unit joined (the module's doc), open or handed in since
// the snapshot was cut ([`super::stands`], 489 T77).
fn owe(t: &Tier, snap: &Snap, units: &[String], head: &str, d: &str) -> Result<(), String> {
    if let Some(r) = super::stands::on(t.common, snap.tree, snap.s, WHY, units) {
        let said = format!(
            "{head}: it stands on the {}, whose hand-in the next snapshot holds; develop stays at {}; its output {}",
            r.said,
            short(d),
            snap.attempt.display()
        );
        return line(
            t.common,
            "owed",
            &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": r.id, "line": said, "info": true}),
        );
    }
    let repair = write::file(
        t.common,
        &l7r_gate_core::record::repo::utc_now(),
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: snap.id.to_owned(),
            why: WHY.to_owned(),
            units: units.to_vec(),
            attempt: snap.attempt.to_string_lossy().into_owned(),
        },
    )?;
    let said = format!(
        "{head}: filed as integrate repair {repair}, its tree at staging's tip, which holds the hand-ins; develop stays at {}; its output {}",
        short(d),
        snap.attempt.display()
    );
    crate::dispatch::builder::tier::owe(
        t.common,
        t.env,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )
    .map(|_| ())
}
