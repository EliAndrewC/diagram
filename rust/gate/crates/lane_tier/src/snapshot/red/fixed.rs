// A RED MENDED ON `staging` ENDS ITS BISECTION (497 T78): a hand-in `staging` holds, the snapshot lacks and nothing has ejected since
// that NAMES THE RED ends the search - nothing ejected, one line that owes nothing - and the next snapshot, which holds it, judges it.
// Asked before each check of a prefix and once more before a change is charged (`bisect.rs`).
//
// IT NAMES THE RED where its subject names the snapshot's id or one of the red units, each a whole word, or where it answers a repair
// entry filed for the snapshot, or an `integrate` one (a fix on top, as `stands.rs` reads) sharing a unit. A `fix` entry sharing a unit
// is another change's: the one it mends was reverted, so this snapshot's red is not that change's. A FILING is no hand-in: no `done` line
// names its commit.
//
// WHY: check-3370 (2026-12-20, 18 changes) was red at 09:24Z in three cases its output placed on no change. 497 T74, its subject naming
// check-3370, mended all three and was on `staging` at 09:42Z, 75 s into the second prefix; the first had run 13.9 min. The search never
// read `staging`, though its line said a fix handed in ends the wait sooner, until the session stopped the lane by hand.
//
// A CHECK UNDER WAY IS NOT STOPPED: it runs in the runner's own process group, which a stop of the lane ends whole; a group of its own
// would outlive that stop. So the wait left is at most the one check's. A hand-in that names the red and does not mend it costs one
// snapshot, red again and bisected under its own id.

use std::path::Path;

use l7r_gate_land::land::branches::{short, STAGING};
use l7r_lane::lane_log::{ejected, names};
use l7r_queue::builder_queue::repairs::INTEGRATE;
use serde_json::{json, Value};

use super::{git, line, Snap, Tier, RED};
use crate::log;

// The hand-in a red is mended by: its commit, its `done` line's tasks and the repair it answers.
#[derive(Debug)]
pub(super) struct Fixed {
    commit: String,
    whose: String,
    repair: Option<String>,
}

// Whether `text` holds `word` whole: no letter or digit against either end of it (`check-337` is no word of `check-3370's`).
fn says(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text.match_indices(word).any(|(i, _)| {
        !part(text[..i].chars().next_back()) && !part(text[i + word.len()..].chars().next())
    })
}

// Whether the repair `id` was filed for the snapshot `batch`, or mends one of `units` on top (the module's doc).
fn answers(entries: &[Value], id: &str, batch: &str, units: &[String]) -> bool {
    entries.iter().filter(|e| e["repair"] == id).any(|e| {
        let shares = e["units"]
            .as_array()
            .is_some_and(|us| us.iter().any(|u| units.iter().any(|x| u == x.as_str())));
        e["batch"] == batch || (e["kind"] == INTEGRATE && shares)
    })
}

// The newest hand-in on `staging` since the snapshot was cut that names its red, in `units` (the module's doc); none where git cannot
// say.
pub(super) fn on_staging(common: &Path, snap: &Snap, units: &[String]) -> Option<Fixed> {
    let range = format!("{}..{STAGING}", snap.s);
    let since = git(snap.tree, &["log", "--format=%H %s", &range])?;
    if since.is_empty() {
        return None;
    }
    let (pool, lane, entries) = (
        log::pool(common),
        log::read(common),
        crate::repairs::read(common),
    );
    since
        .lines()
        .filter_map(|l| l.split_once(' '))
        .find_map(|(commit, subject)| {
            let done = pool.iter().find(|l| {
                l["event"] == "done"
                    && (l["handed_in"] == true || l["repair_of"].is_string())
                    && l["commit"].as_str().is_some_and(|c| names(commit, c))
            })?;
            let repair = done["repair_of"].as_str();
            let named = says(subject, snap.id)
                || units.iter().any(|u| says(subject, u))
                || repair.is_some_and(|r| answers(&entries, r, snap.id, units));
            (named && !ejected(commit, &lane)).then(|| Fixed {
                commit: commit.to_owned(),
                whose: done["detail"].as_str().unwrap_or_default().to_owned(),
                repair: repair.map(str::to_owned),
            })
        })
}

// The one line of the search `fixed` ended, owing nothing.
pub(super) fn said(t: &Tier, snap: &Snap, fixed: &Fixed) -> Result<(), String> {
    let answers = fixed
        .repair
        .as_ref()
        .map_or_else(String::new, |r| format!(", repair {r}'s"));
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} - mended since by {} ({}){answers}, handed in on staging: its bisection ended, nothing ejected, and the next snapshot, which holds the fix, judges it; its output {}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        fixed.whose,
        short(&fixed.commit),
        snap.attempt.display()
    );
    let mut owed = json!({"id": snap.id, "snapshot": snap.s, "why": RED, "fixed": fixed.commit, "line": text, "info": true});
    if let Some(r) = &fixed.repair {
        owed["repair"] = json!(r);
    }
    line(t.common, "owed", &owed)
}

#[cfg(test)]
mod tests;
