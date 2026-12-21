// THE LANE'S HOLD (feature 461 T152): a recorded hold on the landing lane for a hand landing, which a builder's hand-in does not
// undo. WHY: every hand-in from phase 2's base starts the runner (the lane crate's `runner::on_hand_in`), so on 2026-11-28 `make
// lane-stop` held the lane and a hand-in restarted it three times - T108's at ~19:08Z, whose batch 461-17 landed under the hand
// landing's gate and refused its push on a merge conflict in plan-done.md; T146/T144's at ~19:18Z, stopped by hand with `NOW=1`; and
// once more before the re-landing - and 461 T113's tree lock does not cover it: a hand landing's gate runs in the session's clone,
// not in the lane's tree.
//
// THE HOLD IS A FILE, `l7r-lane/hold.json` of the git common directory: one JSON object, `utc`, `reason`, `who`. `make lane-hold
// REASON=` writes it and `make lane-release` removes it (the lane crate's `hold.rs`, which also writes the `hold` and `release`
// lines of the lane's log); while it stands no runner starts, `make lane-start` is refused, a running runner ends after its batch
// in flight, `make lane` shows it first and `make lane-wait` calls nothing of it a fault - and wakes once where work has waited under it [`STALE_S`]. A file and not a line of the log read
// back: every reader asks it at each tick or Stop, and one `stat` answers "no hold". The reader lives here because the pool-idle
// Stop guard reads it too, and the guard reaches no gate crate.
//
// A FILE THAT DOES NOT PARSE IS A HOLD ALL THE SAME ([`read`]): the hold is the wider, safer state, and a lane read as free over a
// damaged hold file would start a runner under the hand landing it was placed for. `make lane-release` removes it either way.
// PROCESS: `LANE_HOLD_RELEASED.unparsed_is_hold`
//
// NAMED AT THE PROMPT, HELD AT A STOP ONCE STALE ([`standing`]): a standing hold is named in one line ([`Standing::line`]) at
// the coordinator's next prompt, once until it changes (468 T107; `clone-sync-hooks`, beside the lane's unread lines), so it is
// not forgotten - at the prompt because a hook's plain output at a passing Stop is not read by the model (461 T143's finding from
// the hook documentation) - and the Stop is held ONCE a hold with a reminder and the release command, where hand-ins wait under
// a hold older than [`STALE_S`] or it has stood `crate::deliberate::REMIND_S` (`pool-idle-hooks`; 477 T750: a recorded hold a
// deliberate stop, the Stop no longer held every turn with an escape).
// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the lane's recorded hold (make lane-hold, make lane-release, the Stop rule)

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::lane_wake::Reading;
use l7r_base::names::lane_dir;

// The hold's file, in the lane's directory.
pub const FILE: &str = "hold.json";
// GUESS knob (`LANE_HOLD_STALE_S`, 461 T152): how old a hold with hand-ins waiting under it may grow before the Stop rule holds the
// coordinator's turn, once (477 T750), with the release command. WHY 30 minutes: the lane's own gate attempts of 2026-11-28 ran 0.3 to 28.5 minutes
// (its `run` lines, as `wake.rs`'s `STALL_S` records them), and a hand landing runs that gate once, so a hold past 30 with work
// queued behind it is more likely forgotten than in use; no record states the figure, so it is a knob to move, never a target to
// defend.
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
    // GUARD_EDIT_OK: feature 477 T751 - adding an operation, the hold's wind-down mode (make lane-hold WIND_DOWN=1)
    // Whether it WINDS THE LANE DOWN (477 T751, [`winding`]): the batch in flight parked at its next safe point, not finished.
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
        l7r_base::iso::parse(&self.utc).map(|at| (now - at).max(0.0))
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

// The hold standing under `common`; none where its file is missing. A file that does not parse is a hold whose reason says so (the
// module's doc).
// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the hold's reader (the red-first run's stub taken out)
#[must_use]
pub fn read(common: &Path) -> Option<Hold> {
    let text = std::fs::read_to_string(path(common)).ok()?;
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let field = |k: &str, or: &str| v[k].as_str().unwrap_or(or).to_owned();
    Some(Hold {
        utc: field("utc", ""),
        reason: field("reason", "its file does not parse"),
        who: field("who", "an unread holder"),
        // 477 T751: a file with no field (every hold before it), or one that does not parse, is a plain hold
        wind_down: v["wind_down"] == true,
    })
}

// GUARD_EDIT_OK: feature 477 T751 - adding an operation, the wind-down's reading
// THE WIND-DOWN (477 T751): why the lane winds down under `common` - a hold placed with it (`make lane-hold WIND_DOWN=1`), or any
// hold standing while the pool is paused (`make pool-pause`, [`crate::pool_hold::paused`]: the GM's run stopped) - none where no
// hold stands or it is a plain hold with no pause. Under it the lane's runner parks its batch in flight at its next safe point (no
// new gate attempt, no builder launched) rather than finishing it, as a plain hold lets it (the lane crate's `lane_batch/src/run/park.rs`).
// The pause alone winds nothing down: the lane, unheld, still lands what the pool handed in.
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

// `hold` recorded under `common`, written whole: beside the file, then renamed over it, so a reader sees no hold or all of it.
//
// # Errors
//
// The directory or file that cannot be written, as a line naming it.
pub fn write(common: &Path, hold: &Hold) -> Result<(), String> {
    let file = path(common);
    let tmp = lane_dir(common).join(format!("{FILE}.{}", std::process::id()));
    let mut v = json!({"utc": hold.utc, "reason": hold.reason, "who": hold.who});
    // GUARD_EDIT_OK: feature 477 T751 - the wind-down written only where it stands, a plain hold's file as before
    if hold.wind_down {
        v["wind_down"] = json!(true);
    }
    let text = v.to_string() + "\n";
    std::fs::create_dir_all(lane_dir(common))
        .and_then(|()| std::fs::write(&tmp, text))
        .and_then(|()| std::fs::rename(&tmp, &file))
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

// A hold as the Stop rule reads it: the hold, its age and the hand-ins waiting under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    pub hold: Hold,
    // Seconds; none where the hold's time does not parse.
    pub age_s: Option<f64>,
    // GUARD_EDIT_OK: feature 468 T230 - fix-up r264: the doc names `Reading::waiting`, `lane_wake::waiting` removed as dead
    // The hand-ins waiting on the lane (`lane_wake::Reading::waiting`: `origin/main` not asked, the Stop rule's reading).
    pub waiting: usize,
    // [`Hold::said`] at the reading's time.
    pub said: String,
}

impl Standing {
    // The hold in ONE line, the one wording of every hook that names it (the prompt's line, `clone-sync-hooks`; the last line of
    // a Stop's block, `pool-idle-hooks`): its age, holder and reason, the hand-ins waiting under it, and the release command of
    // `clone`. Each caller puts its own name before it.
    // PROCESS: `LANE_HOLD_RELEASED.named_at_prompt`
    #[must_use]
    pub fn line(&self, clone: &Path) -> String {
        format!(
            "the lane is HELD ({}), {} hand-in(s) waiting under it - no runner starts until: make -C {} lane-release",
            self.said,
            self.waiting,
            clone.display()
        )
    }

    // Whether the Stop is held: hand-ins wait, and the hold is `bound` seconds old or of no readable age.
    // PROCESS: `LANE_HOLD_RELEASED.stale_bound`
    #[must_use]
    pub fn stale(&self, bound: f64) -> bool {
        self.waiting > 0 && self.age_s.is_none_or(|s| s >= bound)
    }
}

// The hold standing under `common` at `now`, with the hand-ins waiting under it; none - at the cost of one read of a missing
// file - where no hold stands.
#[must_use]
pub fn standing(common: &Path, now: f64) -> Option<Standing> {
    standing_in(&Reading::new(common.to_path_buf()), now)
}

// GUARD_EDIT_OK: feature 470 T141 - the standing hold's waiting hand-ins asked of the Stop's one reading of the lane
// [`standing`] asked of the reading `r` (470 T141: the Stop's one reading of the lane); the lane is read only where a hold stands.
#[must_use]
pub fn standing_in(r: &Reading, now: f64) -> Option<Standing> {
    let hold = read(r.common())?;
    Some(Standing {
        age_s: hold.age_s(now),
        waiting: r.waiting().len(),
        said: hold.said(now),
        hold,
    })
}

#[cfg(test)]
mod tests;
