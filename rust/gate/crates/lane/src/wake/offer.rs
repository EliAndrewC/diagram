//! A PICK OFFERED WITH NO BUILDER IN FLIGHT (468 T184; the GM 2026-12-05: "I don't see any messages from the past 2 and a half
//! hours"): from 10:03Z to 12:33Z that day the coordinator's one `make lane-wait` (armed ~07:20Z) woke on nothing. Lane-183 landed
//! 463 T161 and T162, the last waits of 463 T159 (a session's own run), and 468 T183 was filed, so `make builder-next` came to
//! offer work with the pool idle - but 470 T114's idle wake ([`super::served`]) fires only when a handout refusal it saw standing
//! clears, and none stood: the tasks had waited on landings (`(waits: ...)`), which is no refusal. So each poll the wait also asks
//! what `make builder-next` would offer while no builder is in flight ([`Offer::pick`]), and wakes once where that pick is not the
//! one offered as the wait started (nothing, or another) and has stood [`Offer::grace_s`] - whatever kept it from being offered
//! before. A session's own run (463 T159) is offered by `make builder-next` as any task is once its waits are met, so it wakes the
//! same way. Asked only while no handout refusal stands: that is [`super::served`]'s wake.

use std::path::Path;

/// What the wait asks for this wake, handed in so a test drives it.
#[derive(Clone, Copy)]
pub struct Offer<'a> {
    /// The pick `make builder-next` would offer now with no builder in flight - every tree of the pool free, no pause of the GM's
    /// (468 T140) - by name; `None` while a builder is in flight, under a pause, or with no pick.
    pub pick: &'a dyn Fn() -> Option<String>,
    /// [`GRACE_S`], or its knob `LANE_OFFER_GRACE_S`.
    pub grace_s: f64,
}

/// GUESS knob (`LANE_OFFER_GRACE_S`, 468 T184): how long a newly offered pick must stand, no builder in flight, before the wait
/// says it. WHY: a builder's hand-in frees its tree minutes before its final message wakes the session, which then hands out the
/// next pick (its tree held, the offer gone) - so a wake at the hand-in would be a second wake for one event. Ten minutes is above
/// a builder's report-writing after its hand-in (unmeasured, a GUESS) and small against the 2.5-hour stall it ends.
pub const GRACE_S: f64 = 10.0 * 60.0;

/// One wait's reading of the offer: the pick as the wait started (the session has seen it, and the pool-idle Stop names it), and
/// a new one with the time it was first seen.
pub struct Seen {
    before: Option<String>,
    since: Option<(String, f64)>,
}

impl Seen {
    /// The offer as the wait starts.
    #[must_use]
    pub fn start(o: Option<&Offer>) -> Self {
        Self {
            before: o.and_then(|o| (o.pick)()),
            since: None,
        }
    }

    /// The line owed at `now` where a pick other than the starting one has stood `o.grace_s`, no builder in flight; the clock
    /// started again whenever the pick changes or goes.
    pub fn poll(&mut self, o: &Offer, now: f64) -> Option<String> {
        let Some(pick) = (o.pick)().filter(|p| self.before.as_ref() != Some(p)) else {
            self.since = None;
            return None;
        };
        let first = match &self.since {
            Some((p, t)) if *p == pick => *t,
            _ => {
                self.since = Some((pick.clone(), now));
                now
            }
        };
        (now - first >= o.grace_s).then(|| line(self.before.as_deref(), &pick, now - first))
    }
}

/// The line a newly offered pick owes.
fn line(before: Option<&str>, pick: &str, stood: f64) -> String {
    format!(
        "lane: make builder-next offers {pick} with no builder in flight ({:.0} minutes; as this wait started it offered {}) - make builder-next names it",
        stood / 60.0,
        before.unwrap_or("nothing")
    )
}

/// The pick `make builder-next` would offer in the coordinator's tree ([`super::pool_tree`]) with no tree of the pool held and no
/// pause: the name the pool-idle Stop names (an unlisted pick's from its brief list).
pub fn pick(common: &Path) -> impl Fn() -> Option<String> + '_ {
    move || {
        let in_flight = l7r_shared::builder_pool::read(common)
            .iter()
            .any(|t| !t.free());
        if in_flight || l7r_shared::pool_hold::paused(common).is_some() {
            return None;
        }
        let tree = super::pool_tree(common);
        let builders = l7r_shared::builder_queue::builders(Some(&tree));
        named(l7r_shared::builder_queue::idle(&tree, builders))
    }
}

/// The pick an idle verdict names: an unlisted pick's from its brief list, else the entry's; none for any other verdict.
fn named(v: l7r_shared::builder_queue::Verdict) -> Option<String> {
    let l7r_shared::builder_queue::Verdict::Idle(i) = v else {
        return None;
    };
    Some(i.unlisted.first().map_or(i.tasks, |u| u.tasks.clone())).filter(|n| !n.is_empty())
}

#[cfg(test)]
mod tests;
