// THE BATCH'S END, moved out of `run.rs` whole (464 T44's split: `run.rs` stood at 1,001 lines, one past the file-scale bar):
// [`ended_batch`] writes a batch's `landed` line and its one `owed` line, and [`landed_line`] is the `landed` line's one form,
// shared with `make lane-end` (`crate::end`).

use serde_json::{json, Value};

use super::{done_refs, named, Lane};
use crate::lines::landed_line;
use crate::log::{self, HandIn};
use l7r_lane::lane_wake::INFO;

// The batch's end: each landed change's done ref deleted, the `landed` line (carrying a hold's `hold`, 461 T123) and its one `owed`
// line (`said`, an `integrate` repair's, else the landed line's, ending with the suites the batch filed flaky, 461 T127; none for a
// hold's recheck held again). Its minutes are the batch's gate minutes - the sum of its `run` and `beside` lines (470 T137), an
// earlier runner's too - never the time since this runner took it up, which read 0.1 for a batch of 12.9 run minutes once resumed
// (461 T99).
pub(super) fn ended_batch(
    l: &Lane,
    id: &str,
    changes: &[HandIn],
    landed: &[String],
    said: Option<String>,
    runs: usize,
    hold: Option<&Value>,
) -> Result<(), String> {
    // an ejected change's ref stays for its repair to supersede (461 T136, plan D21's table): `landed` asked less the ejected
    let lane = log::read(l.common);
    let gone = l7r_lane::lane_log::less_ejected(landed.iter().cloned().collect(), &lane);
    // nothing landed: no done ref is read, none being deleted (491 T18: a red merge's end reads no repository)
    let refs = if gone.is_empty() {
        Vec::new()
    } else {
        done_refs(l.common)
    };
    for (name, sha) in refs {
        if gone.contains(&sha) {
            // never under a tree that stands on it, or holds its tasks, at the delete (497 T25)
            let _ = l7r_lane::task_refs::delete(l.common, &name, &sha);
        }
    }
    let lines = log::batches(&lane)
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let (mut fields, ejected, minutes, runs) = landed_line(&lines, id, landed, runs);
    // a hold's recheck held again, nothing landed or ejected, says nothing new (461 T123, `held.rs`)
    let quiet = hold.is_some_and(|h| h["again"] == true)
        && landed.is_empty()
        && ejected == 0
        && said.is_none();
    if let Some(h) = hold {
        fields["hold"] = h.clone();
    }
    l.append("landed", &fields)?;
    if quiet {
        return Ok(());
    }
    // 468 T129: the landed line's own form owes the session nothing (an ejection's repair says itself); a `said` names an action
    // 468 T141: nor does a red merge's end whose repair was mooted as an open one's duplicate (`moot::duplicate`)
    let info = crate::moot::duplicate::owes_nothing(said.as_deref())
        // 477 T511: a stale snapshot's end re-forms by itself (`unowned::past`)
        || said.as_deref().is_some_and(|s| s.contains(super::unowned::past::PAST));
    // 468 T144: a red merge's repair whose builder the runner started (moved: no wake), or whose own line asks it (owes nothing)
    let has = |w: &str| said.as_deref().is_some_and(|s| s.contains(w));
    let (moved, apart) = (
        has(super::snapshot::red::STARTED),
        has(super::snapshot::red::APART),
    );
    let words = said.unwrap_or_else(|| {
        let on: Vec<&HandIn> = changes
            .iter()
            .filter(|h| landed.contains(&h.commit))
            .collect();
        ended(id, &on, ejected, runs, minutes)
    }) + &log::flaky_said(&lines);
    let mut fields = json!({"batch": id, "line": words});
    if info || apart {
        fields[INFO] = json!(true);
    }
    if moved {
        fields[l7r_lane::lane_wake::agent::MOVED] = json!(true);
    }
    l.append("owed", &fields)
}

// The `owed` line of batch `id` ended with `on` landed and `ejected` changes ejected.
fn ended(id: &str, on: &[&HandIn], ejected: usize, runs: usize, minutes: f64) -> String {
    let out = if ejected == 0 {
        String::new()
    } else {
        format!(", {ejected} ejected")
    };
    if on.is_empty() {
        return format!(
            "lane: batch {id} ended - nothing landed{out} ({runs} run(s), {minutes} minutes)"
        );
    }
    format!(
        "lane: batch {id} landed - {} ({} change(s){out}, {runs} run(s), {minutes} minutes)",
        named(on),
        on.len()
    )
}

#[cfg(test)]
mod tests;
