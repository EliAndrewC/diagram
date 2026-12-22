// A HAND-IN CARRIED WITH THE CHANGES IT IS BUILT ON (feature 477 T175; the round arbiter's ruling `ask:t13-chain-split`,
// process-fault): a batch carries each change by its own diff (`make carry COMMIT=`, a no-commit pick), so a hand-in whose base held
// a change of the lane not yet landed - its `done` line's `built_on` (470 T36: the start base's first-parent commits `origin/main`
// lacks) - cannot be carried without that change. For each hand-in [`super::form`] took, in order, each such change of the lane:
//
// - LANDED, already in the batch, or no hand-in of the lane at all (a filing, a merge, a change off the lane): nothing; nor one
//   EJECTED whose repair `make repair-moot` answered (477 T177: its code is on `origin/main`, though its state stays ejected);
// - SUPERSEDED with a later hand-in of its task IN THIS BATCH (formed or carried ahead - its repair among them, which answers its
//   ejection): CARRIED AHEAD of the hand-in, in `built_on`'s order (oldest first), so the two land in order in one batch; its
//   superseder put off, cut behind a held hand-in or itself ejected, nothing answers its red, and the hand-in WAITS (477 T178);
//   a superseder formed but past a later wait's cut answers nothing either, and the cut moves back before that hand-in (477 T185);
// - any other state (ejected with its repair not yet handed in, waiting on its closing half, ...): the hand-in WAITS - the batch is
//   cut short of it, as [`super::form`] cuts at a held hand-in, so nothing lands ahead of it; the runner says the wait once.
//
// WHY: 484 T13's b39f875c33 was ejected by lane-321 as r369; r369's builder handed in 91b6941ba5 on top of it (both T13's, so
// b39f875c33 read superseded, "riding inside its successor's commit" - true of a handout that applies the predecessor's work
// uncommitted, false of a commit built on it), lane-323 carried 91b6941ba5 alone and stopped in conflict (r371), and r371's hand-in
// at a `staging` tip holding both could carry neither. Label: the literal rule the ruling names ("carry the two in order in one
// batch"); the wait for an unanswered dependency the task line's other road ("or refuse the batch naming it"), a decision where the
// ruling is silent - carried, the dependency's own red would eject it again and the dependent's carry stop as lane-323's did.

use std::collections::BTreeSet;

use crate::log::{self, HandIn, HandInState, World};

// A hand-in the batch is cut short of: `change`, built on `on`, whose state keeps it out of any batch.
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

// `formed` ([`super::form`]'s batch of `w`) with each hand-in's changes it is built on (`built_on`, by commit) carried ahead of it
// or the batch cut short of it (the module's doc); `moots`, the repairs a `moot` line of the pool answers (`lane_log::moots`).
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

// Whether a superseder of `on` is among the hand-ins `has` holds, by commit: a later one sharing its task (`log::superseded`), `later`
// read by `w.all`'s order.
fn answered(w: &World<'_>, on: &HandIn, has: &dyn Fn(&str) -> bool) -> bool {
    w.all
        .iter()
        .skip_while(|o| o.commit != on.commit)
        .skip(1)
        .filter(|o| o.shares(on))
        .any(|o| has(&o.commit))
}

// A WAIT'S CUT KEEPS NO SUPERSEDED DEPENDENCY WITHOUT ITS SUPERSEDER (477 T185, the tier review of lane-325's f386): a dependency
// was carried ahead because its superseder was formed, but a superseder formed past the wait is cut with it, and the dependency
// would land with nothing to answer its red. `batch` is cut back to before the first dependent whose carried dependency has no
// superseder left in it, again until every one kept has one (a cut can take an earlier one's superseder too).
fn cut_unanswered<'a>(w: &World<'a>, batch: &mut Vec<&'a HandIn>, carried: &[(usize, &'a HandIn)]) {
    while let Some(&(start, _)) = carried.iter().find(|(start, on)| {
        let kept = |c: &str| batch.iter().any(|b| b.commit == c);
        *start < batch.len() && !answered(w, on, &kept)
    }) {
        batch.truncate(start);
    }
}

// The commits of `changes` (a batch's, in order) a later one of them is built on (`built_on`): those [`chained`] carried ahead,
// which a resume keeps though a later hand-in supersedes them (461 T77 drops the rest).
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
