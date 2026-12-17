// THE LANE'S HOLD, ITS VERBS (feature 461 T152): `l7r-gate lane hold` behind `make lane-hold REASON="<two words or more>"` and
// `l7r-gate lane release` behind `make lane-release`. The hold itself - its file `l7r-lane/hold.json`, its reader and why it exists
// (the three restarts of 2026-11-28 under a hand landing) - is `l7r_shared::lane_hold`, which the pool-idle Stop guard reads too;
// here are the two writers, each a line of the lane's log (`hold`, `release`; never a `batch` field, which would file the line
// under a batch), and the lines the other verbs say of a standing hold.
//
// WHO ENFORCES IT: `runner::start` starts no runner under a hold (asked before its reset and build and again after them, a build
// taking minutes), `runner::on_hand_in` says the hand-in is queued instead of starting one, and THE RUNNER ITSELF reads the hold -
// `runner::work_cli` leaves before its lock, `runner::work`'s loop ends between batches, its `stop` line `why` `make lane-hold`. So
// THE HOLD ASKS THE STOP ITSELF: a caller runs no `make lane-stop` beside it (a decision; a stop request names one pid and is
// dropped by the next runner, where the hold is read by every runner at every tick), and the batch in flight finishes first, as
// `make lane-stop` leaves it. `make lane-stop NOW=1` still ends that batch at once; it is resumed after the release.
//
// A WIND-DOWN PARKS THE BATCH INSTEAD (477 T751, [`hold_as`]): `make lane-hold WIND_DOWN=1`, or any hold standing under the pool's
// pause (`lane_hold::winding`), has the runner park its batch in flight before its next gate attempt and start no builder
// (`runner/run/park.rs`), the batch left open for the release's resume - a plain hold, for a landing by hand, still lets it finish.
//
// THE RELEASE STARTS THE RUNNER where work waits for one (a decision): from phase 2's base, an open batch or a waiting hand-in.
// The hand-ins made under the hold started no runner, so without it they would lie unserved until the next hand-in, and `make
// lane-wait` would call it a fault thirty seconds later. A hold left standing over waiting work wakes `make lane-wait` once
// at `LANE_HOLD_STALE_S` (`wake::held_stale`).
//
// A HAND LANDING HOLDS THE LANE ITSELF (461 T160, [`Hand`]): `make land` let through outside the lane's tree (`LAND_HERE_OK`, the land
// crate's `route.rs`) places the hold at its start where none stands, through [`hold`] (so it waits for the runner's batch in flight
// as `make lane-hold` does), and at its end, red or green, lifts what it placed through [`release`] (so the runner starts where
// hand-ins wait). A hold already standing - placed by hand, on purpose - is left standing (a decision: the hand that placed it lifts
// it), and so is one that replaced the landing's own while it ran. A landing ended by TERM exits from its signal handler without its
// end, so `make land-stop`, once the landing it stopped has ended, lifts a hold standing whose reason is a hand landing's and whose
// holder is its own tree (461 T186, `lift_stopped`: before it the hold stood until the pool-idle Stop rule named it stale); a TERM
// sent another way still leaves it to that rule.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_shared::lane_hold::{self, Hold};
use serde_json::json;

use crate::log::{self, Batch};
use crate::runner;

// The hold standing under `common`, where one does.
#[must_use]
pub fn standing(common: &Path) -> Option<Hold> {
    lane_hold::read(common)
}

// Seconds since the epoch.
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

// `make lane`'s first line of a standing hold at `now`, with the runner still finishing its batch where one lives; empty with none.
#[must_use]
pub fn status_line(common: &Path, now: f64) -> String {
    let Some(h) = standing(common) else {
        return String::new();
    };
    let runner = match (runner::held(common), lane_hold::winding(common)) {
        // 477 T751: a wind-down parks the batch rather than finishing it
        (true, Some(_)) => {
            "; the runner parks its batch in flight at its next safe point (a wind-down)"
        }
        (true, None) => "; the runner is finishing its batch in flight",
        (false, _) => "",
    };
    format!(
        "lane: HELD ({}) - no lane runner starts and make lane-start starts only the correctness tier's until make lane-release{runner}\n",
        h.said(now)
    )
}

// What a start refused under `h` says at `now`: `make lane-start`'s stderr, and the reason no runner follows a build.
#[must_use]
pub fn refusal(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): no runner started - make lane-release lifts the hold, and starts the runner where hand-ins wait\n",
        h.said(now)
    )
}

// What `make lane-start` under `h` says at `now` (461 T184): the lane's runner not started, the correctness tier's started alone -
// the hold does not hold that tier (`runner::check`'s doc), so a start under it is no refusal.
#[must_use]
pub fn alone(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): the lane's runner is not started - make lane-release lifts the hold, and starts it where hand-ins wait; the correctness tier's runner, which the hold does not hold, starts alone\n",
        h.said(now)
    )
}

// What a hand-in made under `h` is told at `now`, in one line.
#[must_use]
pub fn queued(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): this hand-in is committed and queued, and no runner is started - make lane-release starts it\n",
        h.said(now)
    )
}

// Who holds, where the caller named no one: the tree the command ran in, by its top directory's name.
fn tree_of(cwd: &Path) -> String {
    let top = crate::lane::git(cwd, &["rev-parse", "--show-toplevel"]).unwrap_or_default();
    let name = Path::new(top.trim()).file_name().map_or_else(
        || cwd.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    format!("the tree {name}")
}

// `make lane-hold REASON=`: the hold recorded under `common` by `who` (else the tree of `cwd`), its `hold` line written, and the
// running runner waited for `wait_s` - it ends after its batch in flight, reading the hold itself. Exit 2 with no reason of two
// words, 1 where a hold stands already (kept as it is) or the file or line cannot be written.
#[must_use]
pub fn hold(
    common: &Path,
    cwd: &Path,
    reason: Option<&str>,
    who: Option<&str>,
    wait_s: f64,
) -> Reply {
    hold_as(common, cwd, (reason, who), false, wait_s)
}

// [`hold`], a WIND-DOWN where `wind_down` (477 T751, `make lane-hold WIND_DOWN=1`): the running runner parks its batch in flight at
// its next gate attempt or builder launch ([`crate::runner::run`]'s `park`), rather than finishing it.
#[must_use]
pub fn hold_as(
    common: &Path,
    cwd: &Path,
    (reason, who): (Option<&str>, Option<&str>),
    wind_down: bool,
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
        wind_down,
    };
    let mut line = json!({"reason": h.reason, "who": h.who});
    if wind_down {
        line["wind_down"] = json!(true);
    }
    let wrote =
        lane_hold::write(common, &h).and_then(|()| log::append(common, &h.utc, "hold", &line));
    if let Err(e) = wrote {
        return reply(String::new(), e + "\n", 1);
    }
    let mut out = format!(
        "lane: held by {}: {} - a hand-in commits and queues and starts no runner, make lane-start starts only the correctness tier's runner; make lane-release lifts it\n",
        h.who, h.reason
    );
    // 477 T751: a wind-down (this hold's, or any hold under the pool's pause) parks the batch in flight rather than finishing it
    let winding = lane_hold::winding(common);
    if let Some(why) = &winding {
        let _ = writeln!(out, "lane: winding down ({why}): the runner parks its batch in flight before its next gate attempt or builder launch - no new gate, fix-up or run-list builder; make lane-release starts it again on the batch where it stopped");
    }
    if runner::held(common) {
        let pid = runner::holder(common).map_or_else(String::new, |p| format!(" (pid {p})"));
        let _ = if runner::within(wait_s, || !runner::held(common)) {
            writeln!(out, "lane: the runner{pid} ended, no batch in flight")
        } else if winding.is_some() {
            writeln!(out, "lane: the runner{pid} parks at its next safe point (make lane shows it; make lane-stop NOW=1 ends it at once)")
        } else {
            writeln!(out, "lane: the runner{pid} ends after its batch in flight (make lane shows it; make lane-stop NOW=1 ends it at once)")
        };
    } else {
        out.push_str("lane: no runner runs\n");
    }
    reply(out, String::new(), 0)
}

// `make lane-release`: the hold under `common` removed and its `release` line written; then, where `serve` (phase 2's base) and
// a batch is open or a hand-in waits, the runner started through `start`, whose reply follows and whose exit is this one's. With no
// hold, says so, exit 0.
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

// A hand landing's hold on the lane (461 T160, the module's doc): placed where none stands, lifted only where it is the one placed.
pub struct Hand<'a> {
    // The clone's git common directory; none where the landing runs in no repository (nothing is held then).
    pub common: Option<PathBuf>,
    // The tree the landing runs in, which names the holder.
    pub cwd: PathBuf,
    // Phase 2's base: the release starts the runner where work waits.
    pub serve: bool,
    // The runner's start, as `make lane-release` runs it.
    pub start: &'a dyn Fn() -> Reply,
    // How long the placing waits for a running runner's batch in flight.
    pub wait_s: f64,
    // Where each line is said (the landing's stderr).
    pub say: &'a dyn Fn(&str),
    // The hold this landing placed, while it stands.
    pub placed: RefCell<Option<Hold>>,
}

impl l7r_gate_land::land::HandHold for Hand<'_> {
    fn place(&self, reason: &str) {
        let Some(common) = &self.common else {
            return;
        };
        if let Some(h) = standing(common) {
            (self.say)(&format!(
                "lane: a hold stands already ({}) - this hand landing leaves it standing at its end; make lane-release lifts it\n",
                h.said(now())
            ));
            return;
        }
        let r = hold(common, &self.cwd, Some(reason), None, self.wait_s);
        (self.say)(&(r.stdout + &r.stderr));
        if r.code == 0 {
            self.placed.replace(standing(common));
        }
    }

    fn lift(&self) {
        let (Some(common), Some(mine)) = (&self.common, self.placed.take()) else {
            return;
        };
        match standing(common) {
            Some(h) if h == mine => {
                let r = release(common, self.serve, self.start);
                (self.say)(&(r.stdout + &r.stderr));
            }
            Some(h) => (self.say)(&format!(
                "lane: the hold this hand landing placed was replaced ({}) - it stands as it is; make lane-release lifts it\n",
                h.said(now())
            )),
            None => (self.say)("lane: the hold this hand landing placed was lifted already\n"),
        }
    }

    fn lift_stopped(&self) {
        let Some(common) = &self.common else {
            return;
        };
        match standing(common) {
            Some(h) if h.reason.starts_with(l7r_gate_land::land::HAND_HOLD) && h.who == tree_of(&self.cwd) => {
                let r = release(common, self.serve, self.start);
                (self.say)(&(r.stdout + &r.stderr));
            }
            Some(h) => (self.say)(&format!(
                "lane: the hold standing ({}) is no stopped landing's of this tree - it stands; make lane-release lifts it\n",
                h.said(now())
            )),
            None => {}
        }
    }

    // 468 T143: a repair's builder that found it already built answers it moot from its own tree (`make builder-done ALREADY_BUILT=`)
    fn moot(&self, repair: &str, reason: &str) -> Reply {
        let Some(common) = &self.common else {
            return Reply {
                stdout: String::new(),
                stderr: format!("lane: {} is in no git repository\n", self.cwd.display()),
                code: 1,
            };
        };
        crate::moot::moot(
            common,
            Some(repair),
            Some(reason),
            &l7r_gate_core::record::repo::utc_now(),
        )
    }
}

#[cfg(test)]
mod tests;
