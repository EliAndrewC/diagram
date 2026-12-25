// A batch step that forms no batch while hand-ins wait says why. Without that a runner that declines for an hour looks the same as
// one that is forming a batch, and someone stops and restarts it by hand.
//
// The states that decline are: the lane's tree held by another, every waiting hand-in put off or cut short of a change it is built
// on, the runner's build behind the tree's tool, `develop` with no tip, the snapshot's quiet rule, a taking of main in flight, and
// a last batch that ended on files no change holds, until that check is answered at `develop`'s tip.
//
// - A state writes one `declines` line, with its `why` and with `at` on the runner's clock. It writes no second one while the last
//   `declines` line since the last `batch` line names the same state and has not been cleared.
// - A step that no longer declines where a state stood writes one `declines` line marked `cleared`.
// - A state that has stood [`OWED_S`] writes one `owed` line (`why` [`OWED`]), which wakes the session, once a state.

use serde_json::{json, Value};

use super::Lane;
use crate::log;

// The lane log's event a declining step writes.
pub const EVENT: &str = "declines";
// The `why` of the `owed` line a decline past [`OWED_S`] writes.
pub const OWED: &str = "declines";
// GUESS knob: the seconds a declining state may stand before the session is woken for it. The longest honest wait is on a run of
// the correctness tier, and 15 minutes is about the slowest of those measured (15.4 minutes); a batch that can form does so in 1.5
// to 2.4 minutes.
// PROCESS: `COORDINATOR_KEPT_AWAKE.decline_said`
// PROCESS: LANE_CARRIED_PAST_A_STICK.stalled_main_owned
pub const OWED_S: f64 = 15.0 * 60.0;

// The lines of `lane` since its last `batch` line: the stretch a decline is read in.
fn stretch(lane: &[Value]) -> &[Value] {
    let from = lane
        .iter()
        .rposition(|l| l["event"] == "batch")
        .map_or(0, |i| i + 1);
    &lane[from..]
}

// The state `why`'s first line in the stretch `lines`, with its index: the earliest of the run of `declines` lines naming it, back
// to another state, a clearing or the batch.
fn first<'a>(lines: &'a [Value], why: &str) -> Option<(usize, &'a Value)> {
    lines
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, x)| x["event"] == EVENT)
        .take_while(|(_, x)| x["cleared"] != true && x["why"] == why)
        .last()
}

// The runner's clock when the declining state `why` began, where it stands in `lane` (`snapshot/stalled.rs` asks); none where no
// line of the stretch names it.
#[must_use]
pub fn since(lane: &[Value], why: &str) -> Option<f64> {
    first(stretch(lane), why).and_then(|(_, x)| x["at"].as_f64())
}

// The `declines` line standing in `lane`: the last of the stretch, where it is no `cleared` one.
#[must_use]
pub fn standing(lane: &[Value]) -> Option<&Value> {
    stretch(lane)
        .iter()
        .rfind(|l| l["event"] == EVENT)
        .filter(|l| l["cleared"] != true)
}

// The step's end (`super::step`): `why` the state it declined in, or none - its line, and its `owed` line where due; else a
// standing decline cleared.
//
// # Errors
//
// A line that could not be written.
// PROCESS: `COORDINATOR_KEPT_AWAKE.decline_said`
pub fn after(l: &Lane, why: Option<&str>) -> Result<(), String> {
    let lane = log::read(l.common);
    let now = (l.now)();
    let Some(why) = why else {
        if standing(&lane).is_some() {
            l.append(EVENT, &json!({"cleared": true, "at": now}))?;
        }
        return Ok(());
    };
    if standing(&lane).is_none_or(|s| s["why"] != why) {
        l.append(EVENT, &json!({"why": why, "at": now}))?;
    }
    let lane = log::read(l.common);
    let lines = stretch(&lane);
    let first = first(lines, why);
    // none only if the line just written could not be read back: then the state has stood no time and owes nothing
    let (i, since, utc) = first.map_or((lines.len(), now, ""), |(i, x)| {
        (
            i,
            x["at"].as_f64().unwrap_or(now),
            x["utc"].as_str().unwrap_or_default(),
        )
    });
    let said = lines[i..]
        .iter()
        .any(|x| x["event"] == "owed" && x["why"] == OWED);
    if said || now - since < OWED_S {
        return Ok(());
    }
    let minutes = ((now - since) / 60.0).round();
    let note = format!(
        "lane: no batch formed for {minutes} minutes with hand-ins waiting (since {utc}) - the runner declines: {why}"
    );
    l.append("owed", &json!({"why": OWED, "since": utc, "line": note}))
}

// `make lane`'s line of the standing decline (`lane.rs`'s `status`): empty where none stands.
#[must_use]
pub fn status_line(lane: &[Value]) -> String {
    standing(lane).map_or_else(String::new, |s| {
        format!(
            "lane: no batch formed since {} - the runner declines: {}\n",
            s["utc"].as_str().unwrap_or_default(),
            s["why"].as_str().unwrap_or_default()
        )
    })
}

#[cfg(test)]
mod tests;
