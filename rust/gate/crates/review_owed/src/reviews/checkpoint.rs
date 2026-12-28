// The feature's hourly checkpoint: the step-back and every owed review, together. After an hour of the feature's time since its start or
// its last checkpoint, a step-back review of the hour (the round arbiter on an `hour:<feature>@<n>` trigger) and every review unit then
// owed come due at once. `make tick` is held until the step-back is ruled on and each unit is dispatched, answered or no longer owed.
// `.settings/step-back.toml` set `off` suspends it. Its state is in the glyph clock's file, under the feature: `checkpoint_at`,
// `checkpoints`, `checkpoint_open_at`, `checkpoint_trigger`, `checkpoint_units`, `units_since`.
//
// `l7r-gate reviews checkpoint open|hold|status|due|switch [on|off] [--why W] [--root DIR] [--tool T] [--agent A]`.

use l7r_text::env::Rooted;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use l7r_text::settings_file::{alone, entries, STEP_BACK};
use serde_json::{json, Map, Value};

use super::glyph::{active_feature, entry, feature_start, is_event, CLOCK, GLYPH_HOUR_S, PAIRING};
use super::readings::Readings;
use super::{
    as_float, gitdir, int_of, iso_seconds, local_time, now, py_path, read_object, reply, write_json,
};
use crate::record::args::{given_root, parse_with, Spec};
use crate::record::bundle::py_repr;
use crate::Reply;

// A gap in the feature's own event log longer than this, with no Stop before it, is time the feature was not worked.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
const IDLE_S: f64 = 20.0 * 60.0;
// Dispatches this close after an admitted one are the same assistant message.
// PROCESS: SESSION_STEPS_BACK_HOURLY.opened_past_hour
const SAME_MESSAGE_S: f64 = 5.0;
const ADMITTED: &str = "checkpoint-admitted";

#[cfg(test)]
thread_local! {
    // PROCESS: NONE (a test build's counter)
    // How often this thread read the whole event log, for the test that holds `state_in` to one read.
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn clock(root: &Path) -> (Option<PathBuf>, Map<String, Value>) {
    let path = gitdir(root).map(|g| g.join(CLOCK));
    let clock = path
        .as_deref()
        .map(|p| read_object(Some(p)))
        .unwrap_or_default();
    (path, clock)
}

fn save(path: Option<&Path>, clock: Map<String, Value>) {
    if let Some(p) = path {
        let _ = write_json(p, &Value::Object(clock));
    }
}

// The switch's record while the step-back is suspended (`state`, `why`, `who`, `utc`), or an empty one: with no file, an empty one, or any
// state but "off", the step-back runs.
// PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
#[must_use]
pub fn suspended(root: &Path) -> Map<String, Value> {
    let text = std::fs::read_to_string(root.join(STEP_BACK)).unwrap_or_default();
    let sw = entries(&text).unwrap_or_default();
    if sw.get("state") == Some(&json!("off")) {
        sw
    } else {
        Map::new()
    }
}

// Set the switch: `off` suspends the step-back; `on`, the default, resumes it and empties the file; a reason that clears the floor (`escape::enough`), who and when kept.
fn throw(
    root: &Path,
    (state, why): (&str, &str),
    at: f64,
    by: &Readings,
) -> Result<Map<String, Value>, String> {
    if !matches!(state, "on" | "off") || !l7r_base::escape::enough(why.trim()) {
        return Err(
            "make step-back-off|step-back-on REASON=\"<why, two words and eight characters or more>\"".to_owned(),
        );
    }
    let named = (by.user)();
    let person = if named.is_empty() { "unknown" } else { &named };
    let secs = int_of(at.floor());
    #[expect(clippy::cast_sign_loss, reason = "the clock is past the epoch")]
    let (y, mo, d, h, mi, s) = l7r_os::log::civil(secs as u64);
    let mut sw = Map::new();
    sw.insert("state".to_owned(), json!(state));
    sw.insert("why".to_owned(), json!(why.trim()));
    sw.insert("who".to_owned(), json!(person));
    sw.insert(
        "utc".to_owned(),
        json!(format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")),
    );
    let path = root.join(STEP_BACK);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let _ = path.parent().map(std::fs::create_dir_all);
    let _ = std::fs::write(&path, alone(&text, Some(&sw).filter(|_| state == "off")));
    Ok(sw)
}

// The feature's event log, each event with its time. An unreadable line is skipped, and so is one that marks no event of the session
// (`glyph::ASIDE`).
fn events(root: &Path, feature: &str) -> Vec<(f64, Value)> {
    #[cfg(test)]
    READS.with(|c| c.set(c.get() + 1));
    let Some(path) = gitdir(root).map(|g| g.join("l7r-events").join(format!("{feature}.jsonl")))
    else {
        return Vec::new();
    };
    let text = std::fs::read_to_string(path).unwrap_or_default();
    crate::record::repo::universal(&text)
        .lines()
        .filter_map(|raw| {
            let e: Value = serde_json::from_str(raw).ok().filter(is_event)?;
            let t = iso_seconds(e.get("t"))?;
            Some((t, e))
        })
        .collect()
}

fn ev(e: &Value) -> &str {
    e.get("ev").and_then(Value::as_str).unwrap_or("")
}

// Seconds between `since` and `at` the session spent waiting on the GM: each gap from a Stop to the GM's next prompt, clipped.
fn gm_waits(events: &[(f64, Value)], since: f64, at: f64) -> f64 {
    let (mut waited, mut stop): (f64, Option<f64>) = (0.0, None);
    for &(t, ref e) in events {
        match ev(e) {
            "Stop" => stop = Some(stop.unwrap_or(t)),
            "UserPromptSubmit" if stop.is_some() => {
                if e.get("gm") == Some(&json!(true)) {
                    waited += (t.min(at) - stop.unwrap_or(t).max(since)).max(0.0);
                }
                stop = None;
            }
            "PreToolUse" => stop = None,
            _ => {}
        }
    }
    waited
}

// Seconds between `since` and `at` the feature was not worked on: each gap longer than `IDLE_S`, less `IDLE_S`, unless it opens with a
// Stop.
fn idle(events: &[(f64, Value)], since: f64, at: f64) -> f64 {
    let (mut gone, mut last, mut stopped): (f64, Option<f64>, bool) = (0.0, None, false);
    for &(t, ref e) in events {
        if let Some(l) = last {
            if !stopped {
                let (lo, hi) = (l.max(since), t.min(at));
                if hi - lo > IDLE_S {
                    gone += (hi - lo - IDLE_S).max(0.0);
                }
            }
        }
        let kind = ev(e);
        stopped = kind == "Stop" || (stopped && !matches!(kind, "UserPromptSubmit" | "PreToolUse"));
        last = Some(t);
    }
    gone
}

// `{feature, suspended, due, since, hour, open, units, units_since}`; `{feature, due: false}` with no feature or no event log.
#[must_use]
pub fn state(root: &Path, at: Option<f64>) -> Map<String, Value> {
    state_in(&Rooted::process(root), at)
}

// [`state`] with the environment its root is read with, so that a test reads its own and never a session's exports.
#[must_use]
pub fn state_in(root: &Rooted, at: Option<f64>) -> Map<String, Value> {
    state_by(root, at, &Readings::of(root))
}

// [`state_in`] with what it reads by command handed in.
// PROCESS: SESSION_STEPS_BACK_HOURLY.hour_of_work
fn state_by(root: &Rooted, at: Option<f64>, by: &Readings) -> Map<String, Value> {
    let at = at.unwrap_or_else(now);
    let feature = active_feature(root, by);
    let start = if feature.is_empty() {
        None
    } else {
        feature_start(root, &feature, by)
    };
    let mut out = Map::new();
    out.insert("feature".to_owned(), json!(feature));
    let Some(start) = start else {
        out.insert("due".to_owned(), json!(false));
        return out;
    };
    let mine = match clock(root).1.get(&feature) {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    let since = start.max(as_float(mine.get("checkpoint_at")));
    let off = !suspended(root).is_empty();
    // the log can be tens of megabytes, so it is read once for the waits and the idle gaps, and not at all while off
    let due = !off && {
        let log = events(root, &feature);
        at - since - gm_waits(&log, since, at) - idle(&log, since, at) >= GLYPH_HOUR_S
    };
    let hour = mine
        .get("checkpoints")
        .map_or(0, |v| int_of(as_float(Some(v))))
        + 1;
    let open = if off {
        String::new()
    } else {
        mine.get("checkpoint_trigger")
            .filter(|v| crate::cohort::truthy(v))
            .map(crate::record::bundle::py_str)
            .unwrap_or_default()
    };
    out.insert("suspended".to_owned(), json!(off));
    out.insert("due".to_owned(), json!(due));
    out.insert("since".to_owned(), json!(since));
    out.insert("hour".to_owned(), json!(hour));
    out.insert("open".to_owned(), json!(open));
    out.insert(
        "units".to_owned(),
        mine.get("checkpoint_units")
            .filter(|v| crate::cohort::truthy(v))
            .cloned()
            .unwrap_or_else(|| json!([])),
    );
    out.insert(
        "units_since".to_owned(),
        json!(as_float(mine.get("units_since"))),
    );
    out
}

// Why the hour cannot be opened: the session exported one feature and `.tooling/feature.json` names another; "" when they agree.
fn misaligned(root: &Path, exported: &str) -> String {
    let named = exported.trim().trim_matches('/');
    let Some(pointer) = std::fs::read_to_string(l7r_os::tooling_home::pointer(root))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return String::new();
    };
    let fd = pointer
        .get("feature_directory")
        .map(crate::record::bundle::py_str)
        .unwrap_or_default();
    let held = py_path(&fd)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !named.is_empty()
        && l7r_gate_core::spec_dir::dir(root, named).is_dir()
        && !held.is_empty()
        && held != named
    {
        let number = named.split('-').next().unwrap_or(named);
        return format!(".tooling/feature.json names {held} but this session works {named}: run `make use-feature F={number}` first");
    }
    String::new()
}

fn text(m: &Map<String, Value>, k: &str) -> String {
    m.get(k).and_then(Value::as_str).unwrap_or("").to_owned()
}

// `make step-back`: the hour's trigger, opened once - its time and the units owed then kept with it; refused before the hour is up.
// PROCESS: SESSION_STEPS_BACK_HOURLY.opened_past_hour
fn open_checkpoint(
    root: &Rooted,
    at: f64,
    exported: &str,
    by: &Readings,
) -> Result<String, String> {
    let why = misaligned(root, exported);
    if !why.is_empty() {
        return Err(why);
    }
    let st = state_by(root, Some(at), by);
    let open = text(&st, "open");
    if !open.is_empty() {
        return Ok(open);
    }
    let due = st.get("due") == Some(&json!(true));
    if st.get("suspended") == Some(&json!(true)) && !due {
        let sw = suspended(root);
        let say = |k: &str| {
            sw.get(k)
                .map_or_else(|| "None".to_owned(), crate::record::bundle::py_str)
        };
        return Err(format!(
            "the hourly step-back is suspended ({}, {}: {}) - make step-back-on REASON=\"<why>\" resumes it (feature 405 T43)",
            say("who"),
            say("utc"),
            say("why")
        ));
    }
    if !due {
        let when = st.get("since").and_then(Value::as_f64).map_or_else(
            || "never (no feature or event log)".to_owned(),
            |since| {
                format!(
                    "{}, in {} s",
                    local_time(since + GLYPH_HOUR_S, "%H:%M:%S"),
                    int_of(since + GLYPH_HOUR_S - at)
                )
            },
        );
        return Err(format!(
            "the checkpoint is not due - the feature's next hour is up at {when}"
        ));
    }
    let feature = text(&st, "feature");
    let hour = st.get("hour").and_then(Value::as_i64).unwrap_or(1);
    let trigger = format!("hour:{feature}@{hour}");
    let (path, mut clock) = clock(root);
    let units: Vec<String> = (by.owed)().iter().map(super::owed::Unit::slug).collect();
    let mine = entry(&mut clock, &feature);
    let stamp = int_of(at);
    mine.insert("checkpoint_open_at".to_owned(), json!(stamp));
    mine.insert("checkpoint_trigger".to_owned(), json!(trigger));
    mine.insert("checkpoint_units".to_owned(), json!(units));
    mine.insert("units_since".to_owned(), json!(stamp));
    save(path.as_deref(), clock);
    l7r_check_rounds::checks::arbiter::try_trip_in(
        root,
        &trigger,
        "hour",
        "",
        &format!("the feature's hourly step-back, hour {hour}"),
        &json!(at),
        "",
        root.reader(),
    )?;
    Ok(trigger)
}

// The hour's ruling is recorded (`l7r-gate arbiter ruled`): the clock restarts from when the checkpoint opened.
// PROCESS: SESSION_STEPS_BACK_HOURLY.ruling_restarts_hour
pub fn close_checkpoint(root: &Path, trigger: &str) {
    let (path, mut clock) = clock(root);
    for mine in clock.values_mut().filter_map(Value::as_object_mut) {
        if mine.get("checkpoint_trigger") != Some(&json!(trigger)) {
            continue;
        }
        let opened = mine
            .shift_remove("checkpoint_open_at")
            .unwrap_or_else(|| json!(int_of(now())));
        mine.insert("checkpoint_at".to_owned(), opened);
        let n = mine
            .get("checkpoints")
            .map_or(0, |v| int_of(as_float(Some(v))));
        mine.insert("checkpoints".to_owned(), json!(n + 1));
        mine.shift_remove("checkpoint_trigger");
    }
    save(path.as_deref(), clock);
}

// The engine key of the clone's working tree (`make -s engine-key REF=worktree`), "" where it cannot be had.
pub(super) fn current_key(root: &Path) -> String {
    std::process::Command::new("make")
        .args(["-s", "engine-key", "REF=worktree"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

fn nowhere(root: &Path) -> PathBuf {
    gitdir(root).unwrap_or(PathBuf::from("/nonexistent"))
}

// Does the unit's verdict record answer it at `key`: PASS or NEEDS-WORK at the engine key the tree has now, or at another key while its
// sheet `on` still hashes as the review read it (`prereq::carried`)?
fn answered(root: &Path, slug: &str, on: &str, key: &str) -> bool {
    let rec = read_object(Some(
        &nowhere(root)
            .join("review-verdicts")
            .join(format!("{slug}.json")),
    ));
    let verdict = rec.get("verdict").and_then(Value::as_str).unwrap_or("");
    let at = rec
        .get("engine_key")
        .filter(|v| crate::cohort::truthy(v))
        .map(crate::record::bundle::py_str)
        .unwrap_or_default();
    (!key.is_empty() && matches!(verdict, "PASS" | "NEEDS-WORK") && at == key)
        || super::prereq::carried(&Value::Object(rec), || {
            super::prereq::content_key_on(root, slug, || on.to_owned())
        })
}

// The checkpoint's units still owed, not dispatched since it opened and not answered at the tree's engine key.
fn undispatched(root: &Path, units: &[String], since: f64, by: &Readings) -> Vec<String> {
    if units.is_empty() {
        return Vec::new();
    }
    // each owed unit and the sheet it is judged on, by which a verdict at another key may still stand
    let owed_now: BTreeMap<String, String> =
        (by.owed)().into_iter().map(|u| (u.slug(), u.on)).collect();
    let pairing = read_object(Some(&nowhere(root).join(PAIRING)));
    let disp = pairing.get("dispatched").cloned().unwrap_or(Value::Null);
    let at = |s: &str| as_float(disp.get(s).and_then(|d| d.get("at")));
    let left: Vec<String> = units
        .iter()
        .filter(|s| owed_now.contains_key(s.as_str()) && at(s) < since)
        .cloned()
        .collect();
    if left.is_empty() {
        return Vec::new();
    }
    let key = (by.key)();
    left.into_iter()
        .filter(|s| !answered(root, s, &owed_now[s.as_str()], &key))
        .collect()
}

// The refusal `make tick` prints while the checkpoint holds it, or "".
// PROCESS: SESSION_STEPS_BACK_HOURLY.tick_held
#[must_use]
pub fn hold(root: &Path, at: Option<f64>) -> String {
    hold_in(&Rooted::process(root), at)
}

// [`hold`] with the environment its root is read with, as [`state_in`] takes it.
#[must_use]
pub fn hold_in(root: &Rooted, at: Option<f64>) -> String {
    hold_by(root, at, &Readings::of(root))
}

// [`hold_in`] with what it reads by command handed in.
fn hold_by(root: &Rooted, at: Option<f64>, by: &Readings) -> String {
    // the switch first: off, the hold is "" whatever the state says, and finding the state would walk the feature's commits for its
    // start, which has taken over five minutes
    if !suspended(root).is_empty() {
        return String::new();
    }
    let st = state_by(root, at, by);
    if text(&st, "feature").is_empty()
        || !st.contains_key("since")
        || st.get("suspended") == Some(&json!(true))
    {
        return String::new();
    }
    let open = text(&st, "open");
    if !open.is_empty() {
        let bundle = open
            .split_once(':')
            .map_or("", |(_, b)| b)
            .replace('@', "-");
        return format!(
            "the feature's hourly checkpoint is open ({open}) and owes the round arbiter's ruling: dispatch `round-arbiter` on the bundle \
             `make step-back` built (/tmp/l7r-check/step-back-{bundle}/MANIFEST.md); it records the ruling with make arbiter-ruled (feature 383)"
        );
    }
    if st.get("due") == Some(&json!(true)) {
        return "the feature has run an hour since its last checkpoint: run `make step-back` (the round arbiter steps back over the hour) \
                and dispatch the review checks owed now (`make verify` writes one prompt per unit) - feature 383"
            .to_owned();
    }
    let units: Vec<String> = st
        .get("units")
        .and_then(Value::as_array)
        .map(|u| u.iter().map(crate::record::bundle::py_str).collect())
        .unwrap_or_default();
    let left = undispatched(root, &units, as_float(st.get("units_since")), by);
    if left.is_empty() {
        return String::new();
    }
    format!(
        "the last checkpoint owed {} review unit(s) not yet dispatched: {} - `make verify` writes one prompt per unit; on a green gate \
         dispatch one agent per unit, all in one message, as the line it prints says (feature 383)",
        left.len(),
        left.join(", ")
    )
}

// The refusal a `make done` or an agent dispatch gets when the feature's hour is up and its step-back is not yet open, or "".
// PROCESS: SESSION_STEPS_BACK_HOURLY.opened_past_hour
fn due(root: &Rooted, tool: &str, atype: &str, at: f64, by: &Readings) -> String {
    if tool == "Agent" && atype == "round-arbiter" {
        return String::new();
    }
    let mark = gitdir(root).map(|g| g.join(ADMITTED));
    // the switch first: off, the answer is "not due" whatever the clock says, and finding the state would read the feature's start (its
    // event log, its commits) at every Agent call for nothing
    let moved = l7r_base::settings::missing(root, STEP_BACK);
    let st = if suspended(root).is_empty() && !(moved.is_some() && own_build_suspends(root)) {
        state_by(root, Some(at), by)
    } else {
        Map::new()
    };
    if st.get("due") != Some(&json!(true)) || !text(&st, "open").is_empty() {
        if let Some(m) = mark.as_deref().filter(|_| tool == "Agent") {
            let _ = std::fs::write(m, format!("{}\n", l7r_text::pyjson::py_float(at)));
        }
        return String::new();
    }
    let last: f64 = mark
        .as_deref()
        .filter(|m| m.is_file())
        .and_then(|m| std::fs::read_to_string(m).ok())
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0.0);
    if tool == "Agent" && (0.0..=SAME_MESSAGE_S).contains(&(at - last)) {
        return String::new();
    }
    let up = "the feature's hour is up and its step-back is not open: run `make step-back` and dispatch `round-arbiter` on the bundle it \
              builds, then carry on (feature 383; the round arbiter's tooling fix on hour:374@2)";
    // with the switch's file missing it reads as on, so the refusal says that first: else the reader looks for the fault in the hour
    // PROCESS: MISSING_SETTINGS_RECORD_SAID.rule_kept_meanwhile
    match moved {
        Some(why) => format!("{why}; so the step-back reads on, and {up}"),
        None => up.to_owned(),
    }
}

// How long the judged tree's own build is given to say its step-back's state before the switch reads on: a GUESS (its `status` reads the
// feature's event log, about 50 ms where it was measured).
// PROCESS: GUESS - a margin far past the one measured read; no process decision sets it.
const OWN_BUILD_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

// Whether the judged tree's own build says the step-back is suspended. Where this build finds no switch at its path in `root`, that
// tree's layout may have moved it, so the build made from `root` is asked `reviews checkpoint status` and its `suspended` read. Only a
// build that already stands is asked; none is made here. With no such build, with this build itself, or with any other answer, the
// switch reads on and the refusal says the file is missing.
// The build asked is the newer of `l7r-gate` and the reviews program, since a tree may have built only the second for this verb.
// PROCESS: SESSION_STEPS_BACK_HOURLY.switch_suspends
fn own_build_suspends(root: &Rooted) -> bool {
    let script = root.join("scripts/gates/l7r-gate.sh");
    let Some(bin) = l7r_os::tool::gate_binary_in(&script, root.opt("L7R_GATE_TARGET"))
        .and_then(|b| newest_build(&b))
    else {
        return false;
    };
    let me = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    if me.as_ref() == Some(&bin) {
        return false;
    }
    let tree = root.to_string_lossy();
    let said = l7r_os::tool::ask_within(
        root,
        &bin.to_string_lossy(),
        &["reviews", "checkpoint", "status", "--root", &tree],
        OWN_BUILD_LIMIT,
    );
    said.ok()
        && serde_json::from_str::<Value>(&said.out)
            .is_ok_and(|v| v.get("suspended") == Some(&json!(true)))
}

// The newer of the tree's `gate` (`<target>/tool/l7r-gate`) and its `l7r-gate-reviews` beside it, links resolved; none where neither is.
fn newest_build(gate: &Path) -> Option<std::path::PathBuf> {
    [gate.to_path_buf(), gate.with_file_name("l7r-gate-reviews")]
        .into_iter()
        .filter_map(|b| b.canonicalize().ok())
        .max_by_key(|b| b.metadata().and_then(|m| m.modified()).ok())
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("l7r-gate reviews checkpoint: {why}\n"),
        2,
    )
}

// The command line, its verbs in the opening comment.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    cli_in(args, &Rooted::process("."))
}

// [`cli`] with the environment its root is read with, `base`'s, so that a test reads its own and never a session's exports.
#[must_use]
pub fn cli_in(args: &[String], base: &Rooted) -> Reply {
    cli_by(args, base, &|root| Readings::of(root))
}

// [`cli_in`] with what its verbs read by command handed in: `by` gives the readings of the root the line names.
fn cli_by(args: &[String], base: &Rooted, by: &dyn for<'a> Fn(&'a Path) -> Readings<'a>) -> Reply {
    let specs = [
        Spec::value("--why"),
        Spec::value("--root"),
        Spec::value("--tool"),
        Spec::value("--agent"),
    ];
    let p = match parse_with(args, &specs, 2) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let Some(verb) = p.positional.first().map(String::as_str) else {
        return usage("the following arguments are required: verb");
    };
    if !matches!(verb, "open" | "hold" | "status" | "due" | "switch") {
        return usage(&format!("argument verb: invalid choice: {}", py_repr(verb)));
    }
    let state_word = p.positional.get(1).map_or("", String::as_str);
    if !state_word.is_empty() && !matches!(state_word, "on" | "off") {
        return usage(&format!(
            "argument state: invalid choice: {}",
            py_repr(state_word)
        ));
    }
    let asked = p.text("--root", ".");
    // said on stderr alone: `pair-hooks` refuses on what `due` prints, so a root refused here holds no dispatch
    if let Err(said) = given_root(asked) {
        return said;
    }
    let root = base.at(super::top_of(&py_path(asked)).unwrap_or_else(|| py_path(asked)));
    let by = by(&root);
    let lines = |s: String, code: i32| {
        if s.is_empty() {
            reply(String::new(), String::new(), 0)
        } else {
            reply(s + "\n", String::new(), code)
        }
    };
    match verb {
        "switch" => match throw(&root, (state_word, p.text("--why", "")), now(), &by) {
            Ok(sw) => {
                let did = if sw.get("state") == Some(&json!("off")) {
                    "suspended"
                } else {
                    "resumed"
                };
                reply(
                    format!("step-back: {did} - {}\n", text(&sw, "why")),
                    String::new(),
                    0,
                )
            }
            Err(e) => reply(String::new(), format!("step-back: {e}\n"), 2),
        },
        "open" => match open_checkpoint(&root, now(), &root.var("SPECIFY_FEATURE"), &by) {
            Ok(t) => reply(t + "\n", String::new(), 0),
            Err(e) => reply(String::new(), format!("step-back: {e}\n"), 1),
        },
        "due" => lines(
            due(
                &root,
                p.text("--tool", ""),
                p.text("--agent", ""),
                now(),
                &by,
            ),
            1,
        ),
        "hold" => lines(hold_by(&root, None, &by), 1),
        _ => reply(
            l7r_text::pyjson::dumps(&Value::Object(state_by(&root, None, &by)), Some(1), true)
                + "\n",
            String::new(),
            0,
        ),
    }
}

#[cfg(test)]
mod tests;
