//! THE LANE'S HOLD, ITS VERBS (feature 461 T152): `l7r-gate lane hold` behind `make lane-hold REASON="<two words or more>"` and
//! `l7r-gate lane release` behind `make lane-release`. The hold itself - its file `l7r-lane/hold.json`, its reader and why it exists
//! (the three restarts of 2026-11-28 under a hand landing) - is `l7r_shared::lane_hold`, which the pool-idle Stop guard reads too;
//! here are the two writers, each a line of the lane's log (`hold`, `release`; never a `batch` field, which would file the line
//! under a batch), and the lines the other verbs say of a standing hold.
//!
//! WHO ENFORCES IT: `runner::start` starts no runner under a hold (asked before its reset and build and again after them, a build
//! taking minutes), `runner::on_hand_in` says the hand-in is queued instead of starting one, and THE RUNNER ITSELF reads the hold -
//! `runner::work_cli` leaves before its lock, `runner::work`'s loop ends between batches, its `stop` line `why` `make lane-hold`. So
//! THE HOLD ASKS THE STOP ITSELF: a caller runs no `make lane-stop` beside it (a decision; a stop request names one pid and is
//! dropped by the next runner, where the hold is read by every runner at every tick), and the batch in flight finishes first, as
//! `make lane-stop` leaves it. `make lane-stop NOW=1` still ends that batch at once; it is resumed after the release.
//!
//! THE RELEASE STARTS THE RUNNER where work waits for one (a decision): from phase 2's base, an open batch or a waiting hand-in.
//! The hand-ins made under the hold started no runner, so without it they would lie unserved until the next hand-in, and `make
//! lane-wait` would call it a fault thirty seconds later. A hold left standing over waiting work wakes `make lane-wait` once
//! at `LANE_HOLD_STALE_S` (`wake::held_stale`).

use std::fmt::Write as _;
use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_shared::lane_hold::{self, Hold};
use serde_json::json;

use crate::log::{self, Batch};
use crate::runner;

/// The hold standing under `common`, where one does.
#[must_use]
pub fn standing(common: &Path) -> Option<Hold> {
    lane_hold::read(common)
}

/// Seconds since the epoch.
#[must_use]
pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

/// `make lane`'s first line of a standing hold at `now`, with the runner still finishing its batch where one lives; empty with none.
#[must_use]
pub fn status_line(common: &Path, now: f64) -> String {
    let Some(h) = standing(common) else {
        return String::new();
    };
    let runner = if runner::held(common) {
        "; the runner is finishing its batch in flight"
    } else {
        ""
    };
    format!(
        "lane: HELD ({}) - no runner starts and make lane-start is refused until make lane-release{runner}\n",
        h.said(now)
    )
}

/// What a start refused under `h` says at `now`: `make lane-start`'s stderr, and the reason no runner follows a build.
#[must_use]
pub fn refusal(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): no runner started - make lane-release lifts the hold, and starts the runner where hand-ins wait\n",
        h.said(now)
    )
}

/// What a hand-in made under `h` is told at `now`, in one line.
#[must_use]
pub fn queued(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): this hand-in is committed and queued, and no runner is started - make lane-release starts it\n",
        h.said(now)
    )
}

/// Who holds, where the caller named no one: the tree the command ran in, by its top directory's name.
fn tree_of(cwd: &Path) -> String {
    let top = crate::lane::git(cwd, &["rev-parse", "--show-toplevel"]).unwrap_or_default();
    let name = Path::new(top.trim()).file_name().map_or_else(
        || cwd.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    format!("the tree {name}")
}

/// `make lane-hold REASON=`: the hold recorded under `common` by `who` (else the tree of `cwd`), its `hold` line written, and the
/// running runner waited for `wait_s` - it ends after its batch in flight, reading the hold itself. Exit 2 with no reason of two
/// words, 1 where a hold stands already (kept as it is) or the file or line cannot be written.
#[must_use]
pub fn hold(
    common: &Path,
    cwd: &Path,
    reason: Option<&str>,
    who: Option<&str>,
    wait_s: f64,
) -> Reply {
    let reason = reason.unwrap_or_default().trim();
    if !l7r_shared::escape::enough(reason) {
        return reply(
            String::new(),
            "lane: a hold states why - make lane-hold REASON=\"<why the lane is held, two words or more>\"\n".to_owned(),
            2,
        );
    }
    if let Some(h) = standing(common) {
        return reply(
            String::new(),
            format!(
                "lane: already held ({}) - it stands as it is; make lane-release lifts it\n",
                h.said(now())
            ),
            1,
        );
    }
    let who = who
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map_or_else(|| tree_of(cwd), str::to_owned);
    let h = Hold {
        utc: l7r_gate_core::record::repo::utc_now(),
        reason: reason.to_owned(),
        who,
    };
    let wrote = lane_hold::write(common, &h).and_then(|()| {
        log::append(
            common,
            &h.utc,
            "hold",
            &json!({"reason": h.reason, "who": h.who}),
        )
    });
    if let Err(e) = wrote {
        return reply(String::new(), e + "\n", 1);
    }
    let mut out = format!(
        "lane: held by {}: {} - a hand-in commits and queues and starts no runner, make lane-start is refused; make lane-release lifts it\n",
        h.who, h.reason
    );
    if runner::held(common) {
        let pid = runner::holder(common).map_or_else(String::new, |p| format!(" (pid {p})"));
        let _ = if runner::within(wait_s, || !runner::held(common)) {
            writeln!(out, "lane: the runner{pid} ended, no batch in flight")
        } else {
            writeln!(out, "lane: the runner{pid} ends after its batch in flight (make lane shows it; make lane-stop NOW=1 ends it at once)")
        };
    } else {
        out.push_str("lane: no runner runs\n");
    }
    reply(out, String::new(), 0)
}

/// `make lane-release`: the hold under `common` removed and its `release` line written; then, where `serve` (phase 2's base) and
/// a batch is open or a hand-in waits, the runner started through `start`, whose reply follows and whose exit is this one's. With no
/// hold, says so, exit 0.
#[must_use]
pub fn release(common: &Path, serve: bool, start: &dyn Fn() -> Reply) -> Reply {
    let Some(h) = standing(common) else {
        return reply("lane: no hold stands\n".to_owned(), String::new(), 0);
    };
    let at = l7r_gate_core::record::repo::utc_now();
    let gone = lane_hold::remove(common).and_then(|_| {
        log::append(
            common,
            &at,
            "release",
            &json!({"reason": h.reason, "who": h.who, "held_since": h.utc}),
        )
    });
    if let Err(e) = gone {
        return reply(String::new(), e + "\n", 1);
    }
    let mut out = format!("lane: released (held {})\n", h.said(now()));
    let open = log::batches(&log::read(common)).iter().any(Batch::open);
    if !(serve && (open || !crate::wake::waiting_on(common).is_empty())) {
        out.push_str("lane: no runner started: nothing waits for one\n");
        return reply(out, String::new(), 0);
    }
    let started = start();
    reply(out + &started.stdout, started.stderr, started.code)
}

#[cfg(test)]
mod tests;
