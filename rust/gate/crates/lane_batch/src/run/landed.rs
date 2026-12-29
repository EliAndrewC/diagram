// The end of a batch: its `landed` line and its one `owed` line. The `landed` line has one form, [`landed_line`], which `make
// lane-end` writes too (`rust/gate/crates/lane/src/end.rs`).

use serde_json::{json, Value};

use super::{done_refs, named, Lane};
use crate::lines::landed_line;
use crate::log::{self, HandIn};
use karo_lane::lane_wake::INFO;

// Ends a batch. Each landed change's done ref is deleted, then the `landed` line is written, with a hold's `hold`, and its one
// `owed` line: `said` where the caller gives one, else the landed line's own words, and after either the suites the batch filed as
// flaky. No `owed` line is written for a hold's recheck that is held again with nothing landed or ejected.
//
// The minutes are the batch's gate minutes, the sum of its `run` and `beside` lines, an earlier runner's among them. The time
// since this runner took the batch up would leave out all that a resumed batch ran before.
pub fn ended_batch(
    l: &Lane,
    id: &str,
    changes: &[HandIn],
    landed: &[String],
    said: Option<String>,
    runs: usize,
    hold: Option<&Value>,
) -> Result<(), String> {
    // an ejected change's ref stays, for its repair's hand-in to supersede
    let lane = log::read(l.common);
    let gone = karo_lane::lane_log::less_ejected(landed.iter().cloned().collect(), &lane);
    // with nothing landed no ref is deleted, so none is read and the repository is left alone
    let refs = if gone.is_empty() {
        Vec::new()
    } else {
        done_refs(l.common)
    };
    for (name, sha) in refs {
        if gone.contains(&sha) {
            // a ref is left where a tree stands on it or holds its tasks
            let _ = karo_lane::task_refs::delete(l.common, &name, &sha);
        }
    }
    let lines = log::batches(&lane)
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let (mut fields, ejected, minutes, runs) = landed_line(&lines, id, landed, runs);
    // a hold's recheck that is held again, with nothing landed or ejected, says nothing new (`held.rs`)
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
    // the landed line's own words owe the session nothing, since an ejection's repair says itself. A `said` names an action,
    // except in three cases: a red merge whose repair duplicates one already open, a stale snapshot, and a wait on `develop` that a tip
    // answered, the last two's batches forming again by themselves
    let info = crate::moot::duplicate::owes_nothing(said.as_deref())
        // the stale snapshot's end, and the answered wait's
        || said.as_deref().is_some_and(|s| {
            s.contains(super::unowned::past::PAST) || s.contains(super::unowned::develop::ANSWERS)
        });
    // a red merge's repair whose builder the runner started wakes nobody (`moved`), and one whose own line asks for its builder
    // owes nothing here (`apart`)
    let has = |w: &str| said.as_deref().is_some_and(|s| s.contains(w));
    let (moved, apart) = (
        has(super::snapshot_base::STARTED),
        has(super::snapshot_base::APART),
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
        fields[karo_lane::lane_wake::agent::MOVED] = json!(true);
    }
    l.append("owed", &fields)
}

// The `owed` line of batch `id`, ended with `on` landed and `ejected` changes ejected.
fn ended(id: &str, on: &[&HandIn], ejected: usize, runs: usize, minutes: f64) -> String {
    let out = if ejected == 0 {
        String::new()
    } else {
        format!(", {ejected} ejected")
    };
    if on.is_empty() {
        return format!(
            "lane: batch {id} ended - nothing landed{out} ({runs} run(s), {minutes} minutes beside the builders)"
        );
    }
    format!(
        "lane: batch {id} landed - {} ({} change(s){out}, {runs} run(s), {minutes} minutes beside the builders)",
        named(on),
        on.len()
    )
}

#[cfg(test)]
mod tests;
