// THE BATCH FORMED (feature 461 T14, out of `run.rs` by 491 T08): where the lane's tree's lock is had and no batch is open, what waits
// read once, D5's batch picked from it and [`step`]'s decider asked what the runner does with it.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::seam::drive;
use super::sets::run_batch;
use super::{
    all_hand_ins, done_refs, file_ruled, fixup, fixup_poll, held, outrun, snapshot, unowned, Asked,
    Lane,
};
use crate::log::{self, HandIn, World};
use crate::{batch, tree_lock};

mod step;
use step::{Desc, Do};

// [`step`]'s body: the batch formed and run where it can be, `asked` told why where it cannot.
pub(super) fn form(l: &Lane, asked: &mut Asked) -> Result<bool, String> {
    form_by(l, asked, &|| done_refs(l.common))
}

// The hand-in refs, name and commit each: git's `for-each-ref`, read where the step first needs them.
type Refs<'a> = dyn Fn() -> Vec<(String, String)> + 'a;

// [`form`], the hand-in refs read by `refs` (491 T19: the git call handed in, so a hand-in on the lane by its ref alone is tested on
// the refs as values).
fn form_by(l: &Lane, asked: &mut Asked, refs: &Refs) -> Result<bool, String> {
    let pid = std::process::id();
    let who = format!("the lane's runner (pid {pid}), forming a batch");
    let Some(mut held) = tree_lock::take(l.common, &who)? else {
        tree_held(l)?;
        if waiting(l, refs) {
            asked.decline(format!(
                "the lane's tree is held by {} (461 T116)",
                tree_lock::holder(l.common)
            ));
        }
        return Ok(false);
    };
    // the switch record first (477 T176): one that cannot be read ends the step before any batch or tick is written
    let staged = snapshot::staged(l.common)?;
    let filed = file_ruled(l)?;
    let lane = log::read(l.common);
    let batches = log::batches(&lane);
    if let Some(open) = batches.iter().find(|b| b.open()) {
        // an open batch is run by its resume alone - but one whose fix-up's commit arrived is taken here (461 T120)
        // ... and one held for its tier review whose reply is recorded (464 T09), or waiting on a develop now moved (477 T151)
        return Ok(fixup_poll::poll(l, open)?
            || snapshot::review::poll(l, open)?
            || unowned::develop::poll(l, open)?
            || filed);
    }
    let named = refs();
    let refs: BTreeSet<String> = named.iter().map(|(_, s)| s.clone()).collect();
    let all = all_hand_ins(l.common);
    let hand_ins = log::on_lane(all.clone(), &refs, &lane);
    let on_main = log::landed_on(&l.coordinator_tree(), "origin/main", &hand_ins, &lane);
    // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
    // a hand-in main holds is ticked by its own commit (486 T05): the step ticks nothing (486 T06, plan D3)
    // A HAND-IN READ LANDED WITH NO BATCH (461 T79's plan review): its done ref deleted, as a batch's step 4 deletes a landed change's,
    // so the Stop rule - which asks no rev (`lane_wake`) - reads no waiting hand-in that no batch will ever take
    for (name, sha) in named.iter().filter(|(_, s)| on_main.contains(s)) {
        // never under a tree that stands on it, or holds its tasks, at the delete (497 T25)
        let _ = l7r_lane::task_refs::delete(l.common, name, sha);
    }
    // UNDER THE STAGED SETTING (464 T01, [`snapshot`]): the hand-ins made at `origin` still waiting are landed first as `origin`
    // batches; once none is, the batch is `develop`'s snapshot
    let at_origin = snapshot::at_origin(staged, &hand_ins, &snapshot::bases(l.common));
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
    let pool = log::lines_of(&l.common.join(l7r_base::names::POOL_LOG));
    let chain = pick(&w, &pool);
    if let Some(wait) = &chain.wait {
        chain_waits(l, &lane, wait)?;
    }
    let picked: Vec<HandIn> = chain.batch.into_iter().cloned().collect();
    let desc = Desc {
        staged,
        filed,
        picked: !picked.is_empty(),
        wait: chain
            .wait
            .map(|w| (w.change.commit.clone(), w.on.commit.clone())),
        held: hand_ins.iter().any(|h| off.contains(&h.commit)),
    };
    let id = batch::next_id(&lane);
    let fin = drive(&desc, step::next, |a| {
        let did = match a {
            Do::Snapshot => {
                held.name(&format!(
                    "the lane's snapshot of develop (runner pid {pid})"
                ));
                snapshot::step(l, (&hand_ins, &all, &on_main), &lane, asked)?
            }
            Do::Outrun => outrun(l, &id, asked.current)?,
            Do::Run => {
                let shas: Vec<&str> = picked.iter().map(|h| h.commit.as_str()).collect();
                l.append("batch", &json!({"batch": id, "changes": shas}))?;
                held.name(&format!("the lane's batch {id} (runner pid {pid})"));
                run_batch(l, &id, &picked)?;
                true
            }
        };
        Ok((a, did))
    })?;
    if let Some(why) = fin.declined {
        asked.decline(why);
    }
    Ok(fin.ran)
}

// The batch of `w` D5 forms, each hand-in carried with the lane's changes it is built on, or the batch cut short of it (477 T175,
// [`batch::chained`]), as the pool's lines `pool` name them.
fn pick<'a>(w: &World<'a>, pool: &[Value]) -> batch::Chained<'a> {
    batch::chained(
        w,
        batch::form(w, batch::LANE_MAX),
        |c| {
            crate::snapshot::waits::built_on(pool, c)
                .into_iter()
                .map(str::to_owned)
                .collect()
        },
        &l7r_lane::lane_log::moots(pool),
    )
}

// A HAND-IN CUT SHORT OF THE BATCH FOR A CHANGE IT IS BUILT ON (477 T175, [`batch::chained`]): one `waits` line (no `tier`: the
// lane's own, beside the correctness tier's) naming it, the change, that change's state and its repair - once a pair, where the
// log's last `waits` line of the lane's already names the same.
pub(super) fn chain_waits(
    l: &Lane,
    lane: &[serde_json::Value],
    w: &batch::Wait,
) -> Result<(), String> {
    let last = lane
        .iter()
        .rev()
        .find(|x| x["event"] == "waits" && x["tier"].is_null());
    if last
        .is_some_and(|x| x["change"] == w.change.commit.as_str() && x["on"] == w.on.commit.as_str())
    {
        return Ok(());
    }
    let repair = match &w.state {
        log::HandInState::Ejected(r) => r.as_str(),
        _ => "",
    };
    let fields = json!({"change": w.change.commit, "on": w.on.commit, "state": w.state.to_string(), "repair": repair});
    l.append("waits", &fields)
}

// Whether a hand-in waits on the lane: one of the pool's log still the lane's by a hand-in ref or a line of the log, as the
// runner's loop reads them, the refs read by `refs` (477 T314: a held tree declines a batch only then).
fn waiting(l: &Lane, refs: &Refs) -> bool {
    let refs: BTreeSet<String> = refs().into_iter().map(|(_, s)| s).collect();
    !log::on_lane(all_hand_ins(l.common), &refs, &log::read(l.common)).is_empty()
}

// THE STEP PUT OFF BY ANOTHER HOLDER OF THE TREE (461 T116): a `tree-held` line naming it, once a holding - none where the log's last
// `tree-held`, `batch` or `start` line is a `tree-held` naming the same holder - so `lane.jsonl` says why a hand-in waits.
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

#[cfg(test)]
mod tests;
