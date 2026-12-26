// A PICK OFFERED WITH NO BUILDER IN FLIGHT. A task may come to be offered while the pool stands idle: its waits land, or it is newly
// filed. The lane's log says nothing of that, so the pool would stand idle with nothing said. So each poll the wait also asks what `make
// builder-next` would offer while no builder is in flight ([`Offer::pick`]), and wakes once where a name offered was not offered as the
// wait started and has stood [`Offer::grace_s`], whatever kept it from being offered before. The comparison is of the pick and its next
// picks (`Idle::next`) alike, so a task offered below a pick that stood from the start wakes too ([`Seen`]).

use std::path::Path;

use l7r_queue::builder_queue::{policy, Idle, Verdict, Walk};
use l7r_queue::handout;

// What the wait asks for this wake, handed in so a test drives it.
#[derive(Clone, Copy)]
pub struct Offer<'a> {
    // The pick `make builder-next` would offer now with no builder in flight (every tree of the pool free, the pool not paused), by
    // name, then the policy's next picks (`Idle::next`, what the other free trees would be offered); empty while a builder is in
    // flight, under a pause, or with no pick.
    pub pick: &'a dyn Fn() -> Vec<String>,
    // [`GRACE_S`], or its knob `LANE_OFFER_GRACE_S`.
    pub grace_s: f64,
}

// GUESS knob (`LANE_OFFER_GRACE_S`): how long a newly offered pick must stand, no builder in flight, before the wait says it. A
// builder's hand-in frees its tree minutes before its final message wakes the session, which then hands out the next pick, so a wake
// at the hand-in would be a second wake for one event. Ten minutes is meant to outlast a builder's writing of its report after its
// hand-in, which is unmeasured, and is small against a pool left idle for hours.
pub const GRACE_S: f64 = 10.0 * 60.0;

// One wait's reading of the offer: the work offered as the wait started, the pick and its next picks, which the session has seen; and
// each name offered since that was not, with the time it was first seen. The next picks count because a task that becomes offerable
// below a standing pick leaves the top pick as it was, though `make builder-next` would hand it to a second free tree.
pub struct Seen {
    before: Vec<String>,
    since: Vec<(String, f64)>,
    // The names said, each until it goes.
    said: Vec<String>,
}

impl Seen {
    // The offer as the wait starts.
    #[must_use]
    pub fn start(o: Option<&Offer>) -> Self {
        Self {
            before: o.map(|o| (o.pick)()).unwrap_or_default(),
            since: Vec::new(),
            said: Vec::new(),
        }
    }

    // The line owed at `now` where a name offered, the pick or a next pick, that was not as the wait started has stood `o.grace_s`, no
    // builder in flight. A name's clock starts again whenever it goes. The longest-standing such name is
    // said, once while it stands.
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
        self.said.retain(|p| self.since.iter().any(|(q, _)| q == p));
        // They are pushed in the order first seen, so the first is the longest-standing.
        let mut unsaid = self.since.iter().filter(|(p, _)| !self.said.contains(p));
        let (pick, stood) = unsaid.next().map(|(p, first)| (p.clone(), now - first))?;
        (stood >= o.grace_s).then(|| {
            let said = line(&self.before, &pick, stood);
            self.said.push(pick);
            said
        })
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

// Whether no tree of the pool is held and no pause stands on it: [`pick`] offers nothing of any other pool, and ranks nothing.
#[must_use]
pub fn idle_pool(common: &Path) -> bool {
    let trees = l7r_text::builder_pool::read(common);
    trees.iter().all(l7r_text::builder_pool::Tree::free)
        && l7r_lane::pool_hold::paused(common).is_none()
}

// The pick `make builder-next` would offer in the coordinator's tree ([`crate::git::pool_tree`]) with no tree of the pool held and no
// pause: the name the pool-idle Stop names (an unlisted pick's from its brief list). It is walked as the Stop walks it
// (`builder_queue::idle_walk_in`): the first ranked pick the handout serves, or the ranking's first where it refuses every one.
// Naming the ranking's first unasked would hide a lower pick the handout would serve.
pub fn pick(common: &Path) -> impl Fn() -> Vec<String> + '_ {
    move || {
        if !idle_pool(common) {
            return Vec::new();
        }
        // No builder in flight: no tree held, none counted.
        let walk = walked(
            common,
            &[],
            &|_, _| 0,
            None,
            l7r_lane::tiers::lights(common),
        );
        // No pick is offered while every take is refused for the clone's own commits.
        if matches!(walk.refused, Some(Some(handout::Refusal::Clone(_)))) {
            return Vec::new();
        }
        named(walk.verdict)
    }
}

// The work a FREE TREE would be offered now, builders in flight or not, walked as the pool-idle Stop walks it (`pool_idle_hooks`'
// `full::walk`), the held trees and their count as the handout reads them. None where the handout refuses every pick (the count, the
// clone's own commits), under any pause, or with no room for a builder. It is the coordinator watchdog's "a free tree with work
// offered" (`lane_watch::watchdog`).
#[must_use]
pub fn free_pick(common: &Path) -> Vec<String> {
    free_walk(common, None, l7r_lane::tiers::lights(common), false)
        .map(|w| named(w.verdict))
        .unwrap_or_default()
}

// [`free_pick`]'s verdict whole, its brief's command with it, from which the lane's runner briefs the run list's pick. It is walked as
// the RUNNER walks it (`builder_queue::runner_walk_in`): the run list's picks it takes, which the session's offers ([`free_pick`] and
// [`pick`]) pass over while it lives, are kept. None with no room for a builder, where every pick is refused, or under a pause that
// holds the runner ([`runner_pause`], `keyed` its argument); a weekly soft cap's pause still lets a lane repair through. Where nothing
// is ranked, the walk's own verdict says so. Each pick `back` holds back (a run-list task the runner's brief was refused for, in its
// back-off, `crate::dispatch::run::held_back`) is passed over as a refused one is, so the walk names the next.
#[must_use]
pub fn free_verdict(
    common: &Path,
    back: &dyn Fn(&handout::Pick) -> bool,
    keyed: bool,
) -> Option<l7r_queue::builder_queue::Verdict> {
    free_verdict_at(common, back, l7r_lane::tiers::lights(common), keyed)
}

// [`free_verdict`] at a light count of `lights`: a light builder's place is offered whatever the Rust set holds.
#[must_use]
pub fn free_verdict_at(
    common: &Path,
    back: &dyn Fn(&handout::Pick) -> bool,
    lights: usize,
    keyed: bool,
) -> Option<l7r_queue::builder_queue::Verdict> {
    free_walk(common, Some(back), lights, keyed).map(on_ground)
}

// The verdict of the runner's `walk`, its pick [`grounded`] below the picks passed over without a handout refusal, if any: those the
// runner holds back, or built already. Every one is named, since the brief asks after the first of the pick's own set, a light tree's
// or a Rust one's.
fn on_ground(mut walk: Walk<Option<handout::Refusal>>) -> Verdict {
    let back = walk.passed.iter().filter(|(_, why)| why.is_none());
    let above: Vec<&str> = back.map(|(name, _)| name.as_str()).collect();
    if let Verdict::Idle(i) = &mut walk.verdict {
        grounded(i, &above);
    }
    walk.verdict
}

// The pick of `i` named below `above`, the picks passed over without a handout refusal, briefed with its `SCHED_OK`
// (`handout::sched_ok`, as `make builder-next` names it). The brief's departure test ranks `above` first, so without it one task held
// back would hold back every one below it. A lane repair departs from nothing.
fn grounded(i: &mut Idle, above: &[&str]) {
    let command = match i.unlisted.first_mut() {
        _ if i.pick.repair => return,
        Some(u) => &mut u.command,
        None => &mut i.command,
    };
    *command = handout::sched_ok(command, above);
}

// With no tree free, whether there is room for a new one: the pool has fewer trees than the builder count, or a repair's or fix-up's
// tree, or a tree held idle, stands outside it (`l7r_queue::builder_queue::fix_room`, which the pool-idle Stop's walk asks too).
fn fix_room(common: &Path, trees: &[l7r_text::builder_pool::Tree]) -> bool {
    let builders = l7r_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    let read = l7r_lane::lane_wake::Reading::new(common.to_path_buf());
    l7r_queue::builder_queue::fix_room(&read, trees, builders)
}

// Whether a Rust builder's tree of `trees` stands free on disk, or there is room to make one ([`fix_room`]).
pub(crate) fn rust_room(common: &Path, trees: &[l7r_text::builder_pool::Tree]) -> bool {
    let free = |t: &l7r_text::builder_pool::Tree| t.free() && !t.light() && t.tree.is_dir();
    trees.iter().any(free) || fix_room(common, trees)
}

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys`
// THE SOFT CAP'S PAUSE HOLDS ONLY THE CAPPED ACCOUNT'S BUILDERS: the pool's pause as it holds the lane's runner. A pause the weekly
// soft cap set is none where `keyed`, the knob `builder-account` naming an API key with budget left
// (`crate::dispatch::run::soft_cap::keyed`), since no builder the runner starts then runs on the capped login. The GM's own pause holds
// whatever the account.
#[must_use]
pub fn runner_pause(common: &Path, keyed: bool) -> Option<l7r_lane::pool_hold::Pause> {
    l7r_lane::pool_hold::paused(common).filter(|z| !(keyed && z.soft_cap.is_some()))
}

// [`free_verdict`]'s walk (`runner`, the picks it holds back; `keyed`, [`runner_pause`]'s) or [`free_pick`]'s (none). The runner counts
// the places it is about to fill again as taken (`crate::dispatch::run::places`).
fn free_walk(
    common: &Path,
    runner: Option<&dyn Fn(&handout::Pick) -> bool>,
    lights: usize,
    keyed: bool,
) -> Option<Walk<Option<handout::Refusal>>> {
    let trees = l7r_text::builder_pool::read(common);
    // A light builder's place is room too, its tree made where none stands.
    let room = rust_room(common, &trees)
        || l7r_queue::builder_queue::light::room(common, &trees, lights).is_some();
    // Under the weekly soft cap's pause the runner's walk goes on for the lane's repairs alone, every task passed over.
    let pause = runner_pause(common, keyed);
    let repairs_only = runner.is_some() && pause.as_ref().is_some_and(|z| z.soft_cap.is_some());
    if !room || (pause.is_some() && !repairs_only) {
        return None;
    }
    let held: Vec<_> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let count = |read: &l7r_lane::lane_wake::Reading, builders: usize| {
        if runner.is_some() {
            return crate::dispatch::run::places::taken(read, &trees, builders);
        }
        l7r_queue::builder_queue::held_at(read, &trees, builders).unwrap_or(0)
    };
    let back = |p: &handout::Pick| runner.is_some_and(|r| r(p)) || (repairs_only && !p.repair);
    let runner = runner.map(|_| &back as &dyn Fn(&handout::Pick) -> bool);
    let walk = walked(common, &held, &count, runner, lights);
    Some(walk).filter(|w| w.refused.is_none())
}

// The ranking walked in the coordinator's tree ([`crate::git::pool_tree`]) over the pool's `held` trees, their count by `counted`, given
// the walk's reading and the builder count. Each pick is asked of the handout's own refusal (shared by [`pick`] and [`free_pick`]). It
// is walked as the session's offer, the run list's picks the lane's runner takes passed over, or as that `runner` walks it. A pick the
// runner holds back, one built already or, in the runner's walk, one that only ticks others is refused as `Some(None)`, a handout refusal
// as `Some(Some(_))`. A research task the runner leaves (`policy::run::left_research`) is refused as the light handout refuses one, so that it
// is never named in the ground a Rust task is briefed on: the two sets rank apart, and the brief asks no ground for the other's.
fn walked(
    common: &Path,
    held: &[l7r_text::builder_pool::Tree],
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
        // The repairs owed are read over the walk's own reading, its logs parsed once.
        read: Some(&read),
        lights: &l7r_queue::builder_queue::light::Lights::at(&tree, common, lights),
    };
    let mut owed = None;
    let back = runner.unwrap_or(&|_| false);
    // A pick the brief refuses as built already is passed over, as `make builder-next` passes it (`offered.rs`).
    let staged =
        l7r_lane_facts::knobs::hand_in_base(common) == Ok(l7r_text::builder_pool::Base::Staged);
    let mut specs = std::collections::BTreeMap::new();
    let run = runner.and_then(|_| l7r_lane::pool_hold::run::dispatching(common));
    let left = |p: &handout::Pick| {
        let research = |r| policy::run::left_research(r, pool.lights, &p.key, &p.tasks);
        !p.repair && run.as_ref().is_some_and(research)
    };
    let ticks =
        |p: &handout::Pick| !p.repair && runner.is_some() && pool.lights.ticks(&p.key, &p.tasks);
    let refused = |p: &handout::Pick| {
        if left(p) {
            return Some(Some(handout::Refusal::Light { held: 0, lights }));
        }
        let built = |specs: &mut _| {
            l7r_gate_task_brief::builder_brief::offered::built(
                &tree, common, &p.key, &p.tasks, staged, specs,
            )
        };
        if back(p) || ticks(p) || (!p.repair && built(&mut specs).is_some()) {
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

// The work an idle verdict names: its pick (an unlisted pick's from its brief list, else the entry's), then its next picks
// (`Idle::next`); none for any other verdict. A repair pick's `Idle::tasks` is decorated (`461 T13 (repair r3), a FRESH builder`) while
// `Idle::next` names it bare, so the decoration is dropped, and a repair moving between the next picks and the pick reads as the one
// name it is.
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
