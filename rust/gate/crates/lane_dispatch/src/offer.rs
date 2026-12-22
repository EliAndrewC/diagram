// A PICK OFFERED WITH NO BUILDER IN FLIGHT (468 T184; the GM 2026-12-05: "I don't see any messages from the past 2 and a half
// hours"): from 10:03Z to 12:33Z that day the coordinator's one `make lane-wait` (armed ~07:20Z) woke on nothing. Lane-183 landed
// 463 T161 and T162, the last waits of 463 T159 (a session's own run), and 468 T183 was filed, so `make builder-next` came to
// offer work with the pool idle - but 470 T114's idle wake ([`super::served`]) fires only when a handout refusal it saw standing
// clears, and none stood: the tasks had waited on landings (`(waits: ...)`), which is no refusal. So each poll the wait also asks
// what `make builder-next` would offer while no builder is in flight ([`Offer::pick`]), and wakes once where that pick is not the
// one offered as the wait started (nothing, or another) and has stood [`Offer::grace_s`] - whatever kept it from being offered
// before. A session's own run (463 T159) is offered by `make builder-next` as any task is once its waits are met, so it wakes the
// same way. Asked only while no handout refusal stands: that is [`super::served`]'s wake. Since 468 T185 the comparison is of the
// pick and its next picks (`Idle::next`) alike, so a task offered below a pick that stood from the start wakes too ([`Seen`]).

use std::path::Path;

use l7r_queue::builder_queue::{Idle, Verdict, Walk};
use l7r_queue::handout;

// What the wait asks for this wake, handed in so a test drives it.
#[derive(Clone, Copy)]
pub struct Offer<'a> {
    // The pick `make builder-next` would offer now with no builder in flight - every tree of the pool free, no pause of the GM's
    // (468 T140) - by name, then the policy's next picks (`Idle::next`, what the other free trees would be offered; 468 T185);
    // empty while a builder is in flight, under a pause, or with no pick.
    pub pick: &'a dyn Fn() -> Vec<String>,
    // [`GRACE_S`], or its knob `LANE_OFFER_GRACE_S`.
    pub grace_s: f64,
}

// GUESS knob (`LANE_OFFER_GRACE_S`, 468 T184): how long a newly offered pick must stand, no builder in flight, before the wait
// says it. WHY: a builder's hand-in frees its tree minutes before its final message wakes the session, which then hands out the
// next pick (its tree held, the offer gone) - so a wake at the hand-in would be a second wake for one event. Ten minutes is above
// a builder's report-writing after its hand-in (unmeasured, a GUESS) and small against the 2.5-hour stall it ends.
pub const GRACE_S: f64 = 10.0 * 60.0;

// One wait's reading of the offer: the work offered as the wait started - the pick and its next picks (the session has seen them,
// and the pool-idle Stop's standing escape compares both, 468 T130) - and each name offered since that was not, with the time it
// was first seen. WHY the next picks too (468 T185, the tier review of lane-190's f248): with pick X standing from the start, a
// task Y ranked below it becoming offerable - its waits met, or newly filed - left the top pick X, so a wait comparing only the
// top never woke, though `make builder-next` would hand Y to a second free tree.
pub struct Seen {
    before: Vec<String>,
    since: Vec<(String, f64)>,
}

impl Seen {
    // The offer as the wait starts.
    #[must_use]
    pub fn start(o: Option<&Offer>) -> Self {
        Self {
            before: o.map(|o| (o.pick)()).unwrap_or_default(),
            since: Vec::new(),
        }
    }

    // The line owed at `now` where a name offered - the pick or a next pick - that was not as the wait started has stood
    // `o.grace_s`, no builder in flight; a name's clock started again whenever it goes. The longest-standing such name is said.
    pub fn poll(&mut self, o: &Offer, now: f64) -> Option<String> {
        let fresh: Vec<String> = (o.pick)()
            .into_iter()
            .filter(|p| !self.before.contains(p))
            .collect();
        self.since.retain(|(p, _)| fresh.contains(p));
        for p in fresh {
            if !self.since.iter().any(|(q, _)| *q == p) {
                self.since.push((p, now));
            }
        }
        // pushed in the order first seen, so the first is the longest-standing
        let (pick, first) = self.since.first()?;
        (now - first >= o.grace_s).then(|| line(&self.before, pick, now - first))
    }
}

// The line a newly offered name owes.
fn line(before: &[String], pick: &str, stood: f64) -> String {
    let before = if before.is_empty() {
        "nothing".to_owned()
    } else {
        before.join(", ")
    };
    format!(
        "lane: make builder-next offers {pick} with no builder in flight ({:.0} minutes; as this wait started it offered {before}) - make builder-next names it",
        stood / 60.0,
    )
}

// The pick `make builder-next` would offer in the coordinator's tree ([`crate::git::pool_tree`]) with no tree of the pool held and no
// pause: the name the pool-idle Stop names (an unlisted pick's from its brief list). WALKED (470 T164) as the Stop walks it (470
// T160, `builder_queue::idle_walk_in`): the first ranked pick the handout serves (`handout::refusal` - the count), where it refuses every one the ranking's first. WHY: the offer named the
// ranking's first unasked, so where the handout refused it a lower pick it would serve was never offered.
pub fn pick(common: &Path) -> impl Fn() -> Vec<String> + '_ {
    move || {
        let in_flight = l7r_base::builder_pool::read(common)
            .iter()
            .any(|t| !t.free());
        if in_flight || l7r_lane::pool_hold::paused(common).is_some() {
            return Vec::new();
        }
        // no builder in flight: no tree held, none counted
        let walk = walked(
            common,
            &[],
            &|_, _| 0,
            None,
            l7r_base::builder_pool::lights(),
        );
        // 477 T134: no pick is offered while every take is refused for the clone's own commits
        if matches!(walk.refused, Some(Some(handout::Refusal::Clone(_)))) {
            return Vec::new();
        }
        named(walk.verdict)
    }
}

// 477 T398: the work a FREE TREE would be offered now, builders in flight or not, walked as the pool-idle Stop walks it
// (`pool_idle_hooks`' `full::walk`): the held trees and their count as the handout reads them; none where the handout refuses every
// pick (the count, the clone's own commits), under the GM's pause, or with no free tree on disk.
// The coordinator watchdog's "a free tree with work offered" (`crate::watchdog`).
#[must_use]
pub fn free_pick(common: &Path) -> Vec<String> {
    free_walk(common, None, l7r_base::builder_pool::lights(), false)
        .map(|w| named(w.verdict))
        .unwrap_or_default()
}

// [`free_pick`]'s verdict whole, its brief's command with it (477 T416: the lane's runner briefs the run list's pick from it),
// walked as the RUNNER walks it (477 T419, `builder_queue::runner_walk_in`): the run list's picks it takes, which [`free_pick`]
// and [`pick`] - the session's offers - pass over while it lives, are kept. None where the walk names none for its tree, its
// pause (under the weekly soft cap's, 499 T10, a lane repair alone; none at all where `keyed`, [`runner_pause`]) or a refusal. Each pick `back` holds back (477 T453: a run-list task the runner's brief was refused for, in its back-off,
// `crate::dispatch::run::held_back`) is passed over as a refused one is, so the walk names the next.
#[must_use]
pub fn free_verdict(
    common: &Path,
    back: &dyn Fn(&handout::Pick) -> bool,
    keyed: bool,
) -> Option<l7r_queue::builder_queue::Verdict> {
    free_verdict_at(common, back, l7r_base::builder_pool::lights(), keyed)
}

// [`free_verdict`] at a light count of `lights` (497 T07): a light builder's place is offered whatever the Rust set holds.
#[must_use]
pub fn free_verdict_at(
    common: &Path,
    back: &dyn Fn(&handout::Pick) -> bool,
    lights: usize,
    keyed: bool,
) -> Option<l7r_queue::builder_queue::Verdict> {
    free_walk(common, Some(back), lights, keyed).map(on_ground)
}

// The verdict of the runner's `walk`, its pick [`grounded`] below the first pick it held back (a pass with no refusal), if any.
fn on_ground(mut walk: Walk<Option<handout::Refusal>>) -> Verdict {
    let above = walk.passed.iter().find(|(_, why)| why.is_none());
    if let (Verdict::Idle(i), Some((name, _))) = (&mut walk.verdict, above) {
        grounded(i, name);
    }
    walk.verdict
}

// 497 T72: the pick of `i` named below `above`, a pick the runner holds back, briefed with its `SCHED_OK` (`handout::sched_ok`, as
// `make builder-next` names it): the brief's departure test ranks `above` first. WHY: on 2026-12-20 at 08:05:43Z 494 T77 was refused for
// 495 T71, whose own brief had been refused 30 s before, so one refused task held back every one below it. A lane repair departs from
// nothing.
fn grounded(i: &mut Idle, above: &str) {
    let command = match i.unlisted.first_mut() {
        _ if i.pick.repair => return,
        Some(u) => &mut u.command,
        None => &mut i.command,
    };
    *command = handout::sched_ok(command, &[above]);
}

// 499 T81: with no tree free, room for a new one where a repair's or fix-up's tree stands outside the count - the pool makes a tree
// for each fix beyond the builders' own (`l7r_queue::builder_queue::fix_room`, the pool-idle Stop's walk asks it too), and for each
// tree held idle (501 T09).
fn fix_room(common: &Path, trees: &[l7r_base::builder_pool::Tree]) -> bool {
    let builders = l7r_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    l7r_queue::builder_queue::fix_room(&read, trees, builders)
}

// THE SOFT CAP'S PAUSE HOLDS ONLY THE CAPPED ACCOUNT'S BUILDERS (499 T40, the GM 2026-12-20, of builders on API keys while Julie's
// weekly subscription usage stood at 95%): the pool's pause as it holds the lane's runner, a weekly soft cap's none where `keyed` -
// the knob `builder-account` names an API key with budget left (`crate::dispatch::run::soft_cap::keyed`), so no builder the runner
// starts runs on the capped login. The GM's own pause holds whatever the account.
#[must_use]
pub fn runner_pause(common: &Path, keyed: bool) -> Option<l7r_lane::pool_hold::Pause> {
    l7r_lane::pool_hold::paused(common).filter(|z| !(keyed && z.soft_cap.is_some()))
}

// [`free_verdict`]'s walk (`runner`, the picks it holds back; `keyed`, [`runner_pause`]'s) or [`free_pick`]'s (none).
fn free_walk(
    common: &Path,
    runner: Option<&dyn Fn(&handout::Pick) -> bool>,
    lights: usize,
    keyed: bool,
) -> Option<Walk<Option<handout::Refusal>>> {
    let trees = l7r_base::builder_pool::read(common);
    let free = trees
        .iter()
        .any(|t| t.free() && !t.light() && t.tree.is_dir());
    // 497 T07: a light builder's place is room too, its tree made where none stands
    let room = free
        || l7r_queue::builder_queue::light::room(common, &trees, lights).is_some()
        || fix_room(common, &trees);
    // 499 T10: under the weekly soft cap's pause the runner's walk goes on for the lane's repairs alone, every task passed over
    let pause = runner_pause(common, keyed);
    let repairs_only = runner.is_some() && pause.as_ref().is_some_and(|z| z.soft_cap.is_some());
    if !room || (pause.is_some() && !repairs_only) {
        return None;
    }
    let held: Vec<_> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let count = |read: &l7r_lane::lane_wake::Reading, builders: usize| {
        l7r_queue::builder_queue::held_at(read, &trees, builders).unwrap_or(0)
    };
    let back = |p: &handout::Pick| runner.is_some_and(|r| r(p)) || (repairs_only && !p.repair);
    let runner = runner.map(|_| &back as &dyn Fn(&handout::Pick) -> bool);
    let walk = walked(common, &held, &count, runner, lights);
    Some(walk).filter(|w| w.refused.is_none())
}

// The ranking walked in the coordinator's tree ([`crate::git::pool_tree`]) over the pool's `held` trees - their count by `counted`, given
// the walk's reading and the builder count - each pick asked of the handout's own refusal (shared by [`pick`] and [`free_pick`]);
// as the session's offer walks it, the run list's picks the lane's runner takes passed over, or as that `runner` walks it (477 T419),
// each pick it holds back refused as `Some(None)` (477 T453), a handout refusal `Some(Some(_))`.
fn walked(
    common: &Path,
    held: &[l7r_base::builder_pool::Tree],
    counted: &dyn Fn(&l7r_lane::lane_wake::Reading, usize) -> usize,
    runner: Option<&dyn Fn(&handout::Pick) -> bool>,
    lights: usize,
) -> l7r_queue::builder_queue::Walk<Option<handout::Refusal>> {
    let tree = crate::git::pool_tree(common);
    let builders = l7r_queue::builder_queue::builders(Some(&tree));
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    let pool = handout::Pool {
        common,
        held,
        counted: counted(&read, builders),
        builders,
        // 477 T249: the repairs owed read over the walk's own reading, its logs parsed once
        read: Some(&read),
        lights: &l7r_queue::builder_queue::light::Lights::at(&tree, common, lights),
    };
    let mut owed = None;
    let back = runner.unwrap_or(&|_| false);
    // 477 T602: a pick the brief refuses as built already is passed over, as `make builder-next` passes it (`offered.rs`)
    let staged = l7r_lane::tiers::hand_in_base(common) == Ok(l7r_base::builder_pool::Base::Staged);
    let mut specs = std::collections::BTreeMap::new();
    let refused = |p: &handout::Pick| {
        let built = |specs: &mut _| {
            l7r_gate_task_brief::builder_brief::offered::built(
                &tree, common, &p.key, &p.tasks, staged, specs,
            )
        };
        if back(p) || (!p.repair && built(&mut specs).is_some()) {
            return Some(None);
        }
        handout::refusal_in(&pool, p, &mut owed).map(Some)
    };
    if runner.is_some() {
        l7r_queue::builder_queue::runner_walk_in(&tree, (builders, lights), &read, refused)
    } else {
        l7r_queue::builder_queue::idle_walk_in(&tree, builders, "", &read, refused)
    }
}

// The work an idle verdict names: its pick - an unlisted pick's from its brief list, else the entry's - then its next picks
// (`Idle::next`, 468 T185); none for any other verdict. A repair pick's `Idle::tasks` is decorated - `461 T13 (repair r3), a
// FRESH builder` - while `Idle::next` names it bare, so the decoration is dropped and a repair moving between the next picks and
// the pick reads as the one name it is (468 T187, the tier review of lane-193's f249).
#[must_use]
pub fn named(v: l7r_queue::builder_queue::Verdict) -> Vec<String> {
    let l7r_queue::builder_queue::Verdict::Idle(i) = v else {
        return Vec::new();
    };
    let pick = i.unlisted.first().map_or(i.tasks, |u| u.tasks.clone());
    let pick = pick
        .split_once(" (repair ")
        .map_or(pick.clone(), |(bare, _)| bare.to_owned());
    std::iter::once(pick)
        .chain(i.next)
        .filter(|n| !n.is_empty())
        .collect()
}

#[cfg(test)]
mod tests;
