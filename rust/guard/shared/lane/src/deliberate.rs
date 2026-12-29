// A deliberate stop. A recorded `make lane-hold` (`crate::lane_hold`, `karo-lane/hold.json`) is a stop someone chose, its reason and time on
// record, and it stops the lane's runner. While it stands, a lane at rest is the hold working and no stall, and the guards must tell the two
// apart: the Stop guard for an idle pool does not ask its stall holds (`Lane::Stalled`, `Lane::Held`). A pool pause is no deliberate stop of
// the lane, since it stops handouts while the work in flight goes on to land, so it silences none of this.
//
// A HOLD SILENCES THE ALARMS OF WHAT IT HOLDS, AND NOTHING ELSE. Each alarm of a tier asks [`held`] for its own [`Tier`]: the watchdog's
// stalls, slow runs and unmoved branches, promotion idle, and the wait's heartbeat and unheld repairs, which are then written as lines that
// owe nothing. An alarm of neither tier, an owed review dispatch and the owed list are silenced by no hold. No alarm has a rule of its own:
// one hold of validation, read as a hold of everything, once silenced promotion's alarms for two days.
//
// A hold that may be forgotten is named by a reminder said once ([`remind_once`]): one past [`REMIND_S`], or with hand-ins waiting under it
// past `LANE_HOLD_STALE_S`, holds the coordinator's Stop once with the hold's line and its release command. To hold every Stop until an
// escape is given would nag a session for a stop it was told to make, and the escape would become a habit.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
// PROCESS: `LANE_HOLD_RELEASED`

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::lane_hold::Standing;
use crate::lane_log::follow::Mark;
use crate::lane_wake::{CHECK_LOCK, SUPERVISE_CHECK_LOCK};
use karo_lane_facts::runner::lock_held;
use karo_text::names::{lane_dir, LANE_LOG};

// GUESS knob (`DELIBERATE_STOP_REMIND_S`): how old a hold grows before the Stop is held once with a reminder. Two hours: a hold for a hand
// landing ends with its one gate run, and the slowest gate attempt measured took under half an hour, so a hold past two hours is more
// likely forgotten than in use.
// PROCESS: GUESS
// PROCESS: `LANE_HOLD_RELEASED.standing_bound`
pub const REMIND_S: f64 = 2.0 * 60.0 * 60.0;
// The knob's variable.
pub const REMIND_KNOB: &str = "DELIBERATE_STOP_REMIND_S";
// The file that records the reminder said, in the lane's directory: the hold's key, so each hold is reminded once.
pub const REMINDED: &str = "deliberate-reminded.json";

// A tier of the lane, as an alarm belongs to one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    // `develop` to `origin/main`, by the lane's runner.
    Validation,
    // `staging` to `develop`, by the correctness tier's runner.
    Promotion,
}

impl Tier {
    // Whether the lane's line `l` shows this tier begin work: its runner started, or a snapshot or a batch taken.
    fn begins(self, l: &Value) -> bool {
        let (check, takes) = match self {
            Self::Validation => (false, "batch"),
            Self::Promotion => (true, "snapshot"),
        };
        (l["tier"] == "check") == check && (l["event"] == "start" || l["event"] == takes)
    }
}

// Whether a recorded lane hold under the git common directory `common` holds `tier`. A hold's record names no tier, so what the tier has
// done since tells: one that has begun work since the hold was placed is not held by it. A live runner of promotion's, or its supervisor,
// tells the same. The lane's own runner does not, since a hold lets it finish its batch in flight, and nor do the lines of that batch's end.
// A hold with no time that can be read, as of a file that does not parse, holds whatever has no live runner.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
#[must_use]
pub fn held(common: &Path, tier: Tier) -> bool {
    let Some(hold) = crate::lane_hold::read(common) else {
        return false;
    };
    let lives = || lock_held(common, CHECK_LOCK) || lock_held(common, SUPERVISE_CHECK_LOCK);
    if tier == Tier::Promotion && lives() {
        return false;
    }
    let Some(placed) = karo_os::iso::parse(&hold.utc) else {
        return true;
    };
    !begun_since(&lane_dir(common).join(LANE_LOG), tier, placed)
}

// Whether the lane's log at `log` shows `tier` begin work after `placed`. The log is read a line at a time and no line is kept: the
// coordinator's watchdog, which lives for days, asks this at each check under a hold, and the lines kept took 27 MB (2026-12-24).
fn begun_since(log: &Path, tier: Tier, placed: f64) -> bool {
    let mut begun = false;
    let mut take = |line: &str| {
        let may = ["\"start\"", "\"snapshot\"", "\"batch\""];
        if begun || !may.iter().any(|t| line.contains(t)) {
            return;
        }
        let line: Value = serde_json::from_str(line).unwrap_or_default();
        let at = line["utc"].as_str().and_then(karo_os::iso::parse);
        begun = tier.begins(&line) && at.is_some_and(|t| t > placed);
    };
    let last = Mark::default().follow(log, &mut |l| take(l.unwrap_or_default()));
    take(&last.unwrap_or_default());
    begun
}

// The ONE line a passing Stop prints while the hold `s` stands, its release command under `clone`.
#[must_use]
pub fn line(s: &Standing, clone: &Path) -> String {
    format!(
        "a deliberate stop: {} - the lane resting under it is no stall, so no watchdog or escape is asked for it",
        s.line(clone)
    )
}

// Whether the hold `s` is owed its reminder: `bound` seconds old or of no readable age, or - where `stale` gives the stale-hold
// bound (`LANE_HOLD_STALE_S`, none under a pool pause, which silences that rule) - hand-ins waiting under it past that bound.
// PROCESS: `LANE_HOLD_RELEASED.stale_bound`
// PROCESS: `LANE_HOLD_RELEASED.standing_bound`
#[must_use]
pub fn due(s: &Standing, bound: f64, stale: Option<f64>) -> bool {
    s.age_s.is_none_or(|a| a >= bound) || stale.is_some_and(|b| s.stale(b))
}

// The reminder file's path under the git common directory `common`.
#[must_use]
pub fn reminded_path(common: &Path) -> PathBuf {
    lane_dir(common).join(REMINDED)
}

// Whether the hold `s` under `common` is the GM's own: he switched validation off, or its reason or holder names him. He knows of it, so
// it is not news at each Stop.
#[must_use]
pub fn gms(common: &Path, s: &Standing) -> bool {
    let names = |t: &str| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == "GM");
    crate::validation::off(common) || names(&s.hold.reason) || names(&s.hold.who)
}

// The file that records when a hold of the GM's was last said, in the lane's directory: the hold's key and the time.
pub const SAID: &str = "deliberate-said.json";
// How long after a passing Stop said a hold of the GM's another says it again: a day.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
pub const SAID_AGAIN_S: f64 = 24.0 * 60.0 * 60.0;

// [`line`] at `now` (seconds since the epoch), but for a hold of the GM's own ([`gms`]) once in [`SAID_AGAIN_S`]: at every Stop it stood in
// the session 590 times on 2026-12-24. With it the record of that saying, which [`said`] writes once the Stop has passed every guard,
// since another's refusal drops the line. A record that cannot be written gives the line all the same.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
#[must_use]
pub fn line_due(
    common: &Path,
    clone: &Path,
    s: &Standing,
    now: f64,
) -> Option<(String, Option<Value>)> {
    let mut record = None;
    if gms(common, s) {
        let file = lane_dir(common).join(SAID);
        let key = format!("hold@{}", s.hold.utc);
        let said = std::fs::read_to_string(&file)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .filter(|v| v["key"] == key.as_str())
            .and_then(|v| v["t"].as_f64());
        if said.is_some_and(|t| now - t < SAID_AGAIN_S) {
            return None;
        }
        let row = json!({"key": key, "t": now}).to_string() + "\n";
        record = Some(json!({"file": file, "row": row}));
    }
    Some((line(s, clone), record))
}

// Writes [`line_due`]'s record.
pub fn said(record: &Value) {
    let of = |k: &str| record[k].as_str().unwrap_or_default();
    let _ = karo_os::file_swap::put(Path::new(of("file")), of("row").as_bytes());
}

// The bound: `DELIBERATE_STOP_REMIND_S` from `env`, else [`REMIND_S`]; a value that is no number is the default's.
// PROCESS: `LANE_HOLD_RELEASED.standing_bound`
#[must_use]
pub fn bound(env: &dyn Fn(&str) -> Option<String>) -> f64 {
    env(REMIND_KNOB)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(REMIND_S)
}

// The reminder of the hold `s` under `common`, once: where it is `due` and its key (when it was placed) is not the one recorded,
// the key recorded and the reminder (its release command under `clone`) returned; none otherwise. A record that cannot be written
// gives the reminder all the same. `due` is asked only of a hold not yet reminded of, since it may count the waiting hand-ins.
// PROCESS: `LANE_HOLD_RELEASED.reminded_once`
#[must_use]
pub fn remind_once(
    common: &Path,
    clone: &Path,
    s: &Standing,
    due: impl FnOnce() -> bool,
) -> Option<String> {
    let file = reminded_path(common);
    let key = format!("hold@{}", s.hold.utc);
    let said = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|v| v["key"] == key.as_str());
    if said || !due() {
        return None;
    }
    let row = json!({"key": key}).to_string() + "\n";
    let _ = std::fs::create_dir_all(lane_dir(common))
        .and_then(|()| karo_os::file_swap::put(&file, row.as_bytes()));
    Some(format!(
        "a deliberate stop has stood past its reminder bound: {}. Said once: if it is over, release it; if not, end the turn again\n",
        s.line(clone)
    ))
}

#[cfg(test)]
mod tests;
