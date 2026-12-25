// WHEN A QUESTION IS SAID TO THE GM AGAIN. Nothing counts as seen because it was sent, since a message in a long session is easily missed.

use l7r_base::iso::epoch;

use super::{Level, Question};

// GUESS knob (`L7R_GM_BACK_S`): how long after his last message the GM's next one is a return. It also ends the time he is taken to be about.
// PROCESS: GM_REVIEW_AFTER_LANDING.whole_list_on_return
pub const BACK_S: f64 = 3.0 * 3600.0;
// GUESS knob (`L7R_GM_URGENT_S`): how long an urgent question may stand unsaid while he is about.
// PROCESS: GM_REVIEW_AFTER_LANDING.said_until_answered
pub const URGENT_S: f64 = 3600.0;

// The turn that is ending, or the message that opens one.
#[derive(Debug, Clone, Copy)]
pub struct Turn {
    // The GM opened it, so that its end is an answer to him.
    pub his: bool,
    // His message was a return.
    pub back: bool,
    // When he last wrote, and now, in seconds since the epoch.
    pub since: f64,
    pub now: f64,
    // [`BACK_S`] and [`URGENT_S`], or their knobs.
    pub back_s: f64,
    pub urgent_s: f64,
}

// The day of `t` on the GM's clock.
fn day(t: f64) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "a few hours")]
    let offset = l7r_base::iso::gm_utc_offset_hours() as f64 * 3600.0;
    ((t + offset) / 86_400.0).floor()
}

// Whether the urgent question `q` has stood unsaid for `t.urgent_s` while the GM is about, counted from its asking where it was never said.
#[must_use]
pub fn unsaid_too_long(q: &Question, t: &Turn) -> bool {
    let last = if q.said.is_empty() { &q.asked } else { &q.said };
    q.level == Level::Urgent && t.now - t.since < t.back_s && t.now - epoch(last) >= t.urgent_s
}

// Whether the open question `q` must be put to the GM by the end of the turn `t`.
//
// - At any end: one kept, or asked as urgent, since his last message and never said; and an urgent one unsaid too long while he is about.
// - In an answer to him: an urgent one not said since his message, and any other not said on this day of his; on a return, each not said since it.
// PROCESS: GM_REVIEW_AFTER_LANDING.said_until_answered
// PROCESS: GM_REVIEW_AFTER_LANDING.whole_list_on_return
#[must_use]
pub fn due(q: &Question, t: &Turn) -> bool {
    let urgent = q.level == Level::Urgent;
    let said = (!q.said.is_empty()).then(|| epoch(&q.said));
    let new = if urgent { &q.asked } else { &q.kept };
    let unheard = said.is_none() && !new.is_empty() && epoch(new) >= t.since;
    if unheard || unsaid_too_long(q, t) {
        return true;
    }
    if t.back || urgent {
        return t.his && said.is_none_or(|s| s < t.since);
    }
    t.his && said.is_none_or(|s| day(s) < day(t.now))
}
