// A batch formed: where the lane's tree's lock is had and no batch is open, what waits is read once, a batch is picked from it, and
// [`step`] decides what the runner does with it.

use std::collections::BTreeSet;

use l7r_lane::lane_log::built::{self, bases::Bases};
use l7r_lane::lane_log::tail::Rows;
use serde_json::json;

use super::seam::drive;
use super::sets::run_batch;
use super::{
    all_hand_ins, done_refs, file_ruled, fixup_poll, held, outrun, snapshot, unowned, Asked, Lane,
};
use crate::log::{self, HandIn, World};
use crate::{batch, tree_lock};

mod step;
use step::{Desc, Do};

// [`step`]'s body: the batch formed and run where it can be, `asked` told why where it cannot.
pub(super) fn form(l: &Lane, asked: &mut Asked) -> Result<bool, String> {
    form_by(l, asked, &|| done_refs(l.common))
}

// The hand-in refs, name and commit each, as git's `for-each-ref` gives them. A function, so that git is asked only where a step
// needs them.
type Refs<'a> = dyn Fn() -> Vec<(String, String)> + 'a;

// [`form`], the hand-in refs read by `refs`, so that a test can give a hand-in that is on the lane by its ref alone.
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
    // the switch record first: one that cannot be read ends the step before any line is written
    let staged = snapshot::staged(l.common)?;
    let filed = file_ruled(l)?;
    let lane = log::read(l.common);
    let batches = log::batches(&lane);
    if let Some(open) = batches.iter().find(|b| b.open()).cloned() {
        // no log held through a poll that may run the batch again, as through a new batch below
        drop((batches, lane));
        // an open batch is run by its resume alone, but for three things a step takes up: a fix-up's commit that arrived, a tier
        // review's reply that was recorded, and a develop that has moved for a batch waiting on it
        return Ok(fixup_poll::poll(l, &open)?
            || snapshot::review::poll(l, &open)?
            || unowned::develop::poll(l, &open)?
            || filed);
    }
    let named = refs();
    let refs: BTreeSet<String> = named.iter().map(|(_, s)| s.clone()).collect();
    let all = all_hand_ins(l.common);
    let hand_ins = log::on_lane(all.clone(), &refs, &lane);
    let on_main = log::landed_on(&l.coordinator_tree(), "origin/main", &hand_ins, &lane);
    // PROCESS: TASK_TICK_BRANCH.promotion_ticks_nothing
    // A hand-in main holds is ticked by its own commit, so the step ticks nothing. Where such a hand-in was never in a batch, its
    // done ref is deleted here, as a batch deletes those of the changes it lands: the Stop rule (`lane_wake`) counts a ref as a
    // waiting hand-in without asking whether main holds it, and no batch will ever take this one.
    for (name, sha) in named.iter().filter(|(_, s)| on_main.contains(s)) {
        // not where a tree stands on the ref or holds its tasks at that moment; the next step asks again
        let _ = l7r_lane::task_refs::delete(l.common, name, sha);
    }
    // under the staged setting, hand-ins made at `origin` that still wait are landed first, as batches of their own; once none is
    // left, the batch is `develop`'s snapshot ([`snapshot`])
    let at_origin = snapshot::at_origin(staged, &hand_ins, &snapshot::bases(l.common));
    // a change put off by a hold ([`held`]) is taken again only once origin/main moves or its recheck is due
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
    let pool = log::pool(l.common);
    let apart = built::rows(l.common);
    let chain = pick(l.common, &w, (&pool, &apart))?;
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
    // no log is held through the batch, which runs for minutes to hours: rows held here while a sweep's reading takes in an appended
    // line become a second copy of the whole log
    drop((batches, lane, pool, apart));
    let fin = drive(&desc, step::next, |a| {
        let did = match a {
            Do::Snapshot => {
                held.name(&format!(
                    "the lane's snapshot of develop (runner pid {pid})"
                ));
                snapshot::step(l, (&hand_ins, &all, &on_main), asked)?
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

// The batch picked of `w`, each hand-in carried with the lane's changes it is built on, or the batch cut short before it
// ([`batch::chained`]), as the pool's lines `pool` and the lists set apart from them (`apart`) name them, or the repository of
// `common` says of the bases they name.
fn pick<'a>(
    common: &std::path::Path,
    w: &World<'a>,
    (pool, apart): (&Rows, &Rows),
) -> Result<batch::Chained<'a>, String> {
    let waiting: Vec<String> = w.hand_ins.iter().map(|h| h.commit.clone()).collect();
    let asked: Vec<&str> = waiting.iter().map(String::as_str).collect();
    let bases = Bases::read(common, pool, &waiting, &asked)?;
    Ok(batch::chained(
        w,
        batch::form(w, batch::LANE_MAX),
        &|c| {
            built::built_on(pool, apart, &bases, c)
                .into_iter()
                .map(str::to_owned)
                .collect()
        },
        &l7r_lane::lane_log::moots(pool),
    ))
}

// One `waits` line for a hand-in that the batch was cut short of, because a change it is built on cannot be carried: the two
// changes, the state of the one it is built on and that one's repair. It has no `tier`, which tells it from the correctness tier's.
// It is written once for a pair: not where the lane's last such line names the same two.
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

// Whether a hand-in waits on the lane, by a hand-in ref (`refs`) or a line of the log, as the runner's loop reads them. A step put
// off by a held tree says that it declines only then.
fn waiting(l: &Lane, refs: &Refs) -> bool {
    let refs: BTreeSet<String> = refs().into_iter().map(|(_, s)| s).collect();
    !log::on_lane(all_hand_ins(l.common), &refs, &log::read(l.common)).is_empty()
}

// A `tree-held` line naming who holds the tree, so that `lane.jsonl` says why a hand-in waits. It is written once a holding: not
// where the last `tree-held`, `batch` or `start` line is a `tree-held` naming the same holder.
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
