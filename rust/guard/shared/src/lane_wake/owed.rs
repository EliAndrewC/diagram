//! THE DISPATCH THE LANE OWES ITS COORDINATOR (feature 464 T66; FR-012 as amended 2026-11-29, "A review or fix-up check owed
//! reaches the session at once"): the lane's last open batch awaiting its tier review or its fix-up's check - its last `owed` line
//! carrying the review's bundle (`lane_log::REVIEW_FIELD`) - whose reply is not yet recorded in the findings log. Read by
//! `pool-idle-hooks`' lane rule, which holds the coordinator's Stop until the session has dispatched it. WHY: the batch's gate now
//! runs beside the review (the lane crate's `runner::run::snapshot::review`), so the review is the batch's critical path - 5 to 18
//! minutes a batch on lane-17 to lane-24 (observed 2026-11-29, T66) - and a turn that ends over it without the dispatch holds main.
//!
//! The reply is read the easier way (labeled): a `reviewed` line of the batch answers the review, a `fixed` or `voided` line under
//! the fix-up's commit its check - the lane crate's `tier_review::state` and `checked` as far as "is a reply recorded" goes, the
//! guard reaching no gate crate. The dispatch is read from the session's transcript - an `Agent` (or `Task`) call whose prompt names
//! the bundle's path, as the `owed` line's dispatch says it - or from the clone's event logs ([`logged`], 464 T85): an Agent call's
//! launch line whose `bundle` names it, at or after the `owed` line. WHY the second: a transcript holds only its own session's calls,
//! so a review dispatched before a resume, by another session, or by an agent the session dispatched (464 T84's tier-cycle agent)
//! read as not made and held the Stop until the reply was recorded; every session's and every agent's Agent call writes its line.

use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde_json::Value;

use super::dir;
use crate::lane_log::{lines_of, BatchState, REVIEW_FIELD}; // GUARD_EDIT_OK: feature 477 T257 - batches formed by the Stop's reading

/// The tier review's findings log, in the lane's directory (the reviews crate's `tier_review::FILE`).
pub const FINDINGS: &str = "findings.jsonl";

/// A dispatch owed: its batch, the bundle its prompt reads, and the lane's `owed` line that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub batch: String,
    pub bundle: String,
    pub line: String,
    /// The `owed` line's `utc` ("" where it has none): a dispatch before it is an earlier ask's (a second fix-up's bundle repeats).
    pub since: String,
}

/// The dispatch the lane under the git common directory `common` owes (the module's doc); none where its last open batch awaits no
/// review or check, or the reply is recorded.
#[must_use]
pub fn dispatch_owed(common: &Path) -> Option<Owed> {
    dispatch_owed_in(&super::Reading::new(common.to_path_buf()))
}

// GUARD_EDIT_OK: feature 470 T141 - the owed dispatch asked of the Stop's one reading of the lane
/// [`dispatch_owed`] asked of the reading `r` (470 T141: the Stop's one reading of the lane).
#[must_use]
/// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub fn dispatch_owed_in(r: &super::Reading) -> Option<Owed> {
    let common = r.common();
    // GUARD_EDIT_OK: feature 477 T257 - the batches as the Stop's reading formed them once
    let b = r.batches().iter().rev().find(|b| b.open())?;
    if b.state != BatchState::Reviewing {
        return None;
    }
    let last = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x[REVIEW_FIELD].is_string())?;
    // GUARD_EDIT_OK: feature 468 T78 - a line the lane's runner moved is dispatched: its own agent runs it (`super::agent`)
    if last[super::agent::MOVED] == true {
        return None;
    }
    let replied = replied(common, &b.id, last["fixup"].as_str());
    (!replied).then(|| Owed {
        batch: b.id.clone(),
        bundle: last[REVIEW_FIELD].as_str().unwrap_or_default().to_owned(),
        line: last["line"].as_str().unwrap_or_default().to_owned(),
        since: last["utc"].as_str().unwrap_or_default().to_owned(),
    })
}

/// Whether batch `batch`'s reply is recorded in the findings log of the lane under `common`: a `reviewed` line answers its review
/// (`fixup` none), a `fixed` or `voided` line under the fix-up's commit `fixup` its check (the module's doc: the easier reading).
#[must_use]
pub fn replied(common: &Path, batch: &str, fixup: Option<&str>) -> bool {
    let findings = lines_of(&dir(common).join(FINDINGS));
    let mut own = findings.iter().filter(|l| l["batch"] == batch);
    match fixup {
        Some(c) => {
            own.any(|l| l["commit"] == c && (l["event"] == "fixed" || l["event"] == "voided"))
        }
        None => own.any(|l| l["event"] == "reviewed"),
    }
}

/// Whether the transcript at `transcript` holds an `Agent` or `Task` call whose prompt names `bundle`, said at or after the owed
/// line's `since` (any time where it is ""); false where it cannot be read.
// GUARD_EDIT_OK: 477 T323 - fixing a slow guard read: the transcript read from its end to the owed line's time
#[must_use]
/// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub fn dispatched(transcript: &Path, bundle: &str, since: &str) -> bool {
    dispatched_read(transcript, bundle, since).0
}

/// [`dispatched`] and the bytes of the transcript read for it (477 T323): read from its END
/// (`transcript::backward::lines`), only a line naming `bundle` parsed, and stopped at the first assistant record said before
/// `since` - a dispatch before the owed line is an earlier ask's, as [`logged`] reads the event logs. WHY: the coordinator's 770 MB
/// transcript was read into memory whole at every Stop an owed line stood (`read_to_string`, 477 T300's probe, 2026-12-09).
pub(crate) fn dispatched_read(transcript: &Path, bundle: &str, since: &str) -> (bool, u64) {
    let mut found = false;
    let read = crate::transcript::backward::lines(transcript, &mut |raw| {
        let line = String::from_utf8_lossy(raw);
        if !since.is_empty() && crate::transcript::backward::said_before(&line, since) {
            return true;
        }
        found = line.contains(bundle)
            && serde_json::from_str::<Value>(&line).is_ok_and(|r| calls(&r, bundle));
        found
    });
    (found, read.unwrap_or(0))
}

/// Whether the record `r` is an assistant's with an `Agent` or `Task` call whose prompt names `bundle`.
fn calls(r: &Value, bundle: &str) -> bool {
    r["type"] == "assistant"
        && r.pointer("/message/content")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .any(|x| {
                x["type"] == "tool_use"
                    && (x["name"] == "Agent" || x["name"] == "Task")
                    && x["input"]["prompt"]
                        .as_str()
                        .is_some_and(|p| p.contains(bundle))
            })
}

/// How much of an event log is read at a time, from its end back: 256 KiB, an hour or more of the busiest log's lines (461's, 17 MB
/// over some four days, measured 2026-11-29 by its size and first and last stamps); a CONVENTION, the read stopping at the first
/// chunk older than the owed line.
pub(crate) const CHUNK: u64 = 256 * 1024;

/// Whether any event log (`*.jsonl`) in `events` holds an Agent call's launch line (`PostToolUse`: a call refused before launch
/// writes its `PreToolUse` alone) whose `bundle` names `bundle` - equal to it, or the end of its path - stamped at or after `since`
/// (any time where `since` is ""). A log last written before `since` is not opened; each other is read from its end back, a chunk at
/// a time, until its lines are older than `since`. False where nothing can be read.
#[must_use]
/// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub fn logged(events: &Path, bundle: &str, since: &str) -> bool {
    let Some(name) = Path::new(bundle)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
    else {
        return false;
    };
    let floor = crate::checks::arbiter::epoch(since);
    let Ok(entries) = std::fs::read_dir(events) else {
        return false;
    };
    entries
        .map_while(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .filter(|p| modified(p) + 1.0 >= floor)
        .any(|p| in_log(&p, &name, bundle, since) == Some(true))
}

/// A file's modification time in epoch seconds, 0 where it cannot be read.
fn modified(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

/// The stamp's second (`YYYY-MM-DDTHH:MM:SS`), which an event line's `t` and a lane line's `utc` share.
fn second(stamp: &str) -> &str {
    stamp.get(..19).unwrap_or(stamp)
}

/// [`logged`] over one log: its lines naming the bundle's file `name`, from its end back; None where it cannot be read.
fn in_log(path: &Path, name: &str, bundle: &str, since: &str) -> Option<bool> {
    let mut file = File::open(path).ok()?;
    let mut end = file.metadata().ok()?.len();
    let mut carry: Vec<u8> = Vec::new();
    while end > 0 {
        let start = end.saturating_sub(CHUNK);
        let mut buf = vec![0; usize::try_from(end - start).unwrap_or_default()];
        file.seek(SeekFrom::Start(start)).ok()?;
        file.read_exact(&mut buf).ok()?;
        buf.extend_from_slice(&carry);
        // the chunk's first line is cut short unless the chunk opens the file: it is carried to the next read back
        let cut = if start == 0 {
            0
        } else {
            buf.iter()
                .position(|&b| b == b'\n')
                .map_or(buf.len(), |i| i + 1)
        };
        carry = buf[..cut].to_vec();
        let text = String::from_utf8_lossy(&buf[cut..]);
        let mut older = false;
        for l in text.lines().filter(|l| !l.is_empty()) {
            let Ok(r) = serde_json::from_str::<Value>(l) else {
                continue;
            };
            let t = r["t"].as_str().unwrap_or_default();
            if !t.is_empty() && second(t) < second(since) {
                older = true;
                continue;
            }
            if l.contains(name)
                && r["ev"] == "PostToolUse"
                && r["tool"] == "Agent"
                && r["bundle"]
                    .as_str()
                    .is_some_and(|b| !b.is_empty() && bundle.ends_with(b))
            {
                return Some(true);
            }
        }
        if older {
            return Some(false);
        }
        end = start;
    }
    Some(false)
}

#[cfg(test)]
mod tests;
