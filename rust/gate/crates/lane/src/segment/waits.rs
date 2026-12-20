// PROMOTION HELD FOR AN EJECTED CHANGE'S REPAIR, SAID (494 T52; the wait itself is `lane_tier/src/snapshot/waits.rs`, 470 T36): a hand-in
// on `staging` was built on a change ejected since, and `develop` stands at the commit before it until that change's repair is handed
// in. The status line reads `promotion: 19 queued (stuck - ejected change: r634 running)`, in the stuck causes' form (`stuck.rs`), and
// `make lane` names the hand-in, the ejected change, the repair and its builder's tree. WHY: from 02:08Z 2026-12-19 no check
// started for nearly an hour and both said the count alone.
//
// HELD ([`held`]): a wait stands and `develop` has reached the commit it is cut to (`promotion::held_short`), and `staging` holds more. Before
// that the tier still runs what stands short of the cut, and its snapshot's own state is said. A DECISION.

use std::path::Path;

use l7r_lane::lane_log::promotion;
use serde_json::Value;

use super::{staged_after, stuck};

// The wait that holds promotion, from the tier's lines `newest` first and the branches read from `cwd`.
pub(super) fn held<'a>(newest: impl Iterator<Item = &'a Value>, cwd: &Path) -> Option<&'a Value> {
    let wait = promotion::held_short(newest, cwd)?;
    (staged_after(cwd, "develop") > 0).then_some(wait)
}

// `make lane`'s line of the wait that holds promotion under `common`; empty where none does.
#[must_use]
pub fn status_line(common: &Path, cwd: &Path) -> String {
    let own = crate::tier::lines(common);
    let Some(wait) = held(own.iter().rev(), cwd) else {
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
    // 497 T61: a red change whose revert could not be made waits on itself, for its repair fixed on top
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
