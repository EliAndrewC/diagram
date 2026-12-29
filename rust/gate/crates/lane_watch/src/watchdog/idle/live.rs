// What the idle check (`super`) reads of the live clone: what waits on `staging` and since when, the runner's locks, the lane hold and
// the repair that promotion waits on.

use std::path::Path;

use karo_lane::deliberate;
use karo_lane::lane_log::promotion::held_short;
use karo_queue::builder_queue::repairs;
use karo_queue::handout::idle::left::waits_behind;

use super::{idle, Bounds, Repair, Seen, Staged, TASK};
use crate::supervised::{self, Which};
use crate::tier::TIER;
use crate::wake::promotion::{tier_alive_of, unheld_of};
use crate::watchdog::progress::live::arrived;
use crate::watchdog::Finding;

// What waits on `staging` under `common`; none where nothing does or a branch is missing. The oldest change arrived with the first of
// `staging`'s moves, back from its last, that put its tip on a change still waiting. Where the reflog tells nothing the change's own
// commit time stands in, which can be earlier.
#[must_use]
pub fn staged(common: &Path) -> Option<Staged> {
    let (_, changes) = crate::waiting::ahead(common)?;
    let (oldest, tip) = (changes.first()?, changes.last()?);
    let waits: std::collections::HashSet<&str> = changes.iter().map(|c| c.sha.as_str()).collect();
    let since = arrived(common, "refs/heads/staging", &waits).unwrap_or(oldest.at);
    let subject: String = oldest.subject.chars().take(60).collect();
    Some(Staged {
        tip: tip.sha.clone(),
        count: changes.len(),
        oldest: format!("{} {subject}", oldest.sha.get(..10).unwrap_or(&oldest.sha)),
        since,
    })
}

// How the repair `id` stands under `common`. One that the lane's runner owns counts as worked, as the unheld repairs' line has it. One whose
// task's tree is held on a brief that does not name it is not: it waits for that builder to take it up or to end.
// PROCESS: `COORDINATOR_KEPT_AWAKE.promotion_idle`
#[must_use]
pub fn repair(common: &Path, id: &str) -> Repair {
    if let Some(task) = id.strip_prefix(TASK) {
        return worked(common, task);
    }
    if let Some(o) = unheld_of(common)().into_iter().find(|o| o.id == id) {
        return Repair::Unworked(o.why);
    }
    let Some(r) = repairs::open(common).into_iter().find(|r| r.id == id) else {
        return Repair::Closed;
    };
    waits_behind(common, &r).map_or(Repair::Worked, |t| {
        Repair::Unworked(format!(
            "it waits for the builder of {} in {}, whose brief does not name it",
            t.holder(),
            t.tree.display()
        ))
    })
}

// Whether a builder's tree holds the open `task` (`S2073`, `527 T14`), which holds the snapshots until it is closed.
fn worked(common: &Path, task: &str) -> Repair {
    let (feature, id) = task
        .split_once(' ')
        .unwrap_or((karo_text::names::STANDALONE, task));
    if karo_text::builder_pool::holding(common, feature, id).is_some() {
        Repair::Worked
    } else {
        Repair::Unworked("no builder's tree holds it".to_owned())
    }
}

// The file that keeps when promotion was last seen held on purpose, in the lane's directory: its epoch seconds.
const HELD: &str = "promotion-held";

// When promotion was last seen held on purpose under `common`; none where it never was.
fn held(common: &Path) -> Option<f64> {
    let kept = std::fs::read_to_string(karo_text::names::lane_dir(common).join(HELD)).ok()?;
    kept.trim().parse().ok()
}

// Keeps that promotion is held on purpose at `now`. A write that fails is passed over: the clock then starts earlier, and an idle
// promotion is said too soon, never missed.
fn holding(common: &Path, now: f64) {
    let _ = std::fs::write(
        karo_text::names::lane_dir(common).join(HELD),
        now.to_string(),
    );
}

// The finding of promotion idle under `common` at `now` ([`idle`]); none where it is not, or was said this period.
#[must_use]
pub fn found(common: &Path, now: f64, b: &Bounds) -> Option<Finding> {
    let staged = staged(common)?;
    let lines = crate::log::read(common);
    let short = || {
        let own = lines.iter().rev().filter(|l| l["tier"] == TIER);
        held_short(own, common).map(|w| w["repair"].as_str().unwrap_or_default().to_owned())
    };
    let seen = Seen {
        lines: &lines,
        staged: &staged,
        runner: tier_alive_of(common)(),
        supervisor: supervised::held(common, Which::Check),
        hold: karo_lane::lane_hold::read(common)
            .filter(|_| deliberate::held(common, deliberate::Tier::Promotion))
            .map(|h| h.said(now)),
        short: &short,
        repair: &|id| repair(common, id),
        held: held(common),
        holding: &|| holding(common, now),
    };
    idle(&seen, &super::super::lines(common), now, b)
}
