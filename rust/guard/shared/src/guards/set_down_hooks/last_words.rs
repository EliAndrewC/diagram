//! WHETHER ONE AGENT STILL RUNS, READ FROM THE TRANSCRIPT'S END (477 T288): finished-run-hooks asks it of a builder whose run is live
//! at a Stop, and [`super::read_in_order`] read the session's whole transcript for each - the coordinator's 765 MB one took that Stop
//! 1.5 to 22 s (2026-12-09). An id's state is its LAST event, so the transcript is read from its end, a line parsed only where it
//! names an id asked, until each id asked has its last word: the agent and the dispatchers [`super::alive`] may follow, its meta's
//! `parentAgentId` up to [`HOPS`]. An id the transcript never names is read to its start, as before.
// GUARD_EDIT_OK: 477 T288 - still_running's reading from the transcript's end, no decision changed

use std::collections::HashMap;
use std::path::Path;

use super::{alive, builders, events, subagents, Read, Said, BLOB, HOPS};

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

/// The transcript's reading for `ids` alone: each one's last word kept as [`super::read_in_order`] keeps it (launched or interim; an
/// end drops it), read from the end until every id has one.
fn last_words(path: &Path, ids: &[String]) -> std::io::Result<(Read, u64)> {
    let mut open: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .filter(|i| !i.is_empty())
        .collect();
    let mut read = Read::default();
    if open.is_empty() {
        return Ok((read, 0));
    }
    let bytes = crate::transcript::backward::lines(path, &mut |raw| {
        if raw.starts_with(BLOB) {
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
        for id in named {
            if let Some((_, last, _)) = said.iter().rev().find(|(_, _, e)| *e == id) {
                if *last != Said::Ended {
                    read.ids.insert(id.to_owned(), *last);
                }
                open.retain(|o| *o != id);
            }
        }
        open.is_empty()
    })?;
    Ok((read, bytes))
}
