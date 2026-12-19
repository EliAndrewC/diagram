// WHETHER ONE AGENT STILL RUNS, KEPT BY THE TRANSCRIPT'S GROWTH (477 T373): finished-run-hooks and the pool-idle Stop ask it of an
// agent or a background task at a Stop. [`read_in_order`] read the session's whole transcript for each - the coordinator's 765 MB
// one took that Stop 1.5 to 22 s (2026-12-09) - and 477 T288's reading from its end still read back to each asked id's last word
// every Stop (223M of a 1.93G-instruction pool-idle Stop, callgrind 2026-12-10). The in-order reading's facts - each id's last word
// and its time - are now kept (`transcript::grown`) and folded over only the bytes appended since, a line parsed only where it can
// say a word. The first reading of a session's transcript folds it whole, once.
//
// AN ID'S LAST WORD IS ITS LATEST BY ITS RECORD'S OWN TIME (477 T299): the harness writes a queued notice's dequeue and its
// mid-turn delivery when it delivers it, after a resume that came since the notice was enqueued - on 2026-12-09 a spec-cycle agent
// resumed at 13:51:18.813 read as finished by its "finished" of 13:50:53.452, delivered at 13:51:21 (an `attachment` stamped with
// the enqueue's time, beside a `queue-operation` `remove`), and finished-run-hooks refused the coordinator's Stop five times over the
// `make wait-reply` runs the running agent started. A queue's bookkeeping (any operation but `enqueue`) is read as no line, and a word
// whose record is older than the one kept for its id is stale; a record with no time is read in file order, as before.
// GUARD_EDIT_OK: 477 T288 - still_running's reading from the transcript's end, no decision changed
// GUARD_EDIT_OK: 477 T299 - a notice delivered after a resume ends nothing the resume started

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use serde_json::Value;

use super::{alive, events, subagents, Said, BLOB, HOPS, TEXT_BLOCK, TURN_END};
use l7r_base::transcript::grown::{self, Kept}; // GUARD_EDIT_OK: 477 T373 - the kept fold

// A queue's operation line opens so (the coordinator's transcript, 2026-12-09: 17,103 `enqueue`, 11,809 `remove`, 5,214 `dequeue`,
// 23 `popAll`, every one of 34,149 opening the line).
const QUEUED: &[u8] = br#"{"type":"queue-operation","operation":""#;

// A line no reading reads: a request blob (451 T65), or a queue's bookkeeping - each written when a queued notice is delivered, never
// when it was said (477 T299).
fn unread(raw: &[u8]) -> bool {
    raw.starts_with(BLOB)
        || raw
            .strip_prefix(QUEUED)
            .is_some_and(|op| !op.starts_with(b"enqueue\""))
}

// The record's own time, its top-level `timestamp` (an ISO-8601 UTC string, ordered as text), or None for a line with none.
fn stamp(line: &str) -> Option<String> {
    serde_json::from_str::<Value>(line)
        .ok()?
        .get("timestamp")?
        .as_str()
        .map(str::to_owned)
}

// Whether a word of time `at` is older than the word of time `kept`: stale where both have one (477 T299).
fn older(at: Option<&str>, kept: Option<&str>) -> bool {
    at.zip(kept).is_some_and(|(at, kept)| at < kept)
}

// A transcript read in order (451 T65): each id's last word, launched (or resumed) or interim, an id a final notice or a stop ended
// dropped. `me` is the agent whose own transcript it is, its every line naming it; `woken`, whether an end of its own work came after
// its last turn's end (read for an agent's own transcript alone); `at`, the time of each id's word kept (477 T299).
#[derive(Clone, Default)] // GUARD_EDIT_OK: 477 T373 - kept facts are cloned for an unended last line
pub(super) struct Read {
    pub(super) ids: HashMap<String, Said>,
    pub(super) woken: bool,
    at: HashMap<String, String>,
}

// What every word's match holds ([`events`]' patterns: a launch's quoted key, a notice's `<task-id>`, a `TaskStop`), each searched
// with a finder built once: a line holding none says no word, and is passed unparsed where its turn's end is not asked (477 T373).
static NAMES: LazyLock<[memchr::memmem::Finder<'static>; 6]> = LazyLock::new(|| {
    [
        &br#""backgroundTaskId""#[..],
        br#""agentId""#,
        br#""resumedAgentId""#,
        br#""taskId""#,
        b"<task-id>",
        b"TaskStop",
    ]
    .map(grown::finder)
});

impl Read {
    // One line folded in, in the transcript's order; a word older than its id's kept one is passed (477 T299).
    // GUARD_EDIT_OK: 477 T373 - read_in_order's step, the session transcript's kept fold the same one
    fn line(&mut self, raw: &[u8], me: &str) {
        if unread(raw) || (me.is_empty() && NAMES.iter().all(|n| n.find(raw).is_none())) {
            return;
        }
        let line = String::from_utf8_lossy(raw);
        if !me.is_empty()
            && TURN_END.is_match(&line).unwrap_or(false)
            && TEXT_BLOCK.is_match(&line).unwrap_or(false)
        {
            self.woken = false;
        }
        let said = events(&line);
        let at = if said.is_empty() { None } else { stamp(&line) };
        for (_, said, id) in said {
            if id == me || older(at.as_deref(), self.at.get(id).map(String::as_str)) {
                continue;
            }
            if let Some(at) = &at {
                self.at.insert(id.to_owned(), at.clone());
            }
            if said == Said::Ended {
                self.ids.remove(id);
                self.woken = true;
            } else {
                self.ids.insert(id.to_owned(), said);
            }
        }
    }
}

// The session transcript's reading kept (477 T373): a line an id, `<id> <L|I|-> <time|->` - its word launched, interim or none
// (an end), and the time of its word kept. `woken` is its own transcript's alone, never kept.
// GUARD_EDIT_OK: 477 T373 - a slow guard: the in-order reading's facts kept by the transcript's growth
impl Kept for Read {
    fn save(&self, out: &mut String) {
        use std::fmt::Write as _;
        let mut ids: Vec<&String> = self.ids.keys().chain(self.at.keys()).collect();
        ids.sort_unstable();
        ids.dedup();
        for id in ids {
            let said = match self.ids.get(id) {
                Some(Said::Launched) => "L",
                Some(Said::Interim) => "I",
                _ => "-",
            };
            let at = self.at.get(id).map_or("-", String::as_str);
            let _ = writeln!(out, "{id} {said} {at}");
        }
    }

    fn load(lines: &[&str]) -> Option<Self> {
        let mut read = Self::default();
        for l in lines {
            let mut w = l.split(' ');
            let (id, said, at) = (w.next()?, w.next()?, w.next()?);
            match said {
                "L" => read.ids.insert(id.to_owned(), Said::Launched),
                "I" => read.ids.insert(id.to_owned(), Said::Interim),
                "-" => None,
                _ => return None,
            };
            if at != "-" {
                read.at.insert(id.to_owned(), at.to_owned());
            }
        }
        Some(read)
    }
}

// [`Read`] of the transcript at `path`, a line at a time from its start.
pub(super) fn read_in_order(path: &Path, me: &str) -> std::io::Result<Read> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut read = Read::default();
    let mut raw = Vec::new();
    while reader.read_until(b'\n', &mut raw)? > 0 {
        let end = raw.len() - usize::from(raw.ends_with(b"\n"));
        read.line(&raw[..end], me);
        raw.clear();
    }
    Ok(read)
}

// The kept reading's version: a change to [`Read::line`] or to its kept lines reads every kept file as foreign.
const VERSION: &str = "last-words-1";

// `answer` of the session transcript's [`read_in_order`] reading (`me` none), kept by the transcript's growth
// (`transcript::grown`, 477 T373), and the bytes folded for it.
pub(super) fn kept_read<R>(
    path: &Path,
    answer: impl FnOnce(&Read) -> R,
) -> std::io::Result<(R, u64)> {
    let kept = grown::kept_at(path, "last-words");
    grown::folded(
        path,
        kept.as_deref(),
        &grown::stamp(&[VERSION]),
        &mut |read: &mut Read, raw| read.line(raw, ""),
        answer,
    )
}

// [`super::still_running`]'s answer and the bytes of the session's transcript folded for it: the kept reading's (477 T373), which
// folds only the bytes appended since the last - where 477 T288 read back from the end to each asked id's last word every Stop.
// GUARD_EDIT_OK: 477 T373 - a slow guard: the reading from the end replaced by the in-order reading kept, its rule the same
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
pub(super) fn still_running(path: &Path, id: &str) -> std::io::Result<(bool, u64)> {
    let dir = subagents(path);
    let (is, bytes) = kept_read(path, |read| {
        alive(read, &dir, id, &mut HashMap::new(), HOPS)
    })?;
    Ok((is?, bytes))
}
