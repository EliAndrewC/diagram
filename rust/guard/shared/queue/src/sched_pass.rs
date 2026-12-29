// PROCESS: BUILDER_SCHEDULING_POLICY.pass_kept
// A `SCHED_OK` PASS, KEPT UNTIL ITS PICK CHANGES: a pass kept here holds the line and the pick's STATE - a task's handout command and
// its hand-ins, or a lane repair's command, ejected changes and its feature's open tooling fixes - and the scheduling policy passes its
// pick over while the pick reads the same ([`standing`]); a changed pick ends it, as does `make pool-hold CLEAR=1` naming it. No live
// path records a pass: one already kept is read until it ends or lapses, and [`record`] is the tests' writer.
//
// WHY KEPT: a line that passed a pick over once alone would have the same unworkable pick named again at the next asking, a turn of the
// session's each time. WHY ITS OWN FILE: a pass is no hold and must never be said as one, and in `pool-hold.json`
// (`karo_lane::pool_hold`) it would read as held until someone lifted it by hand.
//
// A PASS LAPSES AFTER A BOUND ([`LAPSE_SECS`]): the reason its line gives (a tree in use, a job running) can end without the pick's state
// showing it, and the pick would then be passed over for good. A line naming a held pool tree or its task waits on that tree
// (`builder_queue::remember::Waits`), and `make builder-next` lists the passes kept over [`STALE_SECS`] ([`stale`]).
//
// A FILE THAT DOES NOT PARSE KEEPS NOTHING ([`read`]): a pass only silences a nudge, so losing one costs a pick named once more.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The record's file, in the git common directory.
pub const FILE: &str = "sched-pass.json";

// How long a pass stands, in seconds since its `utc`: a guess, longer than a builder's usual task, so a pass on a job in flight is seldom
// named again before it ends.
// PROCESS: GUESS
pub const LAPSE_SECS: u64 = 4 * 3600;

// The age past which `make builder-next` lists a standing pass, in seconds: a guess.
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
    // How a reader of the passed-over list says it: with the time it lapses at ([`LAPSE_SECS`]) where its `utc` reads.
    #[must_use]
    pub fn said(&self) -> String {
        let until = self.at().map_or_else(
            || "until the pick changes".to_owned(),
            |at| {
                format!(
                    "until the pick changes or {}",
                    karo_os::iso::utc(at + LAPSE_SECS)
                )
            },
        );
        format!(
            "set aside by a SCHED_OK at {} {until} (SCHED_OK: {}; make pool-hold CLEAR=1 TASKS=\"{}\" ends it)",
            self.utc, self.line, self.name
        )
    }

    // Its `utc` in epoch seconds; none where it does not read (every record writes one, `karo_os::iso::utc`).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    fn at(&self) -> Option<u64> {
        karo_os::iso::parse(&self.utc).map(|t| t as u64)
    }

    // Its age at `now` (epoch seconds); none where its `utc` does not read.
    #[must_use]
    pub fn age(&self, now: u64) -> Option<u64> {
        self.at().map(|at| now.saturating_sub(at))
    }

    // Whether it has lapsed at `now`: kept [`LAPSE_SECS`] or longer, so it stands no more though its pick reads the same (the module's doc).
    // One whose `utc` does not read never lapses.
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
    karo_os::iso::now() as u64
}

// The passes kept at `now` [`STALE_SECS`] or longer, not yet lapsed: what `make builder-next` lists, so a set-aside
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

// The pass over the pick named `name` that stands while it reads `state`, if any; a lapsed one stands no more.
#[must_use]
pub fn standing<'a>(passes: &'a [Pass], name: &str, state: &str) -> Option<&'a Pass> {
    let now = now();
    passes
        .iter()
        .find(|p| p.name == name && p.state == state && !p.lapsed(now))
}

// The record written whole through a scratch file and a rename, so a reader never meets a torn file; removed where no pass stands.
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
// already takes the new line and state. Only tests call it, here and in the gate, whose tests of the passes' readers write theirs with
// it, so it stays public.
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
    // a pick named twice is kept once, at its last state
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
    let Ok(_lists) = karo_lane::pool_hold::lock::taken(common) else {
        return Vec::new();
    };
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
