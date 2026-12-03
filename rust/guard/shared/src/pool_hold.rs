//! THE POOL'S HOLD FOR THE GM'S GO (468 T130; the GM 2026-12-03 on the pool-idle Stop: "block only when a decision is new"): picks the
//! session holds, recorded once, which the scheduling policy passes over until the GM's go. WHY: at ~11:10Z on 2026-12-03 a hand-in
//! freed a tree and the pool-idle Stop blocked again for 468 T108, a round-two pick held for the GM's go that the session had passed
//! minutes before - every freed tree asked the same `POOL_IDLE_OK` line again, a whole turn of the coordinator's context each.
//!
//! THE HOLD IS A FILE, `pool-hold.json` of the git common directory beside the pool's registry: `{"tasks": [{"name": "468 T108",
//! "reason": ..., "utc": ...}]}`, one entry a task, each with the reason it was held for. `make pool-hold TASKS="<F> T<n> [T<n> ...] [<F> T<n> ...]"
//! REASON="<why>"` adds to it ([`set`]); `make pool-hold CLEAR=1 [TASKS=...]` lifts the named tasks, or every one ([`clear`]); a
//! builder's tree taken for a held task (`make builder-brief`, the GM's go acted on) lifts that task too. The policy's gather
//! (`builder_queue::policy::gather_passed`) passes a held task's queue entry or unlisted task over, said as `passed` with its reason;
//! a lane repair is never held (the lane's critical path, 461 T234).
//!
//! A FILE THAT DOES NOT PARSE HOLDS NOTHING ([`read`]): a hold only silences a nudge, so failing open costs one block naming the pick,
//! never work kept back unseen - the opposite of the lane's hold, whose damaged file holds (a runner started under a hand landing).
// GUARD_EDIT_OK: feature 468 T130 - adding an operation, the pool's hold for the GM's go (make pool-hold, the policy's skip)

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The hold's file, in the git common directory.
pub const FILE: &str = "pool-hold.json";

/// A task held, as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// As a reader names it: `468 T108`.
    pub name: String,
    /// Why, in the session's words.
    pub reason: String,
    /// When it was held.
    pub utc: String,
}

/// The hold's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

/// The tasks held under `common`; none where no file stands or it does not parse.
#[must_use]
pub fn read(common: &Path) -> Vec<Held> {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    v["tasks"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    Some(Held {
                        name: t["name"].as_str()?.to_owned(),
                        reason: t["reason"].as_str().unwrap_or_default().to_owned(),
                        utc: t["utc"].as_str().unwrap_or_default().to_owned(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The hold over the task named `name` (`468 T108`), if any.
#[must_use]
pub fn holding<'a>(held: &'a [Held], name: &str) -> Option<&'a Held> {
    held.iter().find(|h| h.name == name)
}

/// `TASKS="468 T108 T109 451 T3"` as names, `468 T108`: a feature's number (or its directory's name) and the tasks after it,
/// or a pair joined by a colon, `468:T108` (468 T135: a session's first two tries were `463:T032` and the pairs form);
/// an error naming the word for a task before any feature, or a word that is neither, with the forms read.
///
/// # Errors
/// The word for a task before any feature, or a word that is neither a feature nor a task.
pub fn parse(words: &str) -> Result<Vec<String>, String> {
    let mut feature: Option<String> = None;
    let mut out = Vec::new();
    for word in words
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
    {
        let parts: Vec<&str> = word.split(':').collect();
        if parts.iter().any(|p| p.is_empty()) {
            return Err(format!("{word} {FORMS}"));
        }
        for w in parts {
            let digits: String = w.chars().take_while(char::is_ascii_digit).collect();
            let rest = &w[digits.len()..];
            if !digits.is_empty() && (rest.is_empty() || rest.starts_with('-')) {
                feature = Some(digits);
            } else if is_task(w) {
                let f = feature.as_ref().ok_or_else(|| {
                    format!("{w} names no feature: give the feature's number before it, as TASKS=\"468 {w}\"")
                })?;
                out.push(format!("{f} {w}"));
            } else {
                return Err(format!(
                    "{w} is neither a feature's number nor a task id (T<n>): {FORMS}"
                ));
            }
        }
    }
    if out.is_empty() {
        return Err(
            "no task named: TASKS=\"<feature> T<n> [T<n> ...]\", or <feature>:T<n>".to_owned(),
        );
    }
    Ok(out)
}

/// The forms [`parse`] reads, said in its refusals.
const FORMS: &str =
    "give each feature's number before its tasks, TASKS=\"468 T108 T109 451 T3\", or each pair as 468:T108";

/// `T108`, `T12a`.
fn is_task(w: &str) -> bool {
    let Some(n) = w.strip_prefix('T') else {
        return false;
    };
    let digits = n.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && n[digits..].chars().all(|c| c.is_ascii_lowercase()) && n.len() - digits <= 1
}

fn write(common: &Path, held: &[Held]) -> Result<(), String> {
    let p = path(common);
    if held.is_empty() {
        return match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("{}: {e}", p.display()))
            }
            _ => Ok(()),
        };
    }
    let tasks: Vec<Value> = held
        .iter()
        .map(|h| json!({"name": h.name, "reason": h.reason, "utc": h.utc}))
        .collect();
    std::fs::write(&p, json!({ "tasks": tasks }).to_string() + "\n")
        .map_err(|e| format!("{}: {e}", p.display()))
}

/// `names` held for `reason` at `utc`, beside the tasks already held; a task held again takes the new reason.
///
/// # Errors
/// The hold file's path and the write's error, where it cannot be written.
pub fn set(common: &Path, names: &[String], reason: &str, utc: &str) -> Result<(), String> {
    let mut held = read(common);
    held.retain(|h| !names.contains(&h.name));
    held.extend(names.iter().map(|n| Held {
        name: n.clone(),
        reason: reason.to_owned(),
        utc: utc.to_owned(),
    }));
    write(common, &held)
}

/// `names` lifted from the hold, every task where `names` is empty; the tasks lifted, in the hold's order. A write that fails lifts
/// none (an error is the caller's to say, read back as nothing lifted).
#[must_use]
pub fn clear(common: &Path, names: &[String]) -> Vec<String> {
    let held = read(common);
    let (gone, kept): (Vec<Held>, Vec<Held>) = held
        .into_iter()
        .partition(|h| names.is_empty() || names.contains(&h.name));
    if gone.is_empty() || write(common, &kept).is_err() {
        return Vec::new();
    }
    gone.into_iter().map(|h| h.name).collect()
}

#[cfg(test)]
mod tests;
