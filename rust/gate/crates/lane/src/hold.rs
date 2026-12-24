// THE LANE'S HOLD, ITS VERBS: `l7r-gate lane hold` behind `make lane-hold REASON="<two words or more>"` and `l7r-gate lane release` behind
// `make lane-release`. The hold itself - its file `l7r-lane/hold.json`, its reader and why it exists - is `l7r_lane::lane_hold`, which the
// pool-idle Stop guard reads too. Here are its two writers, each a line of the lane's log (`hold`, `release`; never with a `batch` field,
// which would file the line under a batch), and the lines the other verbs say of a standing hold.
//
// WHO ENFORCES IT. `runner::start` starts no runner under a hold; it asks before its reset and build and again after them, since a build
// takes minutes. `runner::on_hand_in` says that the hand-in is queued instead of starting a runner. And the runner itself reads the hold:
// `runner::work_cli` leaves before its lock, and `runner::work`'s loop ends between batches, its `stop` line's `why` `make lane-hold`. So
// the hold asks the stop itself, and a caller runs no `make lane-stop` beside it: a stop request names one pid and is dropped by the next
// runner, where every runner reads the hold at every tick. The batch in flight finishes first, as `make lane-stop` leaves it. `make
// lane-stop NOW=1` still ends that batch at once, and it is resumed after the release.
// PROCESS: `LANE_HOLD_RELEASED.runner_held`
//
// A WIND-DOWN PARKS THE BATCH INSTEAD ([`hold_as`]). Under `make lane-hold WIND_DOWN=1`, or under any hold while the pool is paused
// (`lane_hold::winding`), the runner parks its batch in flight before its next gate attempt and starts no builder
// (`lane_batch/src/run/park.rs`), and the batch is left open for the release to resume. A plain hold, for a landing by hand, lets it
// finish.
// PROCESS: `LANE_HOLD_RELEASED.wind_down_parks`
//
// THE RELEASE STARTS THE RUNNER where work waits for one, an open batch or a waiting hand-in, and the hand-in base is one at which the lane
// serves hand-ins. The hand-ins made under the hold started no runner, so without this they would lie unserved until the next hand-in, and
// `make lane-wait` would soon call it a fault. A hold left standing over waiting work wakes `make lane-wait` once at `LANE_HOLD_STALE_S`
// (`wake::held_stale`).
// PROCESS: `LANE_HOLD_RELEASED.release_starts_runner`
//
// A HAND LANDING HOLDS THE LANE ITSELF ([`Hand`]). `make land` let through outside the lane's tree (`LAND_HERE_OK`, `route.rs` of the
// `land_run` crate) places the hold at its start where none stands, through [`hold`], so it waits for the runner's batch in flight as `make
// lane-hold` does. At its end, red or green, it lifts what it placed through [`release`], so the runner starts where hand-ins wait. A hold
// that already stood is left standing, since the hand that placed it on purpose lifts it, and so is one that replaced the landing's own
// while it ran.
//
// A landing ended by TERM exits from its signal handler without reaching its end. So `make land-stop`, once the landing it stopped has
// ended, lifts a standing hold whose reason is a hand landing's and whose holder is its own tree (`lift_stopped`). A TERM sent another way
// leaves the hold to the pool-idle Stop rule, which names it once it is stale.
// PROCESS: `LANE_HOLD_RELEASED.hand_landing_holds`

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::Reply;
use l7r_lane::lane_hold::{self, Hold};
use serde_json::json;

use crate::locks;
use crate::log::{self, Batch};
pub(crate) use l7r_gate_lane_base::hold::{alone, now, standing, status_line};

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// Who holds, where the caller named no one: the tree the command ran in, by the name of its top directory, the nearest one above that
// holds a `.git` (a linked tree's is a file); outside any tree, the directory itself.
fn tree_of(cwd: &Path) -> String {
    let at = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    let top = at.ancestors().find(|a| a.join(".git").exists());
    let name = top.and_then(Path::file_name).map_or_else(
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

// [`hold`], a WIND-DOWN where `wind_down` (`make lane-hold WIND_DOWN=1`): the running runner parks its batch in flight at its next gate
// attempt or builder launch ([`crate::run`]'s `park`), rather than finishing it.
#[must_use]
pub fn hold_as(
    common: &Path,
    cwd: &Path,
    (reason, who): (Option<&str>, Option<&str>),
    wind_down: bool,
    wait_s: f64,
) -> Reply {
    let reason = reason.unwrap_or_default().trim();
    if !l7r_base::escape::enough(reason) {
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
    // a wind-down (this hold's, or any hold under the pool's pause) parks the batch in flight rather than finishing it
    let winding = lane_hold::winding(common);
    if let Some(why) = &winding {
        let _ = writeln!(out, "lane: winding down ({why}): the runner parks its batch in flight before its next gate attempt or builder launch - no new gate, fix-up or run-list builder; make lane-release starts it again on the batch where it stopped");
    }
    out += &runner_said(common, winding.is_some(), &|| {
        locks::within(wait_s, || !locks::held(common))
    });
    reply(out, String::new(), 0)
}

// The hold's line on the runner under `common`: none runs, or it ended inside the wait `ended`, or what it ends after. Its pid is read
// before the wait, since a runner that ended names none.
fn runner_said(common: &Path, winding: bool, ended: &dyn Fn() -> bool) -> String {
    if !locks::held(common) {
        return "lane: no runner runs\n".to_owned();
    }
    let pid = locks::holder(common).map_or_else(String::new, |p| format!(" (pid {p})"));
    if ended() {
        format!("lane: the runner{pid} ended, no batch in flight\n")
    } else if winding {
        format!("lane: the runner{pid} parks at its next safe point (make lane shows it; make lane-stop NOW=1 TIER=lane ends it at once)\n")
    } else {
        format!("lane: the runner{pid} ends after its batch in flight (make lane shows it; make lane-stop NOW=1 TIER=lane ends it at once)\n")
    }
}

// `make lane-release`: the hold under `common` removed and its `release` line written. Then, where `serve` (the hand-in base is one at
// which the lane serves hand-ins) and a batch is open or a hand-in waits, the runner is started through `start`, whose reply follows and
// whose exit is this one's. With no hold, says so, exit 0.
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
    if !(serve && (open || !crate::waiting::waiting_on(common).is_empty())) {
        out.push_str("lane: no runner started: nothing waits for one\n");
        return reply(out, String::new(), 0);
    }
    let started = start();
    reply(out + &started.stdout, started.stderr, started.code)
}

// A hand landing's hold on the lane (the module's doc): placed where none stands, lifted only where it is the one placed.
pub struct Hand<'a> {
    // The clone's git common directory; none where the landing runs in no repository (nothing is held then).
    pub common: Option<PathBuf>,
    // The tree the landing runs in, which names the holder.
    pub cwd: PathBuf,
    // Whether the lane serves hand-ins at the hand-in base: the release then starts the runner where work waits.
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

impl l7r_gate_land_run::HandHold for Hand<'_> {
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
            Some(h) if h.reason.starts_with(l7r_gate_land_run::HAND_HOLD) && h.who == tree_of(&self.cwd) => {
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

    // a repair's builder that found it already built answers it moot from its own tree (`make builder-done ALREADY_BUILT=`)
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
