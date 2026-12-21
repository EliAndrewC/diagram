// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
// A `SCHED_OK` PASS, KEPT UNTIL ITS PICK CHANGES (470 T158, the tier review of lane-221's finding f284 on 470 T151): a pass kept here
// holds the line and the pick's STATE - a task's handout command and its hand-ins, a lane repair's command, ejected changes and its
// feature's open tooling fixes - and the scheduling policy passes its pick over while the pick reads the same ([`standing`]); a
// changed pick ends it, as does `make pool-hold CLEAR=1` naming it. NO STOP RECORDS A PASS NOW (490 T66): the Stop's writer was
// reached by no live path once the turn-end demand retired and is deleted; a pass already kept is
// read until it ends or lapses, and [`record`] is the tests' writer of one.
//
// WHY KEPT: 468 T163 (the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it is costing us a
// lot of extra turns and tokens") - a line satisfying one Stop alone named two unworkable picks at alternate Stops (463 T151's repair
// r224 and 470 T115 from ~04:10Z), each a forced turn; and the GM's amendment to 470 T133 counts "a `SCHED_OK` pass naming why" as a
// recorded decision. WHY ITS OWN FILE, `sched-pass.json` of the git common directory: 468 T163 kept it in `pool-hold.json`
// (`l7r_lane::pool_hold`), so at 2026-12-05T23:33:41Z 468 T228 and 470 T136 read as "held for the GM's go" until the session lifted them
// by hand (470 T151, which retired the memory whole). A pass is no hold and is never said as one.
//
// A PASS LAPSES AFTER A BOUND (477 T240, [`LAPSE_SECS`]): 477 T193, T197 and T206, set aside at 15:07Z, 16:03Z and 18:12Z on
// 2026-12-08, sat passed over for hours after their briefs could run - the reason each line gave (a tree in use, a job running) had
// ended, but the pick's state never showed it - until the session found them at ~03:30Z and cleared them by hand. A line naming a
// held pool tree or its task waits on that tree (`builder_queue::remember::Waits`), and `make builder-next` lists the passes kept
// over [`STALE_SECS`] ([`stale`]).
//
// A FILE THAT DOES NOT PARSE KEEPS NOTHING ([`read`]): a pass only silences a nudge, so failing open costs one block naming the pick.
// GUARD_EDIT_OK: feature 470 T158 - adding an operation, a SCHED_OK's pass kept until its pick changes, outside pool-hold.json

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The record's file, in the git common directory.
pub const FILE: &str = "sched-pass.json";

// GUARD_EDIT_OK: feature 477 T240 - a SCHED_OK's pass lapses after a bound, and builder-next lists the ones over an hour
// GUARD_EDIT_OK: 477 T240 repair r415 - the two bounds cite PROCESS: GUESS, as check-process-idents asks; no behavior changes
// THE BOUND A PASS LAPSES AT (477 T240), in seconds since its `utc`: 4 hours, a GUESS knob - longer than a builder's usual task,
// so a pass on a job in flight is seldom named again before it ends, and a third of the ~12 hours 477 T193 sat passed over.
// PROCESS: GUESS
pub const LAPSE_SECS: u64 = 4 * 3600;

// The age past which `make builder-next` lists a standing pass (477 T240, the task's own hour; a GUESS knob).
// PROCESS: GUESS
pub const STALE_SECS: u64 = 3600;

// A pick a `SCHED_OK` passed over, as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    // As a reader names it: `468 T108`, or a lane repair's id, `r224`.
    pub name: String,
    // The `SCHED_OK` line's reason that named it.
    pub line: String,
    // When it was passed over.
    pub utc: String,
    // The pick's state then: the pass stands only while the pick reads the same.
    pub state: String,
}

impl Pass {
    // GUARD_EDIT_OK: feature 477 T240 - a pass said with the time it lapses at, its age read for the lapse and builder-next's list
    // How a reader of the passed-over list says it: with the time it lapses at ([`LAPSE_SECS`]) where its `utc` reads.
    #[must_use]
    pub fn said(&self) -> String {
        let until = self.at().map_or_else(
            || "until the pick changes".to_owned(),
            |at| {
                format!(
                    "until the pick changes or {}",
                    l7r_base::iso::utc(at + LAPSE_SECS)
                )
            },
        );
        format!(
            "set aside by a SCHED_OK at {} {until} (SCHED_OK: {}; make pool-hold CLEAR=1 TASKS=\"{}\" ends it)",
            self.utc, self.line, self.name
        )
    }

    // Its `utc` in epoch seconds; none where it does not read (every record writes one, `l7r_base::iso::utc`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    fn at(&self) -> Option<u64> {
        l7r_base::iso::parse(&self.utc).map(|t| t as u64)
    }

    // Its age at `now` (epoch seconds); none where its `utc` does not read.
    #[must_use]
    pub fn age(&self, now: u64) -> Option<u64> {
        self.at().map(|at| now.saturating_sub(at))
    }

    // LAPSED at `now` (477 T240): kept [`LAPSE_SECS`] or longer, so it stands no more though its pick reads the same - a set-aside
    // whose reason ended without changing the pick's state (a tree freed, a job ended) is named again at the bound. A `utc` that
    // does not read never lapses.
    #[must_use]
    pub fn lapsed(&self, now: u64) -> bool {
        self.age(now).is_some_and(|a| a >= LAPSE_SECS)
    }
}

// The epoch seconds now.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds"
)]
fn now() -> u64 {
    l7r_base::iso::now() as u64
}

// The passes kept at `now` [`STALE_SECS`] or longer, not yet lapsed: what `make builder-next` lists (477 T240), so a set-aside
// outliving its reason is seen before its bound.
#[must_use]
pub fn stale(passes: &[Pass], now: u64) -> Vec<&Pass> {
    passes
        .iter()
        .filter(|p| p.age(now).is_some_and(|a| a >= STALE_SECS) && !p.lapsed(now))
        .collect()
}

// The names of the passes lapsed at `now`, in the record's order.
#[must_use]
pub fn lapsed(passes: &[Pass], now: u64) -> Vec<String> {
    passes
        .iter()
        .filter(|p| p.lapsed(now))
        .map(|p| p.name.clone())
        .collect()
}

// The record's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// The passes kept under `common`; none where no file stands or it does not parse.
#[must_use]
pub fn read(common: &Path) -> Vec<Pass> {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    v["passes"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    Some(Pass {
                        name: t["name"].as_str()?.to_owned(),
                        line: t["line"].as_str().unwrap_or_default().to_owned(),
                        utc: t["utc"].as_str().unwrap_or_default().to_owned(),
                        state: t["state"].as_str()?.to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

// The pass over the pick named `name` that stands while it reads `state`, if any; a lapsed one stands no more (477 T240).
#[must_use]
pub fn standing<'a>(passes: &'a [Pass], name: &str, state: &str) -> Option<&'a Pass> {
    let now = now();
    passes
        .iter()
        .find(|p| p.name == name && p.state == state && !p.lapsed(now))
}

// The record written whole through a scratch file and a rename (a Stop reading it never meets a torn file); removed where none
// stands.
fn write(common: &Path, passes: &[Pass]) -> Result<(), String> {
    let p = path(common);
    if passes.is_empty() {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("{}: {e}", p.display()))
            }
            _ => Ok(()),
        };
    }
    let all: Vec<Value> = passes
        .iter()
        .map(|x| json!({"name": x.name, "line": x.line, "utc": x.utc, "state": x.state}))
        .collect();
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    std::fs::write(&scratch, json!({ "passes": all }).to_string() + "\n")
        .and_then(|()| std::fs::rename(&scratch, &p))
        .map_err(|e| format!("{}: {e}", p.display()))
}

// `picks`, each a name and its state, passed over by the `SCHED_OK` line `line` at `utc`, beside the passes kept; a name kept
// already takes the new line and state. The tests' alone (490 T66): no live path records a pass now (the module's doc); the gate's
// tests of the passes' readers write theirs with it, so it stays public.
// GUARD_EDIT_OK: feature 490 T66 - the pass writer kept for the tests of its readers, no live caller
//
// # Errors
// The record's path and the write's error, where it cannot be written.
pub fn record(
    common: &Path,
    picks: &[(String, String)],
    line: &str,
    utc: &str,
) -> Result<(), String> {
    let mut kept = read(common);
    kept.retain(|p| !picks.iter().any(|(n, _)| *n == p.name));
    // 477 T240: a pick named twice is kept once, at its last state
    let last = picks
        .iter()
        .enumerate()
        .filter(|(i, (n, _))| !picks[i + 1..].iter().any(|(m, _)| m == n))
        .map(|(_, p)| p);
    kept.extend(last.map(|(n, state)| Pass {
        name: n.clone(),
        line: line.to_owned(),
        utc: utc.to_owned(),
        state: state.clone(),
    }));
    write(common, &kept)
}

// `names` ended, every pass where `names` is empty; the names ended, in the record's order. A write that fails ends none.
#[must_use]
pub fn clear(common: &Path, names: &[String]) -> Vec<String> {
    let (gone, kept): (Vec<Pass>, Vec<Pass>) = read(common)
        .into_iter()
        .partition(|p| names.is_empty() || names.contains(&p.name));
    if gone.is_empty() || write(common, &kept).is_err() {
        return Vec::new();
    }
    gone.into_iter().map(|p| p.name).collect()
}

#[cfg(test)]
mod tests;
