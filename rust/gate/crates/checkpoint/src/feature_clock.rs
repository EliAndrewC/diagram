// The clock of a feature's own time: which feature is worked on, when its work began or it was last reopened, and its entry in
// `<git dir>/feature-clock.json`, `{<feature>: {"reopened", ...}}`, where the checkpoint keeps its state too. What a check due by the hour
// asks: the hourly checkpoint here, and the project's own checks.

use karo_text::env::Rooted;
use std::path::Path;

use serde_json::{json, Map, Value};

use super::{git, gitdir, iso_seconds, read_object, write_json};

// An hour of the feature's time.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
pub const HOUR_S: f64 = 3600.0;
// The clock, in the git dir.
pub const CLOCK: &str = "feature-clock.json";
// The pair guard's `dispatched[<slug>].at`.
pub const PAIRING: &str = "pairing-state.json";
// How many commits back the reopening is looked for: far more than the 57 of the busiest hour a feature directory has had.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
const REOPEN_WALK: usize = 200;
// The states `make open-features` reads as closed.
const CLOSED: [&str; 2] = ["closed", "done - GM review pending"];

// The feature whose hour is kept, or "": the one `.tooling/feature.json` names, where it exists and `make open-features`
// does not read it closed.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
#[must_use]
pub fn active_feature(root: &Rooted, state: &dyn Fn(&Path) -> String) -> String {
    let Some(d) = karo_check_rounds::checks::arbiter::feature_dir_in(root, "", root.reader())
    else {
        return String::new();
    };
    // a state that cannot be read is "", which is not closed
    if !d.join("spec.md").is_file() || CLOSED.contains(&state(&d).as_str()) {
        return String::new();
    }
    d.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// The kinds of line in the event log that mark no event of the session: a background run's `BgEnd`, and a `Phase`, which a tool or a
// hook writes beside the events. They are the `measure` crate's `events::ASIDE`, which this crate cannot import, since `measure` is
// built on it. Whatever reads a line's time passes them over first: a `Phase` line written first would be taken for the feature's start
// (`first_event`), and one inside an idle stretch would split it (`checkpoint.rs`'s `idle`).
pub const ASIDE: [&str; 2] = ["BgEnd", "Phase"];

// Is the log's line a session's event, not one of the kinds `ASIDE` names?
#[must_use]
pub fn is_event(line: &Value) -> bool {
    !ASIDE.contains(&line.get("ev").and_then(Value::as_str).unwrap_or(""))
}

// When the feature began in this clone: the first event of `<git dir>/karo-events/<feature>.jsonl`, or None. Lines of the kinds in
// `ASIDE` are passed over; the first other line decides it, and one that cannot be parsed (a blank one, or one not UTF-8) means None.
// The log can be tens of megabytes and every Agent call asks this, so it is read only as far as that line.
#[must_use]
pub fn first_event(root: &Path, feature: &str) -> Option<f64> {
    use std::io::BufRead;
    let path = gitdir(root)?
        .join("karo-events")
        .join(format!("{feature}.jsonl"));
    let mut log = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut line = Vec::new();
    while log.read_until(b'\n', &mut line).ok()? > 0 {
        let parsed = serde_json::from_slice::<Value>(&line).ok();
        if parsed.as_ref().is_none_or(is_event) {
            return iso_seconds(parsed?.get("t"));
        }
        line.clear();
    }
    None
}

// When the feature was last reopened: the newest commit to its directory after which its state is open where the change before it left
// it closed. The answer is kept in the clock under the directory's newest commit, since the walk that finds it is slow.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
pub fn last_reopening(root: &Path, feature: &str, since: f64) -> Option<f64> {
    let dir = karo_gate_core::spec_dir::rel(root, feature);
    let newest = git(root, &["log", "-1", "--format=%H", "--", &dir]).unwrap_or_default();
    if newest.is_empty() {
        return None;
    }
    let g = gitdir(root);
    let clock = read_object(g.as_ref().map(|g| g.join(CLOCK)).as_deref());
    if let Some(Value::Object(kept)) = clock.get(feature).and_then(|m| m.get("reopened")) {
        if kept.get("key").and_then(Value::as_str) == Some(newest.as_str()) {
            return kept.get("at").and_then(Value::as_f64);
        }
    }
    let walk = format!("-{}", REOPEN_WALK + 1);
    let log = git(root, &["log", &walk, "--format=%H %ct", "--", &dir]).unwrap_or_default();
    let top = root.to_string_lossy();
    let at = reopening(&log, since, |h| {
        karo_hooks::guards::feature_approval_hooks::at_rev(&top, h, feature).map_or("", |r| r.state)
    });
    if let Some(g) = g {
        let mut clock = read_object(Some(&g.join(CLOCK)));
        let mine = entry(&mut clock, feature);
        mine.insert("reopened".to_owned(), json!({"key": newest, "at": at}));
        let _ = write_json(&g.join(CLOCK), &Value::Object(clock));
    }
    at
}

// The reopening in `log`, the feature's changes newest first as `<commit> <its time>`: the time of the newest one after which
// `state_at` reads the feature open where the change before it left it closed. The walk ends at a change before `since`.
fn reopening(log: &str, since: f64, mut state_at: impl FnMut(&str) -> &'static str) -> Option<f64> {
    let mut newer: Option<(i64, &'static str)> = None;
    for line in log.lines() {
        let (h, ct) = line.split_once(' ').unwrap_or((line, "0"));
        let ct: i64 = ct.trim().parse().unwrap_or(0);
        let state = state_at(h);
        if let Some((t, s)) = newer {
            if !s.is_empty() && !CLOSED.contains(&s) && CLOSED.contains(&state) {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a commit time is far below 2^53"
                )]
                let t = t as f64;
                return Some(t);
            }
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a commit time is far below 2^53"
        )]
        if (ct as f64) < since {
            break;
        }
        newer = Some((ct, state));
    }
    None
}

// The feature's entry in the clock, made where it has none.
pub fn entry<'a>(clock: &'a mut Map<String, Value>, feature: &str) -> &'a mut Map<String, Value> {
    let slot = clock
        .entry(feature.to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if !slot.is_object() {
        *slot = Value::Object(Map::new());
    }
    slot.as_object_mut().unwrap_or_else(|| unreachable!())
}

// When the feature's hour began: the later of its first event and its most recent reopening, or None with no event log.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
#[must_use]
pub fn feature_start(
    root: &Path,
    feature: &str,
    reopened: &dyn Fn(&str, f64) -> Option<f64>,
) -> Option<f64> {
    let first = first_event(root, feature)?;
    Some(reopened(feature, first).map_or(first, |r| first.max(r)))
}

#[cfg(test)]
mod tests;
