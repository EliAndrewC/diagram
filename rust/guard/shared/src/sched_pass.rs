//! A `SCHED_OK` PASS, KEPT UNTIL ITS PICK CHANGES (470 T158, the tier review of lane-221's finding f284 on 470 T151): each pick a
//! Stop's `SCHED_OK` line names is kept here with the line and the pick's STATE - a task's handout command and its hand-ins, a lane
//! repair's command, ejected changes and its feature's open tooling fixes - and the scheduling policy passes it over while the pick
//! reads the same ([`standing`]); a changed pick ends it, as does `make pool-hold CLEAR=1` naming it.
//!
//! WHY KEPT: 468 T163 (the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it is costing us a
//! lot of extra turns and tokens") - a line satisfying one Stop alone named two unworkable picks at alternate Stops (463 T151's repair
//! r224 and 470 T115 from ~04:10Z), each a forced turn; and the GM's amendment to 470 T133 counts "a `SCHED_OK` pass naming why" as a
//! recorded decision. WHY ITS OWN FILE, `sched-pass.json` of the git common directory: 468 T163 kept it in `pool-hold.json`
//! (`crate::pool_hold`), so at 2026-12-05T23:33:41Z 468 T228 and 470 T136 read as "held for the GM's go" until the session lifted them
//! by hand (470 T151, which retired the memory whole). A pass is no hold and is never said as one.
//!
//! A FILE THAT DOES NOT PARSE KEEPS NOTHING ([`read`]): a pass only silences a nudge, so failing open costs one block naming the pick.
// GUARD_EDIT_OK: feature 470 T158 - adding an operation, a SCHED_OK's pass kept until its pick changes, outside pool-hold.json

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The record's file, in the git common directory.
pub const FILE: &str = "sched-pass.json";

/// A pick a `SCHED_OK` passed over, as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    /// As a reader names it: `468 T108`, or a lane repair's id, `r224`.
    pub name: String,
    /// The `SCHED_OK` line's reason that named it.
    pub line: String,
    /// When it was passed over.
    pub utc: String,
    /// The pick's state then: the pass stands only while the pick reads the same.
    pub state: String,
}

impl Pass {
    /// How a reader of the passed-over list says it.
    #[must_use]
    pub fn said(&self) -> String {
        format!(
            "set aside by a SCHED_OK at {} until the pick changes (SCHED_OK: {}; make pool-hold CLEAR=1 TASKS=\"{}\" ends it)",
            self.utc, self.line, self.name
        )
    }
}

/// The record's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

/// The passes kept under `common`; none where no file stands or it does not parse.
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

/// The pass over the pick named `name` that stands while it reads `state`, if any.
#[must_use]
pub fn standing<'a>(passes: &'a [Pass], name: &str, state: &str) -> Option<&'a Pass> {
    passes.iter().find(|p| p.name == name && p.state == state)
}

/// The record written whole through a scratch file and a rename (a Stop reading it never meets a torn file); removed where none
/// stands.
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

/// `picks`, each a name and its state, passed over by the `SCHED_OK` line `line` at `utc`, beside the passes kept; a name kept
/// already takes the new line and state.
///
/// # Errors
/// The record's path and the write's error, where it cannot be written.
pub fn record(
    common: &Path,
    picks: &[(String, String)],
    line: &str,
    utc: &str,
) -> Result<(), String> {
    let mut kept = read(common);
    kept.retain(|p| !picks.iter().any(|(n, _)| *n == p.name));
    kept.extend(picks.iter().map(|(n, state)| Pass {
        name: n.clone(),
        line: line.to_owned(),
        utc: utc.to_owned(),
        state: state.clone(),
    }));
    write(common, &kept)
}

/// `names` ended, every pass where `names` is empty; the names ended, in the record's order. A write that fails ends none.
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
