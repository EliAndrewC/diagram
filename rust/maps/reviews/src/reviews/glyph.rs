// A glyph check is due on the feature's hour and not on each occasion: a feature that takes longer than an hour owes one after every
// hour, all its glyph units together. The clock is `<git dir>/glyph-clock.json`, `{<feature>: {"batch_at", "batch"}}`.
// The push's refusal marks the work as landing (`glyph-landing-<feature>`), and the pair guard's dispatches are `pairing-state.json`'s
// `dispatched`.

use karo_text::env::Rooted;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::owed::Unit;
use super::readings::Readings;
use super::{as_float, gitdir, int_of, local_time, now, read_object, write_json};
use karo_gate_checkpoint::feature_clock::{active_feature, entry, feature_start, PAIRING};

// An hour of the feature's time.
// PROCESS: GLYPH_CHECK_HOURLY.due_on_hour
pub const GLYPH_HOUR_S: f64 = 3600.0;
// The clock, in the git dir.
pub const CLOCK: &str = "glyph-clock.json";
// `{"feature", "at"}`: the push refused for an unanswered glyph unit. The file of work with no feature; a feature's own adds its name
// ([`mark_file`]).
const LANDING: &str = "glyph-landing";

fn nowhere() -> PathBuf {
    PathBuf::from("/nonexistent")
}

// The feature whose landing the tree's push is, or "": the one the pointer names, closed or not. A feature is closed by the time it is
// pushed, so [`active_feature`] would give nearly every landing the one name "".
// PROCESS: GLYPH_CHECK_HOURLY.landing_due
fn landing_feature(root: &Rooted) -> String {
    karo_check_rounds::checks::arbiter::feature_dir_in(root, "", root.reader())
        .and_then(|d| Some(d.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

// The landing mark's file name: one a feature, since every tree shares the directory they are in and one tree's push must not write over
// or end another's landing.
// PROCESS: GLYPH_CHECK_HOURLY.landing_due
fn mark_file(feature: &str) -> String {
    if feature.is_empty() {
        LANDING.to_owned()
    } else {
        format!("{LANDING}-{feature}")
    }
}

// Is the work landing: was the push refused for an unanswered glyph unit, its marker naming this feature, or naming none where `feature`
// is empty?
// PROCESS: GLYPH_CHECK_HOURLY.landing_due
pub fn landing(root: &Path, feature: &str) -> bool {
    let g = gitdir(root).unwrap_or_else(nowhere);
    let mark = read_object(Some(&g.join(mark_file(feature))));
    !mark.is_empty() && mark.get("feature").unwrap_or(&json!("")) == &json!(feature)
}

// The feature's own clock entry, empty where it has none.
pub fn mine(root: &Path, feature: &str) -> Map<String, Value> {
    let clock = read_object(Some(&gitdir(root).unwrap_or_else(nowhere).join(CLOCK)));
    match clock.get(feature) {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    }
}

// PROCESS: GLYPH_CHECK_HOURLY.hour_from_reopening
// The glyph units due, and the units owed but waiting, each with when it comes due.
// PROCESS: GLYPH_CHECK_HOURLY.due_on_hour
// PROCESS: GLYPH_CHECK_HOURLY.batch_together
// PROCESS: GLYPH_CHECK_HOURLY.landing_due
// PROCESS: GLYPH_CHECK_HOURLY.other_checks_unheld
pub fn glyph_due(
    root: &Rooted,
    units: &[Unit],
    at: Option<f64>,
    by: &Readings,
) -> (Vec<Unit>, Vec<(Unit, String)>) {
    let now = at.unwrap_or_else(now);
    let glyph: Vec<Unit> = units
        .iter()
        .filter(|u| u.check == "glyph-check")
        .cloned()
        .collect();
    if glyph.is_empty() {
        return (Vec::new(), Vec::new());
    }
    if landing(root, &landing_feature(root)) {
        return (glyph, Vec::new());
    }
    let feature = active_feature(root, &by.state);
    let start = if feature.is_empty() {
        None
    } else {
        feature_start(root, &feature, &by.reopened)
    };
    let Some(start) = start else {
        return (
            Vec::new(),
            glyph
                .into_iter()
                .map(|u| (u, "at landing".to_owned()))
                .collect(),
        );
    };
    let g = gitdir(root).unwrap_or_else(nowhere);
    let mine = mine(root, &feature);
    let batch_at = as_float(mine.get("batch_at"));
    let hour = start.max(batch_at);
    if now - hour >= GLYPH_HOUR_S {
        return (glyph, Vec::new());
    }
    let pairing = read_object(Some(&g.join(PAIRING)));
    let disp = pairing.get("dispatched").cloned().unwrap_or(Value::Null);
    let batch: Vec<&str> = mine
        .get("batch")
        .and_then(Value::as_array)
        .map(|b| b.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let undispatched = |slug: &str| as_float(disp.get(slug).and_then(|d| d.get("at"))) < batch_at;
    let due: Vec<Unit> = glyph
        .iter()
        .filter(|u| {
            batch_at != 0.0 && batch.contains(&u.slug().as_str()) && undispatched(&u.slug())
        })
        .cloned()
        .collect();
    let when = local_time(hour + GLYPH_HOUR_S, "%H:%M");
    let waiting = glyph
        .into_iter()
        .filter(|u| !due.contains(u))
        .map(|u| (u, format!("at {when}")))
        .collect();
    (due, waiting)
}

// Opens a batch of every glyph unit owed, for a glyph dispatch passed on the hour or under `GLYPH_DUE_OK`.
// PROCESS: GLYPH_CHECK_HOURLY.batch_together
fn open_batch(root: &Rooted, units: &[Unit], at: f64, by: &Readings) {
    let feature = active_feature(root, &by.state);
    let Some(g) = gitdir(root) else { return };
    if feature.is_empty() {
        return;
    }
    let mut clock = read_object(Some(&g.join(CLOCK)));
    let mut batch: Vec<String> = units
        .iter()
        .filter(|u| u.check == "glyph-check")
        .map(Unit::slug)
        .collect();
    batch.sort();
    let mine = entry(&mut clock, &feature);
    mine.insert("batch_at".to_owned(), json!(int_of(at)));
    mine.insert("batch".to_owned(), json!(batch));
    let _ = write_json(&g.join(CLOCK), &Value::Object(clock));
}

// Sets the marker that the work is landing, for the push's refusal over an unanswered glyph unit, or clears it, for a clean push:
// the mark of this tree's own feature alone.
// PROCESS: GLYPH_CHECK_HOURLY.landing_due
pub fn mark_landing(root: &Rooted, on: bool) {
    let Some(g) = gitdir(root) else { return };
    let feature = landing_feature(root);
    let mark = g.join(mark_file(&feature));
    if on {
        let body = json!({"feature": feature, "at": now()});
        let _ = std::fs::write(mark, karo_text::pyjson::dumps(&body, None, true) + "\n");
    } else {
        let _ = std::fs::remove_file(mark);
    }
}

// The pair guard's two questions, answered as `(exit, stdout)`. With `gate`: may the unit `slug` be dispatched now? 0, or 1 naming when
// it comes due. Without it: the unit has been dispatched, and on the hour or under the escape that opens a batch.
// PROCESS: GLYPH_CHECK_HOURLY.early_refused
// PROCESS: GLYPH_CHECK_HOURLY.batch_together
#[must_use]
pub fn glyph_cli(
    root: &Rooted,
    slug: &str,
    gate: bool,
    escaped: bool,
    by: &Readings,
) -> (i32, String) {
    let units = (by.owed)();
    let Some(unit) = units.iter().find(|u| u.slug() == slug) else {
        return (0, String::new());
    };
    if unit.check != "glyph-check" {
        return (0, String::new());
    }
    let at = now();
    let (due, waiting) = glyph_due(root, &units, Some(at), by);
    if gate {
        if due.contains(unit) || escaped {
            return (0, String::new());
        }
        let when = waiting
            .iter()
            .find(|(u, _)| u == unit)
            .map_or("later", |(_, w)| w.as_str());
        return (1, format!("{slug} is owed but not yet due - due {when} (a glyph check runs on the feature's hour, all owed units together, or at landing; feature 375 amendment 9)\n"));
    }
    let feature = active_feature(root, &by.state);
    let start = if feature.is_empty() {
        None
    } else {
        feature_start(root, &feature, &by.reopened)
    };
    let batch_at = as_float(mine(root, &feature).get("batch_at"));
    let on_the_hour =
        start.is_some_and(|s| !landing(root, &feature) && at - s.max(batch_at) >= GLYPH_HOUR_S);
    if on_the_hour || escaped {
        open_batch(root, &units, at, by);
    }
    (0, String::new())
}

#[cfg(test)]
mod tests;
