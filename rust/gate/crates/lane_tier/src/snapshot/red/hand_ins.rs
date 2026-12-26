// A red the hand-ins left behind a red merge of main (`red.rs`, step 3). The bisection stops at the first red prefix. Where that
// is a merge that took main, charging every red of the snapshot to main would leave a red that the hand-ins brought named by no
// repair, and `develop` would stand still with nothing saying why. So, at a red merge:
//
// - The hand-ins' red is each red unit of the snapshot's output (`attribute::reds` of its attempt file) that the merge's own
//   prefix (`check-<n>-p<k>.log`) does not show; where the outputs name no unit, each red target of the snapshot that the
//   prefix's `run` line does not hold. It is one `integrate` entry `why` [`WHY`], nothing ejected, held under `main` and handed
//   out at `staging`'s tip (the queue's `staged::WHY_HAND_INS`), so that its builder sees the hand-ins' code, which `develop`
//   lacks. Its owed line names the hand-ins the record places the red on, where it places it.
// - A merge whose repair was handed in (a `done` line of the pool's log answers the `main-<merge>` entry) is filed no more:
//   filing it again would return the same entry, already answered, and leave the red with no open repair. A red that stands with
//   the repair in the chain is not main's, so the whole red is the hand-ins'. This holds only where the `done` line's commit is
//   on the snapshot's chain after the merge. Where the repair was handed in after the snapshot was cut, or the merge is last in
//   the chain, main's red is still filed (once, onto the same entry).
// - An open [`WHY`] entry sharing a unit is joined by a line that owes nothing (`info`), with no second entry or builder: the
//   next snapshot is red in the same way until the entry's hand-in lands on `staging`.
//
// The same entry is filed for a red that some of a few hand-ins brought where no run tells which ([`untold`]).
//
// The units are read from the two attempt files alone and never from the event logs' Phase lines, because the prefix's span is
// not kept. A red only a Phase line names falls to the comparison of the targets.

use std::ops::Range;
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

// The red merge `merge`, which ends the first red prefix, of length `k` (the module's doc): main's own red filed, unless its
// repair was handed in, and the hand-ins' red filed or joined.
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
    // answered only by a repair this snapshot holds: its hand-in on the chain after the merge (`chain[k..]`, none where the merge
    // is last), never one handed in after the snapshot was cut
    let answered = answered(t.common, merge, snap.chain.get(k..).unwrap_or_default());
    if answered.is_none() {
        super::main_red(t, snap, merge, d)?;
    }
    let output = std::fs::read_to_string(snap.attempt).unwrap_or_default();
    let place = Place::read(snap.tree, &[]);
    let mut all = attribute::reds(&[], ("", ""), &place, &output);
    // `develop`'s own part of the red has its repair
    all.retain(|r| snap.part.is_none() || snap.red.contains(&r.unit));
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
        .map(|c| said(hand_ins, c))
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

// The snapshot's red `units` that the changes `among` brought, chain indexes, where no run tells which of them (`bisect/brought.rs`):
// filed or joined as the hand-ins' red, and nothing ejected.
pub(super) fn untold(
    t: &Tier,
    snap: &Snap,
    hand_ins: &[log::HandIn],
    (units, among, d): (&[String], Range<usize>, &str),
) -> Result<(), String> {
    // a red whose output names no unit is known by its checks
    let units = if units.is_empty() { snap.red } else { units };
    let named: Vec<String> = snap.chain[among]
        .iter()
        .map(|c| said(hand_ins, c))
        .collect();
    let head = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} - the red of one or more of {}, and no run without one of them tells which",
        snap.id,
        short(snap.s),
        units.join(", "),
        named.join(", ")
    );
    owe(t, snap, units, &head, d)
}

// The change `c` as an owed line names it: its hand-in's tasks and its commit.
fn said(hand_ins: &[log::HandIn], c: &String) -> String {
    match hand_in(hand_ins, c) {
        Some(h) => format!("{} {} ({})", h.feature, h.tasks.join(" "), short(c)),
        None => short(c).clone(),
    }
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

// The red targets of the first red prefix's run (length `k`, not one run alone nor before a placed change) of snapshot `id`, from
// its `run` line.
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

// The hand-ins' red `units` filed as one [`WHY`] entry, or the one sharing a unit joined (the module's doc), open or handed in
// since the snapshot was cut ([`super::stands`]).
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
    super::tip::owe(
        t,
        snap,
        units,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )
}
