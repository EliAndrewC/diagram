// A red mended on `staging` ends its bisection. Where `staging` holds a hand-in that names the red, that the snapshot lacks and
// that nothing has ejected since, the search ends with nothing ejected and one line that owes nothing, and the next snapshot,
// which holds the hand-in, judges it. Without this the search goes on for hours over a red that is already repaired. It is asked
// before each check of a prefix and once more before a change is charged (`bisect.rs`).
//
// A fix that names nothing, or was filed with no `done` line, is found by its green (`tip.rs`'s `mends`), and ends the search the same
// way.
//
// A hand-in names the red where its subject names the snapshot's id or one of the red units, each a whole word, or where it
// answers a repair entry filed for the snapshot, or an `integrate` one (a fix on top, as `stands.rs` reads) sharing a unit. A
// `fix` entry sharing a unit is another change's: the change it mends was reverted, so this snapshot's red is not that change's.
// A filing is no hand-in, since no `done` line names its commit.
//
// A check under way is not stopped. It runs in the runner's own process group, which a stop of the lane ends whole; a group of
// its own would outlive that stop. So the wait left is at most that one check's. A hand-in that names the red and does not mend
// it costs one snapshot, red again and bisected under its own id.

use std::path::Path;

use karo_gate_land_base::branches::{short, STAGING};
use karo_lane::lane_log::{ejected, names};
use karo_queue::builder_queue::repairs::INTEGRATE;
use serde_json::{json, Value};

use super::tip::Answered;
use super::{git, line, Snap, Tier, RED};
use crate::log;

// What a red is mended by: the hand-in's commit, or `staging`'s tip where the red's own tests pass there; how it is known, in words;
// and the repair it answers.
#[derive(Debug)]
pub(super) struct Fixed {
    pub commit: String,
    pub how: String,
    pub repair: Option<String>,
    // what of the red it answers: a hand-in that names units, those alone
    pub of: Answered,
}

impl Fixed {
    // A whole red that `staging`'s tip passes, `green` the words for its runs.
    pub(super) fn on_tip((tip, green): (String, String)) -> Self {
        Self {
            commit: tip,
            how: format!("on staging, {green}"),
            repair: None,
            of: Answered::All,
        }
    }
}

// Whether `text` holds `word` whole: no letter or digit against either end of it (`check-337` is no word of `check-3370's`).
fn says(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text.match_indices(word).any(|(i, _)| {
        !part(text[..i].chars().next_back()) && !part(text[i + word.len()..].chars().next())
    })
}

// What the repair `id` answers of the red `units`: the whole red where it was filed for the snapshot `batch`, where one is given, else those it
// mends on top (the module's doc); none where it is another red's.
fn answers(entries: &[Value], id: &str, batch: Option<&str>, units: &[String]) -> Option<Answered> {
    let mut on_top = Vec::new();
    for e in entries.iter().filter(|e| e["repair"] == id) {
        if batch.is_some_and(|b| e["batch"] == b) {
            return Some(Answered::All);
        }
        let has = |u: &&String| {
            let mut all = e["units"].as_array().into_iter().flatten();
            e["kind"] == INTEGRATE && all.any(|x| x == u.as_str())
        };
        on_top.extend(units.iter().filter(has).cloned());
    }
    (!on_top.is_empty()).then_some(Answered::Units(on_top))
}

// The newest hand-in on `staging` since the snapshot was cut that names its red, in `units` (the module's doc); none where git cannot
// say.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search
pub(super) fn on_staging(common: &Path, snap: &Snap, units: &[String]) -> Option<Fixed> {
    let range = format!("{}..{STAGING}", snap.s);
    let since = git(snap.tree, &["log", "--format=%H %s", &range])?;
    if since.is_empty() {
        return None;
    }
    // the snapshot's name is no mend of a part of its red: `develop`'s repair of the other part names it too
    let whole = snap.part.is_none().then_some(snap.id);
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
            let whole_named = whole
                .is_some_and(|id| says(subject, id))
                .then_some(Answered::All);
            let of = whole_named
                .or_else(|| repair.and_then(|r| answers(&entries, r, whole, units)))
                .or_else(|| {
                    let said = units.iter().filter(|u| says(subject, u));
                    let said: Vec<String> = said.cloned().collect();
                    (!said.is_empty()).then_some(Answered::Units(said))
                })?;
            (!ejected(commit, &lane)).then(|| Fixed {
                of,
                commit: commit.to_owned(),
                how: format!(
                    "by {} ({}){}, handed in on staging",
                    done["detail"].as_str().unwrap_or_default(),
                    short(commit),
                    repair.map_or_else(String::new, |r| format!(", repair {r}'s"))
                ),
                repair: repair.map(str::to_owned),
            })
        })
}

// The one line of the search `fixed` ended, owing nothing.
pub(super) fn said(t: &Tier, snap: &Snap, fixed: &Fixed) -> Result<(), String> {
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} - mended since {}: its bisection ended, nothing ejected, and the next snapshot, which holds the fix, judges it; its output {}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        fixed.how,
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
