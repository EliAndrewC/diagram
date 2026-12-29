// The dispatch the lane owes its coordinator: the lane's last open batch awaiting its tier review or its fix-up's check - its last
// `owed` line carrying the review's bundle (`lane_log::REVIEW_FIELD`) - whose reply is not yet recorded in the findings log. Read
// by the coordinator's watchdog, and by `pool-idle-hooks`' lane rule, which holds the coordinator's Stop until the session has
// dispatched it: the batch's gate runs beside the review (the `lane_snapshot` crate's `run::snapshot::review`), so the review is
// the batch's critical path, and a turn that ends without the dispatch holds main.
//
// Whether a reply is recorded is read simply: a `reviewed` line of the batch answers the review, a `fixed` or `voided` line under
// the fix-up's commit its check - the `reviews` crate's `tier_review::state` and `checked` as far as that question goes, the guard
// reaching no gate crate. The dispatch is read from the session's transcript - an `Agent` (or `Task`) call whose prompt names the
// bundle's path, as the `owed` line's dispatch says it - or from the clone's event logs ([`logged`]): an Agent call's launch line
// whose `bundle` names it, at or after the `owed` line. The logs are read too because a transcript holds only its own session's
// calls: a review dispatched before a resume, by another session, or by an agent the session dispatched would read as not made and
// hold the Stop until the reply was recorded, where every session's and every agent's Agent call writes its line.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde_json::Value;

use crate::lane_log::{lines_of, state_of, BatchState, REVIEW_FIELD};
use karo_text::names::lane_dir;

// The tier review's findings log, in the lane's directory (the reviews crate's `tier_review::FILE`).
pub const FINDINGS: &str = "findings.jsonl";

// A dispatch owed: its batch, the bundle its prompt reads, and the lane's `owed` line that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub batch: String,
    pub bundle: String,
    pub line: String,
    // The `owed` line's `utc` ("" where it has none): a dispatch before it is an earlier ask's (a second fix-up's bundle repeats).
    pub since: String,
}

// The dispatch the lane under the git common directory `common` owes (the file's opening); none where its last open batch awaits no
// review or check, the lane's runner dispatched its own agent for it, or the reply is recorded.
#[must_use]
pub fn dispatch_owed(common: &Path) -> Option<Owed> {
    dispatch_owed_in(&super::Reading::new(common.to_path_buf()))
}

// [`dispatch_owed`] asked of the reading `r`, the Stop's one reading of the lane.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
pub fn dispatch_owed_in(r: &super::Reading) -> Option<Owed> {
    let common = r.common();
    let b = r.batches().iter().rev().find(|b| b.open())?;
    if b.state != BatchState::Reviewing {
        return None;
    }
    let last = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x[REVIEW_FIELD].is_string())?;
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

// The batches of the lane's log that await a review or a check, each with its last `owed` line's fix-up and whether a runner took it:
// kept by the log's growth ([`karo_base::kept_file::folded`]), so a Stop reads the lines written since the last one alone.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct Awaiting(BTreeMap<String, (Option<String>, bool)>);

// The name [`Awaiting`] is kept under: a change to its shape or its reading bumps the number.
const AWAITING: &str = "awaiting-1";

impl Awaiting {
    // One line of the log read.
    fn read(&mut self, l: &Value) {
        let b = l["batch"].as_str().unwrap_or_default();
        if l["event"] == "owed" && l[REVIEW_FIELD].is_string() {
            let fixup = l["fixup"].as_str().map(str::to_owned);
            let taken = l[super::agent::MOVED] == true;
            self.0.insert(b.to_owned(), (fixup, taken));
        } else if self.0.contains_key(b) && moves_on(l) {
            self.0.remove(b);
        }
    }
}

// Whether the line `l` of a batch that awaits its review moves it on: another forming of the batch, or what [`state_of`] says does.
fn moves_on(l: &Value) -> bool {
    let owed = serde_json::json!({"event": "owed", REVIEW_FIELD: ""});
    l["event"] == "batch" || state_of(&[owed, l.clone()]) != BatchState::Reviewing
}

// Whether the lane under `common` may owe a dispatch: false only where [`dispatch_owed_in`] would answer none, and true where it must be
// asked. A dispatch owed is a batch awaiting its review whose last `owed` line no runner took and no reply answers. The awaiting ones
// are kept ([`Awaiting`]), and the findings log is read only for one no runner took: the Stop under a hold would otherwise parse the
// lane's whole log for this alone.
#[must_use]
pub fn may_owe(common: &Path) -> bool {
    let log = crate::lane_log::write::path(common);
    let awaiting: Awaiting =
        karo_base::kept_file::folded(&log, common, AWAITING, &["\"batch\""], Awaiting::read);
    let mut open = awaiting.0.iter().filter(|(_, (_, taken))| !taken);
    open.any(|(b, (fixup, _))| !replied(common, b, fixup.as_deref()))
}

// Whether batch `batch`'s reply is recorded in the findings log of the lane under `common`: a `reviewed` line answers its review
// (`fixup` none), a `fixed` or `voided` line under the fix-up's commit `fixup` its check.
#[must_use]
pub fn replied(common: &Path, batch: &str, fixup: Option<&str>) -> bool {
    let findings = lines_of(&lane_dir(common).join(FINDINGS));
    let mut own = findings.iter().filter(|l| l["batch"] == batch);
    match fixup {
        Some(c) => {
            own.any(|l| l["commit"] == c && (l["event"] == "fixed" || l["event"] == "voided"))
        }
        None => own.any(|l| l["event"] == "reviewed"),
    }
}

// Whether the transcript at `transcript` holds an `Agent` or `Task` call whose prompt names `bundle`, said at or after the owed
// line's `since` (any time where it is ""); false where it cannot be read.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
pub fn dispatched(transcript: &Path, bundle: &str, since: &str) -> bool {
    dispatched_read(transcript, bundle, since).0
}

// [`dispatched`] and the bytes of the transcript read for it: read from its end (`transcript::backward::lines`), only a line naming
// `bundle` parsed, and stopped at the first assistant record said before `since` - a dispatch before the owed line is an earlier
// ask's, as [`logged`] reads the event logs. From its end because a coordinator's transcript grows to hundreds of megabytes, too
// much to read whole at every Stop.
pub(crate) fn dispatched_read(transcript: &Path, bundle: &str, since: &str) -> (bool, u64) {
    let mut found = false;
    let read = karo_base::transcript::backward::lines(transcript, &mut |raw| {
        let line = String::from_utf8_lossy(raw);
        if !since.is_empty() && karo_base::transcript::backward::said_before(&line, since) {
            return true;
        }
        found = line.contains(bundle)
            && serde_json::from_str::<Value>(&line).is_ok_and(|r| calls(&r, bundle));
        found
    });
    (found, read.unwrap_or(0))
}

// Whether the record `r` is an assistant's with an `Agent` or `Task` call whose prompt names `bundle`.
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

// How much of an event log is read at a time, from its end back: 256 KiB, an hour or more of the busiest log's lines; a CONVENTION,
// the read stopping at the first chunk that holds a line older than the owed line.
pub(crate) const CHUNK: u64 = 256 * 1024;

// Whether any event log (`*.jsonl`) in `events` holds an Agent call's launch line (`PostToolUse`: a call refused before launch
// writes its `PreToolUse` alone) whose `bundle` names `bundle` - equal to it, or the end of its path - stamped at or after `since`
// (any time where `since` is ""). A log last written before `since` is not opened; each other is read from its end back, a chunk at
// a time, until its lines are older than `since`. False where nothing can be read.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`
pub fn logged(events: &Path, bundle: &str, since: &str) -> bool {
    let Some(name) = Path::new(bundle)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
    else {
        return false;
    };
    let floor = karo_os::iso::epoch(since);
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

// A file's modification time in epoch seconds, 0 where it cannot be read.
fn modified(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

// The stamp's second (`YYYY-MM-DDTHH:MM:SS`), which an event line's `t` and a lane line's `utc` share.
fn second(stamp: &str) -> &str {
    stamp.get(..19).unwrap_or(stamp)
}

// [`logged`] over one log: its lines naming the bundle's file `name`, from its end back; None where it cannot be read.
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
