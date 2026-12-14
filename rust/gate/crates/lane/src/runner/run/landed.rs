//! THE BATCH'S END, moved out of `run.rs` whole (464 T44's split: `run.rs` stood at 1,001 lines, one past the file-scale bar):
//! [`ended_batch`] writes a batch's `landed` line and its one `owed` line, and [`landed_line`] is the `landed` line's one form,
//! shared with `make lane-end` (`crate::end`).

use serde_json::{json, Value};

use super::{done_refs, git, named, Lane};
use crate::log::{self, HandIn};
use l7r_shared::lane_wake::INFO;

/// The batch's end: each landed change's done ref deleted, the `landed` line (carrying a hold's `hold`, 461 T123) and its one `owed`
/// line (`said`, an `integrate` repair's, else the landed line's, ending with the suites the batch filed flaky, 461 T127; none for a
/// hold's recheck held again). Its minutes are the batch's gate minutes - the sum of its `run` and `beside` lines (470 T137), an
/// earlier runner's too - never the time since this runner took it up, which read 0.1 for a batch of 12.9 run minutes once resumed
/// (461 T99).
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
    let gone = l7r_shared::lane_log::less_ejected(landed.iter().cloned().collect(), &lane);
    for (name, sha) in done_refs(l.common) {
        if gone.contains(&sha) {
            let _ = git(l.common, &["update-ref", "-d", &name, &sha]);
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
        fields[l7r_shared::lane_wake::agent::MOVED] = json!(true);
    }
    l.append("owed", &fields)
}

/// THE `landed` LINE of batch `id` (its `lines`, from its `batch` line on) ended with `landed`: every change its `eject` lines name
/// listed as ejected, its runs ([`counted`]) and its minutes ([`batch_minutes`]: its `run` and `beside` lines') - with that count
/// of ejected, those minutes and those runs. The one form [`ended_batch`] and `make lane-end` (`crate::end`, 464 T44) both write,
/// so every reader of the lane's log reads either ended.
pub(crate) fn landed_line(
    lines: &[Value],
    id: &str,
    landed: &[String],
    runs: usize,
) -> (Value, usize, f64, usize) {
    let runs = counted(lines, runs);
    let ejected: Vec<String> = lines
        .iter()
        .filter(|x| x["event"] == "eject")
        .filter_map(|x| x["change"].as_str().map(str::to_owned))
        .collect();
    let minutes = batch_minutes(lines);
    let n = ejected.len();
    (
        json!({"batch": id, "landed": landed, "ejected": ejected, "runs": runs, "minutes": minutes}),
        n,
        minutes,
        runs,
    )
}

/// THE BATCH'S MINUTES (470 T137): the sum of its `run` lines' and its `beside` lines' minutes, to a tenth - every gate it ran, as
/// [`counted`] counts its runs. WHY: lane-214 (2026-12-05) gated 9.9 and 3.4 minutes beside its review and its fix-up check, then
/// landed by a 1.4-minute `run` on the second's stamp, and its landed line read `1.4 minutes`, the `run` lines alone.
pub(crate) fn batch_minutes(lines: &[Value]) -> f64 {
    let minutes: f64 = lines
        .iter()
        .filter(|x| x["event"] == "run" || x["event"] == "beside")
        .filter_map(|x| x["minutes"].as_f64())
        // a fold from 0.0: an empty `sum` is -0.0, which prints `-0 minutes`
        .fold(0.0, |a, m| a + m);
    (minutes * 10.0).round() / 10.0
}

/// The batch's runs (470 T132): every gate run its `lines` hold as the status segment counts them ([`crate::segment::gate_runs`]:
/// each `beside` and each `run` but a landing's on a gate beside it), and each attempt of the runner's own count `runs` (its `run`
/// lines' and its own steps') that no `run` line holds yet. WHY: lane-214 (2026-12-05) gated beside its review and again beside its
/// fix-up's check, then landed on that gate's stamp, and its landed line read `1 run(s)`, the `run` lines alone.
pub(crate) fn counted(lines: &[Value], runs: usize) -> usize {
    let logged = lines.iter().filter(|x| x["event"] == "run").count();
    crate::segment::gate_runs(lines).0 + runs.saturating_sub(logged)
}

/// The `owed` line of batch `id` ended with `on` landed and `ejected` changes ejected.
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
