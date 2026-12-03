//! The re-file's TOOLS OWNER rule (feature 470 T81): the develop tools refresh's lines go to their one owner, 464 T62.
//!
//! WHY. The refresh (`tool-source.sh`'s `tools_refresh`) builds in the mirror clone, whose `.specify/feature.json` names whichever
//! feature started last, so before 470 T74 gave it an owner (`L7R_TOOLS_OWNER`, `--feature 464 --task T62`) the writer filed its
//! `tool-build` line named `l7r-tools`, and the `slot-wait` its own Phase call wrote beside it, by that guess: 562 such builds sat in
//! ten logs, none with a task (358: 95, 464: 252, 471: 119, 474: 34, 475: 28, 463: 13, 461: 10, 462: 5, 465: 3, 467: 3; observed
//! 2026-12-02, method: every log's `Phase` lines named `l7r-tools` counted). Most were written after 451 T56's writer
//! ([`super::WRITER_SINCE`]), so the fallback rule leaves them.
//!
//! THE RULE. A `Phase` line with no `task` that is the refresh's build (`step` `tool-build`, `name` `l7r-tools`) or its wait (`step`
//! `slot-wait` whose next `tool-build` of the same clone and session in its log, begun within [`BESIDE_S`] of the wait's end, is the
//! refresh's) goes to [`OWNER`]'s feature as its task, the writer's `fallback` mark dropped; in the owner's own log it is re-tasked
//! in place. A line with a task - 470 T74's writer's, or an owner the knob named - is left, so the rule is idempotent. A clone with no
//! owner feature (no single `specs/464-*` holding `T62`) places nothing.

use serde_json::{Map, Value};

use super::{text_m, Facts};
use crate::measure::events::ts;

/// The refresh's owner, as `tool-source.sh`'s `L7R_TOOLS_OWNER` default names it (470 T74).
pub(super) const OWNER: (&str, &str) = ("464", "T62");
/// The refresh's `tool-build` name (`build_slot_phase`'s fifth word in `tools_refresh`).
const NAME: &str = "l7r-tools";
/// How long after a wait ends its own build may begin. GUESS knob: 1 s. Of the 175 waits whose next build of their clone and
/// session in their log was the refresh's, 167 began within 26 ms; the other 8 began 15 s or more later - another build's waits
/// (2026-12-02, method: every log's `slot-wait` against the nearest later `tool-build` of its clone and `sid`).
const BESIDE_S: f64 = 1.0;

/// A log's `tool-build` lines: clone, session, start, and whether the refresh's.
#[derive(Default)]
pub(super) struct Builds(Vec<(String, String, f64, bool)>);

impl Builds {
    /// The `tool-build` lines of one log's text.
    pub(super) fn of(body: &str) -> Self {
        Self(
            body.lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .filter_map(|v| {
                    let e = v.as_object()?;
                    if text_m(e, "ev") != "Phase" || text_m(e, "step") != "tool-build" {
                        return None;
                    }
                    let t0 = ts(&text_m(e, "t0")).ok()?;
                    Some((
                        text_m(e, "clone"),
                        text_m(e, "sid"),
                        t0,
                        text_m(e, "name") == NAME,
                    ))
                })
                .collect(),
        )
    }

    /// Is wait `e`'s next build, of its clone and session and within [`BESIDE_S`], the refresh's?
    fn after(&self, e: &Map<String, Value>) -> bool {
        let Ok(t1) = ts(&text_m(e, "t1")) else {
            return false;
        };
        let (clone, sid) = (text_m(e, "clone"), text_m(e, "sid"));
        self.0
            .iter()
            .filter(|(c, s, t0, _)| *c == clone && *s == sid && *t0 >= t1 && *t0 - t1 < BESIDE_S)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .is_some_and(|b| b.3)
    }
}

/// The owner's feature directory where line `e` is the refresh's and carries no task, else None.
pub(super) fn place(facts: &mut Facts, builds: &Builds, e: &Map<String, Value>) -> Option<String> {
    if text_m(e, "ev") != "Phase" || !text_m(e, "task").is_empty() {
        return None;
    }
    let ours = match text_m(e, "step").as_str() {
        "tool-build" => text_m(e, "name") == NAME,
        "slot-wait" => builds.after(e),
        _ => false,
    };
    if !ours {
        return None;
    }
    let to = facts.named(OWNER.0)?;
    facts.has(&to, OWNER.1).then_some(to)
}
