// Promotion held for the repair of an ejected change, as the status line and `make lane` say it; the wait itself is
// `rust/gate/crates/lane_tier/src/snapshot/waits.rs`. A hand-in on `staging` was built on a change that has been ejected since,
// and `develop` stays at the commit before that hand-in until the ejected change's repair is handed in. A red change that could
// not be reverted waits for its own repair in the same way. With only the count of the queue shown, that would look like a stall
// with no cause.
//
// It counts as held once `develop` has reached the wait's `cut`, the last commit before the waiting hand-in
// (`promotion::held_short`), and `staging` holds more. Before that the tier still runs what stands short of the cut, and its
// snapshot's own state is said.

use std::path::Path;

use karo_lane::lane_log::promotion;
use serde_json::Value;

use super::stuck;
use crate::asks::Asks;

// The wait that holds promotion, from the tier's lines `newest` first and the branches as `asks` gives them: the standing wait once
// `develop` has reached the commit it is cut to (`promotion::held_short`), while `staging` holds more.
pub(super) fn held<'a>(
    newest: impl Iterator<Item = &'a Value>,
    asks: &dyn Asks,
) -> Option<&'a Value> {
    let wait = promotion::standing(newest)?;
    let short = asks.holds("develop", wait["cut"].as_str()?) && asks.staged_after("develop") > 0;
    short.then_some(wait)
}

// `make lane`'s line of the wait that holds promotion under `common`; empty where none does.
#[must_use]
pub(crate) fn status_line(common: &Path, asks: &dyn Asks) -> String {
    let own = crate::tier::lines(common);
    let Some(wait) = held(own.iter().rev(), asks) else {
        return String::new();
    };
    let short = |k: &str| {
        let sha = wait[k].as_str().unwrap_or_default();
        sha.get(..10).unwrap_or(sha).to_owned()
    };
    let repair = wait["repair"].as_str().unwrap_or_default();
    let on = if repair.is_empty() {
        "the round arbiter's ruling on it".to_owned()
    } else {
        let mut repairs = stuck::Repairs::new(common);
        let state = repairs.state(repair);
        let tree = repairs
            .tree(repair)
            .map(|t| format!(", its builder's tree {t}"))
            .unwrap_or_default();
        format!("repair {repair} ({state}{tree})")
    };
    // a red change whose revert could not be made waits on itself, until a repair built on top of it is handed in
    if wait["change"] == wait["on"] {
        return format!(
            "lane: promotion waits: hand-in {} is red and could not be reverted; it waits for {on}\n",
            short("change")
        );
    }
    format!(
        "lane: promotion waits: hand-in {} was built on {}, ejected since; it waits for {on}\n",
        short("change"),
        short("on")
    )
}
