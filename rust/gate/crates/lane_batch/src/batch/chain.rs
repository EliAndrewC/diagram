// A hand-in carried with the changes it is built on. A batch carries each change by its own diff (`make carry COMMIT=`, a pick that
// commits nothing). So a hand-in whose base held a change of the lane that has not landed cannot be carried without that change.
// What its base held is read from its `done` line (`l7r_lane::lane_log::built`), as `built_on`. For each hand-in that
// [`super::form`] took, in order, each such change is read by its state:
//
// - Landed, already in the batch, or no hand-in of the lane at all (a filing, a merge, a change made off the lane): nothing is
//   added. Nor is anything for an ejected one whose repair `make repair-moot` answered: its code is on `origin/main`, though its
//   state stays ejected.
// - Superseded, with a later hand-in of its task in this batch: it is carried ahead of the hand-in, in `built_on`'s order (oldest
//   first), so that the two land in order in one batch. The later hand-in, which may be its repair, answers its red. Where no later
//   hand-in is in the batch - put off, cut behind a held hand-in, or itself ejected - nothing would answer that red, and the
//   hand-in waits. One that was formed but is cut off by a later wait answers nothing either, and the cut moves back
//   ([`cut_unanswered`]).
// - In any other state, such as ejected with its repair not yet handed in, or waiting on its closing half: the hand-in waits. The
//   batch is cut short of it, as [`super::form`] cuts at a held hand-in, so nothing lands ahead of it, and the runner says the wait
//   once.
//
// A superseded change is not simply passed over, though it often rides in its successor's commit: a successor built on it holds
// only its own diff, and carried alone it stops in conflict. Nor is a dependency carried whose red nothing answers: that red would
// eject it again, and the carry of what is built on it would then stop.

use std::collections::BTreeSet;

use crate::log::{self, HandIn, HandInState, World};

// A hand-in the batch is cut short of: `change`, built on `on`, whose `state` lets it be neither passed over nor carried ahead.
#[derive(Debug)]
pub struct Wait<'a> {
    pub change: &'a HandIn,
    pub on: &'a HandIn,
    pub state: HandInState,
}

// The batch as [`chained`] leaves it, and the wait that cut it, where one did.
#[derive(Debug)]
pub struct Chained<'a> {
    pub batch: Vec<&'a HandIn>,
    pub wait: Option<Wait<'a>>,
}

// `formed` ([`super::form`]'s batch of `w`), with the changes each hand-in is built on (`built_on`, by commit) carried ahead of it,
// or cut short of a hand-in that must wait (the opening comment). `moots` are the repairs that a `moot` line of the pool answers
// (`lane_log::moots`).
// PROCESS: DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it
pub fn chained<'a>(
    w: &World<'a>,
    formed: Vec<&'a HandIn>,
    built_on: &dyn Fn(&str) -> Vec<String>,
    moots: &BTreeSet<&str>,
) -> Chained<'a> {
    let whole = formed.clone();
    let lane: Vec<(&'a HandIn, HandInState)> = w.hand_ins.iter().zip(log::states(w)).collect();
    let mut batch: Vec<&'a HandIn> = Vec::new();
    // each superseded dependency carried ahead, with where its dependent's run starts in `batch`
    let mut carried: Vec<(usize, &'a HandIn)> = Vec::new();
    for h in formed {
        let mut ahead: Vec<&'a HandIn> = Vec::new();
        for x in built_on(&h.commit) {
            let Some((on, state)) = lane.iter().find(|(o, _)| log::names(&o.commit, &x)) else {
                continue;
            };
            let has = |b: &&HandIn| b.commit == on.commit;
            if on.commit == h.commit || batch.iter().chain(&ahead).any(has) {
                continue;
            }
            match state {
                HandInState::Landed => {}
                HandInState::Ejected(r) if moots.contains(r.as_str()) => {}
                HandInState::Superseded
                    if answered(w, on, &|c| {
                        let mut among = whole.iter().chain(&batch).chain(&ahead);
                        among.any(|b| b.commit == c)
                    }) =>
                {
                    carried.push((batch.len(), on));
                    ahead.push(on);
                }
                other => {
                    let wait = Wait {
                        change: h,
                        on,
                        state: other.clone(),
                    };
                    cut_unanswered(w, &mut batch, &carried);
                    return Chained {
                        batch,
                        wait: Some(wait),
                    };
                }
            }
        }
        batch.extend(ahead);
        batch.push(h);
    }
    Chained { batch, wait: None }
}

// Whether a superseder of `on`, a later hand-in that shares its task, is among the hand-ins `has` holds, by commit. Which is later
// is read from the order of `w.all`.
fn answered(w: &World<'_>, on: &HandIn, has: &dyn Fn(&str) -> bool) -> bool {
    w.all
        .iter()
        .skip_while(|o| o.commit != on.commit)
        .skip(1)
        .filter(|o| o.shares(on))
        .any(|o| has(&o.commit))
}

// Cuts `batch` back so that it keeps no superseded dependency without its superseder. A dependency is carried ahead because its
// superseder was formed, but a superseder formed past the wait is cut with it, and the dependency would land with nothing to answer
// its red. The cut goes to before the first dependent whose carried dependency has no superseder left, and is made again until
// every one kept has one, since a cut can take an earlier one's superseder too.
fn cut_unanswered<'a>(w: &World<'a>, batch: &mut Vec<&'a HandIn>, carried: &[(usize, &'a HandIn)]) {
    while let Some(&(start, _)) = carried.iter().find(|(start, on)| {
        let kept = |c: &str| batch.iter().any(|b| b.commit == c);
        *start < batch.len() && !answered(w, on, &kept)
    }) {
        batch.truncate(start);
    }
}

// The commits of `changes` (a batch's, in order) that a later one of them is built on (`built_on`): those [`chained`] carried
// ahead. A resume keeps them though a later hand-in supersedes them, since what is built on them cannot be carried without them.
pub fn carried_ahead<'p>(
    changes: &[HandIn],
    built_on: &dyn Fn(&str) -> Vec<&'p str>,
) -> Vec<String> {
    changes
        .iter()
        .enumerate()
        .filter(|(i, x)| {
            changes[i + 1..]
                .iter()
                .any(|h| built_on(&h.commit).iter().any(|b| log::names(&x.commit, b)))
        })
        .map(|(_, x)| x.commit.clone())
        .collect()
}

#[cfg(test)]
mod tests;
