//! WHETHER ONE AGENT STILL RUNS, READ FROM THE TRANSCRIPT'S END (477 T288): finished-run-hooks asks it of a builder whose run is live
//! at a Stop, and [`read_in_order`] read the session's whole transcript for each - the coordinator's 765 MB one took that Stop
//! 1.5 to 22 s (2026-12-09). An id's state is its LAST event, so the transcript is read from its end, a line parsed only where it
//! names an id asked, until each id asked has its last word: the agent and the dispatchers [`super::alive`] may follow, its meta's
//! `parentAgentId` up to [`HOPS`]. An id the transcript never names is read to its start, as before.
//!
//! AN ID'S LAST WORD IS ITS LATEST BY ITS RECORD'S OWN TIME (477 T299): the harness writes a queued notice's dequeue and its
//! mid-turn delivery when it delivers it, after a resume that came since the notice was enqueued - on 2026-12-09 a spec-cycle agent
//! resumed at 13:51:18.813 read as finished by its "finished" of 13:50:53.452, delivered at 13:51:21 (an `attachment` stamped with
//! the enqueue's time, beside a `queue-operation` `remove`), and finished-run-hooks refused the coordinator's Stop five times over the
//! `make wait-reply` runs the running agent started. A queue's bookkeeping (any operation but `enqueue`) is read as no line, and a word
//! whose record is older than the one kept for its id is stale; a record with no time is read in file order, as before.
// GUARD_EDIT_OK: 477 T288 - still_running's reading from the transcript's end, no decision changed
// GUARD_EDIT_OK: 477 T299 - a notice delivered after a resume ends nothing the resume started

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use serde_json::Value;

use super::{alive, builders, events, subagents, Said, BLOB, HOPS, TEXT_BLOCK, TURN_END};

/// A queue's operation line opens so (the coordinator's transcript, 2026-12-09: 17,103 `enqueue`, 11,809 `remove`, 5,214 `dequeue`,
/// 23 `popAll`, every one of 34,149 opening the line).
const QUEUED: &[u8] = br#"{"type":"queue-operation","operation":""#;

/// A line no reading reads: a request blob (451 T65), or a queue's bookkeeping - each written when a queued notice is delivered, never
/// when it was said (477 T299).
fn unread(raw: &[u8]) -> bool {
    raw.starts_with(BLOB)
        || raw
            .strip_prefix(QUEUED)
            .is_some_and(|op| !op.starts_with(b"enqueue\""))
}

/// The record's own time, its top-level `timestamp` (an ISO-8601 UTC string, ordered as text), or None for a line with none.
fn stamp(line: &str) -> Option<String> {
    serde_json::from_str::<Value>(line)
        .ok()?
        .get("timestamp")?
        .as_str()
        .map(str::to_owned)
}

/// Whether a word of time `at` is older than the word of time `kept`: stale where both have one (477 T299).
fn older(at: Option<&str>, kept: Option<&str>) -> bool {
    at.zip(kept).is_some_and(|(at, kept)| at < kept)
}

/// A transcript read in order (451 T65): each id's last word, launched (or resumed) or interim, an id a final notice or a stop ended
/// dropped. `me` is the agent whose own transcript it is, its every line naming it; `woken`, whether an end of its own work came after
/// its last turn's end (read for an agent's own transcript alone); `at`, the time of each id's word kept (477 T299).
#[derive(Default)]
pub(super) struct Read {
    pub(super) ids: HashMap<String, Said>,
    pub(super) woken: bool,
    at: HashMap<String, String>,
}

/// [`Read`] of the transcript at `path`, a line at a time from its start; a word older than its id's kept one is passed (477 T299).
pub(super) fn read_in_order(path: &Path, me: &str) -> std::io::Result<Read> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut read = Read::default();
    let mut raw = Vec::new();
    while reader.read_until(b'\n', &mut raw)? > 0 {
        if !unread(&raw) {
            let line = String::from_utf8_lossy(&raw);
            if !me.is_empty()
                && TURN_END.is_match(&line).unwrap_or(false)
                && TEXT_BLOCK.is_match(&line).unwrap_or(false)
            {
                read.woken = false;
            }
            let said = events(&line);
            let at = if said.is_empty() { None } else { stamp(&line) };
            for (_, said, id) in said {
                if id == me || older(at.as_deref(), read.at.get(id).map(String::as_str)) {
                    continue;
                }
                if let Some(at) = &at {
                    read.at.insert(id.to_owned(), at.clone());
                }
                if said == Said::Ended {
                    read.ids.remove(id);
                    read.woken = true;
                } else {
                    read.ids.insert(id.to_owned(), said);
                }
            }
        }
        raw.clear();
    }
    Ok(read)
}

/// [`super::still_running`]'s answer and the bytes of the session's transcript read for it.
pub(super) fn still_running(path: &Path, id: &str) -> std::io::Result<(bool, u64)> {
    let dir = subagents(path);
    let mut asked = vec![id.to_owned()];
    while asked.len() <= HOPS {
        match asked
            .last()
            .and_then(|last| builders::parent_of(&dir, last))
        {
            Some(parent) if !asked.contains(&parent) => asked.push(parent),
            _ => break,
        }
    }
    let (read, bytes) = last_words(path, &asked)?;
    Ok((alive(&read, &dir, id, &mut HashMap::new(), HOPS)?, bytes))
}

/// The transcript's reading for `ids` alone: each one's last word kept as [`read_in_order`] keeps it (launched or interim; an end
/// drops it), read from the end until every id has one. A notice can be written after a later word (477 T299), so an id's notice is
/// read back to the id's word before it: a later one there is kept in its place, and a launch, never written late, ends the read.
fn last_words(path: &Path, ids: &[String]) -> std::io::Result<(Read, u64)> {
    let mut open: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .filter(|i| !i.is_empty())
        .collect();
    let mut kept: HashMap<String, (Said, Option<String>)> = HashMap::new();
    if open.is_empty() {
        return Ok((Read::default(), 0));
    }
    let bytes = crate::transcript::backward::lines(path, &mut |raw| {
        if unread(raw) {
            return false;
        }
        let named: Vec<&str> = open
            .iter()
            .copied()
            .filter(|id| memchr::memmem::find(raw, id.as_bytes()).is_some())
            .collect();
        if named.is_empty() {
            return false;
        }
        let line = String::from_utf8_lossy(raw);
        let said = events(&line);
        let at = if said.is_empty() { None } else { stamp(&line) };
        for id in named {
            let Some((_, last, _)) = said.iter().rev().find(|(_, _, e)| *e == id) else {
                continue;
            };
            let done = match kept.get(id) {
                // the id's first word from the end: a launch, or a word with no time, is its last
                None => *last == Said::Launched || at.is_none(),
                // written before the kept word yet said after it: the kept one was delivered late
                Some((_, Some(k))) if at.as_deref().is_some_and(|at| at > k.as_str()) => {
                    *last == Said::Launched
                }
                Some(_) => {
                    open.retain(|o| *o != id);
                    continue;
                }
            };
            kept.insert(id.to_owned(), (*last, at.clone()));
            if done {
                open.retain(|o| *o != id);
            }
        }
        open.is_empty()
    })?;
    let mut read = Read::default();
    read.ids.extend(
        kept.into_iter()
            .filter(|(_, (said, _))| *said != Said::Ended)
            .map(|(id, (said, _))| (id, said)),
    );
    Ok((read, bytes))
}
