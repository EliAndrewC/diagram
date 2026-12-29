// A recorded hold on the landing lane, for a hand landing. A hand-in starts the lane's runner by itself
// (`rust/gate/crates/lane_runner/src/runner.rs`), so `make lane-stop` alone does not keep the lane stopped: the next hand-in would start a batch
// that lands under the hand landing's gate. The lane's tree lock does not cover it either, since a hand landing's gate runs in the
// session's clone.
//
// The hold is a file, `karo-lane/hold.json` of the git common directory: one JSON object with `utc`, `reason` and `who`, and `wind_down`
// where it winds the lane down. `make lane-hold REASON=` writes it and `make lane-release` removes it (`rust/gate/crates/lane/src/hold.rs`,
// which also writes the `hold` and `release` lines of the lane's log). While it stands no runner starts, `make lane-start` is refused, a
// running runner ends after its batch in flight, `make lane` shows it first, and `make lane-wait` calls nothing of it a fault, waking once
// where work has waited under it for [`STALE_S`]. It is a file and not a line of the log read back because every reader asks it at each
// tick or Stop, and one missing file answers "no hold". The reader is here because the Stop guard for an idle pool reads it too, and the
// guard reaches no gate crate.
//
// A file that does not parse is a hold all the same ([`read`]). The hold is the safer state: a lane read as free over a damaged file would
// start a runner under the hand landing it was placed for. `make lane-release` removes it either way.
// PROCESS: `LANE_HOLD_RELEASED.unparsed_is_hold`
//
// So that it is not forgotten, a standing hold ([`standing_in`]) is named in one line ([`Standing::line`]) at the coordinator's next prompt,
// once until it changes (`clone-sync-hooks`); at the prompt, because the model does not read a hook's plain output at a passing Stop. The
// Stop itself is held once for each hold, with a reminder and the release command, where hand-ins wait under a hold older than [`STALE_S`]
// or the hold has stood for `crate::deliberate::REMIND_S` (`pool-idle-hooks`).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::lane_wake::Reading;
use karo_text::names::lane_dir;

// The hold's file, in the lane's directory.
pub const FILE: &str = "hold.json";
// GUESS knob (`LANE_HOLD_STALE_S`): how old a hold with hand-ins waiting under it may grow before the Stop rule holds the coordinator's
// turn, once, with the release command. 30 minutes: a hand landing runs the gate once, and the slowest gate attempt measured took 28.5
// minutes, so an older hold with work waiting behind it is more likely forgotten than in use.
// PROCESS: `LANE_HOLD_RELEASED.stale_bound`
pub const STALE_S: f64 = 30.0 * 60.0;

// A hold as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hold {
    // When it was placed, as the lane's log writes a time.
    pub utc: String,
    // Why, in the holder's words.
    pub reason: String,
    // Who placed it.
    pub who: String,
    // Whether it winds the lane down ([`winding`]): the batch in flight is parked at its next safe point and not finished.
    pub wind_down: bool,
}

// The hold's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    lane_dir(common).join(FILE)
}

impl Hold {
    // Its age in seconds at `now` (seconds since the epoch); none where its time does not parse.
    #[must_use]
    pub fn age_s(&self, now: f64) -> Option<f64> {
        karo_os::iso::parse(&self.utc).map(|at| (now - at).max(0.0))
    }

    // The hold said in a few words, for every line that names it: its age, who and why.
    #[must_use]
    pub fn said(&self, now: f64) -> String {
        let age = self.age_s(now).map_or_else(
            || "since an unread time".to_owned(),
            |s| format!("{:.0} min", (s / 60.0).floor()),
        );
        format!("{age}, by {}: {}", self.who, self.reason)
    }
}

// The hold standing under `common`; none where its file is missing. A file that does not parse is a hold whose reason says so.
#[must_use]
pub fn read(common: &Path) -> Option<Hold> {
    let text = std::fs::read_to_string(path(common)).ok()?;
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let field = |k: &str, or: &str| v[k].as_str().unwrap_or(or).to_owned();
    Some(Hold {
        utc: field("utc", ""),
        reason: field("reason", "its file does not parse"),
        who: field("who", "an unread holder"),
        // a file without the field, or one that does not parse, is a plain hold
        wind_down: v["wind_down"] == true,
    })
}

// Why the lane winds down under `common`: a hold placed with `make lane-hold WIND_DOWN=1`, or any hold that stands while the pool is paused
// (`make pool-pause`, [`crate::pool_hold::paused`]). None where no hold stands, or where it is a plain hold with no pause. Under a
// wind-down the lane's runner parks its batch in flight at its next safe point, with no new gate attempt and no builder launched, where a
// plain hold lets it finish (`rust/gate/crates/lane_batch/src/run/park.rs`). The pause alone winds nothing down: a lane that is not held
// still lands what the pool handed in.
// PROCESS: `LANE_HOLD_RELEASED.wind_down_parks`
#[must_use]
pub fn winding(common: &Path) -> Option<String> {
    let h = read(common)?;
    let by = format!("by {}: {}", h.who, h.reason);
    if h.wind_down {
        return Some(format!(
            "the lane is wound down by make lane-hold WIND_DOWN=1 ({by})"
        ));
    }
    let pause = crate::pool_hold::paused(common)?;
    Some(format!(
        "the lane is held ({by}) under the pool's pause ({})",
        pause.reason
    ))
}

// `hold` recorded under `common`, written whole, so a reader sees no hold or all of it. It is swapped in
// ([`karo_os::file_swap`]): one found empty after the machine stopped still reads as a hold.
//
// # Errors
//
// The directory or file that cannot be written, as a line naming it.
pub fn write(common: &Path, hold: &Hold) -> Result<(), String> {
    let file = path(common);
    let mut v = json!({"utc": hold.utc, "reason": hold.reason, "who": hold.who});
    // written only where it stands, so a plain hold's file has no such field
    if hold.wind_down {
        v["wind_down"] = json!(true);
    }
    let text = v.to_string() + "\n";
    std::fs::create_dir_all(lane_dir(common))
        .and_then(|()| karo_os::file_swap::put(&file, text.as_bytes()))
        .map_err(|e| format!("lane: {}: {e}", file.display()))
}

// The hold removed: true where one stood.
//
// # Errors
//
// A file that stands and cannot be removed, as a line naming it.
pub fn remove(common: &Path) -> Result<bool, String> {
    match std::fs::remove_file(path(common)) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("lane: {}: {e}", path(common).display())),
    }
}

// A hold as the Stop rule reads it: the hold, its age and, counted only when asked ([`Standing::waiting`]), the hand-ins waiting under it.
#[derive(Debug, Clone)]
pub struct Standing<'a> {
    pub hold: Hold,
    // Seconds; none where the hold's time does not parse.
    pub age_s: Option<f64>,
    // [`Hold::said`] at the reading's time.
    pub said: String,
    // The reading its hand-ins are counted from.
    pub reading: &'a Reading,
}

impl Standing<'_> {
    // The hand-ins waiting on the lane ([`Reading::waiting`]), read without asking `origin/main`. The count parses the lane's log, some
    // 0.3 s, and nearly every Stop under a hold says no line and needs none.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.reading.waiting().len()
    }

    // The hold in one line, in the one wording of every hook that names it (at the prompt `clone-sync-hooks`, at a Stop `pool-idle-hooks`):
    // its age, holder and reason, the hand-ins waiting under it, and the release command of `clone`. Each caller puts its own name before
    // it.
    // PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
    #[must_use]
    pub fn line(&self, clone: &Path) -> String {
        format!(
            "the lane is HELD ({}), {} hand-in(s) waiting under it - no runner starts until: make -C {} lane-release",
            self.said,
            self.waiting(),
            clone.display()
        )
    }

    // Whether the Stop is held: hand-ins wait, and the hold is `bound` seconds old or of no readable age.
    // PROCESS: `LANE_HOLD_RELEASED.stale_bound`
    #[must_use]
    pub fn stale(&self, bound: f64) -> bool {
        self.age_s.is_none_or(|s| s >= bound) && self.waiting() > 0
    }
}

// The hold standing at `now` under the reading `r`'s common directory; none where no hold stands. It costs one file's read: the lane's
// log is read once for all of a Stop's questions, and only when one of them needs it.
#[must_use]
pub fn standing_in(r: &Reading, now: f64) -> Option<Standing<'_>> {
    let hold = read(r.common())?;
    Some(Standing {
        age_s: hold.age_s(now),
        said: hold.said(now),
        hold,
        reading: r,
    })
}

#[cfg(test)]
mod tests;
