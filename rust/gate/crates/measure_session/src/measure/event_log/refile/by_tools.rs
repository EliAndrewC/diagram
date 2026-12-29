// The re-file's TOOLS OWNER rule: the lines of the develop tools refresh go to the one task that owns the refresh.
//
// WHY. The refresh (`tools_refresh` in `scripts/hooks/lib/tool-source.sh`) builds in the mirror clone, whose `.tooling/feature.json`
// names whichever feature started last. Before the refresh passed its owner to the writer, its lines were filed by that guess with no
// task, hundreds of them over ten logs. They carry no task, so no rule that goes by a line's task can move them.
//
// THE RULE. A `Phase` line with no `task` goes to [`OWNER`]'s feature as its task, the writer's `fallback` mark dropped, where it is the
// refresh's build (`step` `tool-build`, `name` `l7r-tools`) or the wait before it (`step` `slot-wait`, the next `tool-build` of the same
// clone and session in its log being the refresh's and begun within [`BESIDE_S`] of the wait's end). In the owner's own log it is
// re-tasked in place. A line with a task was filed by its owner and is left, so a second run changes nothing. A clone with no feature of
// the owner's number that has its task places nothing.

use serde_json::{Map, Value};

use super::{text_m, Facts};
use crate::measure::events::ts;

// The refresh's owner, the default of `KARO_TOOLS_OWNER` in `tool-source.sh`.
pub(super) const OWNER: (&str, &str) = ("464", "T62");
// The refresh's `tool-build` name (`build_slot_phase`'s fifth word in `tools_refresh`).
const NAME: &str = "l7r-tools";
// How long after a wait ends its own build may begin. 1 second is a guess between two groups that lie far apart: the refresh's own waits
// were measured to end within 26 ms of its build, and every other wait 15 seconds or more before it.
const BESIDE_S: f64 = 1.0;

// A log's `tool-build` lines: clone, session, start, and whether the refresh's.
#[derive(Default)]
pub(super) struct Builds(Vec<(String, String, f64, bool)>);

impl Builds {
    // The `tool-build` lines of one log's text.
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

    // Is wait `e`'s next build, of its clone and session and within [`BESIDE_S`], the refresh's?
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

// The owner's feature directory where line `e` is the refresh's and carries no task, else None.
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
