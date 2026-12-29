// Each id's last word in a transcript, by which an agent or a background task is read as running or ended. Finished-run-hooks and
// the pool-idle guard ask it at a Stop.
//
// The reading of a session's transcript is kept (`transcript::grown`) and folded over only the bytes appended since, because a
// transcript can reach hundreds of megabytes and reading it whole took seconds at each Stop. The first reading folds it whole,
// once. A line is parsed only where it can say a word.
//
// An id's last word is its latest by its record's own time and not by its place in the file. The harness writes a queued notice
// when it delivers it, which can be after a resume that came since the notice was queued, and in file order that stale "finished"
// would end the resumed agent. So a word whose record is older than the one kept for its id is stale, and a queue's bookkeeping
// (any operation but `enqueue`) is not read at all. A record with no time is read in file order.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::sync::LazyLock;

use serde_json::Value;

use super::{alive, events, subagents, Said, BLOB, HOPS, TEXT_BLOCK, TURN_END};
use karo_base::transcript::grown::{self, Kept};

// How the line of a queue's operation opens. Every such line seen in a long session's transcript opened so.
const QUEUED: &[u8] = br#"{"type":"queue-operation","operation":""#;

// Whether a line is passed over by every reading: a request blob, or a queue's bookkeeping, which is written when a queued notice
// is delivered and not when it was said.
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

// Whether a word of time `at` is older than the word of time `kept`, and so stale. False where either has no time.
fn older(at: Option<&str>, kept: Option<&str>) -> bool {
    at.zip(kept).is_some_and(|(at, kept)| at < kept)
}

// What a transcript says, read in order. `ids` holds each id's last word, launched (or resumed) or interim; an id that ended, by
// a final notice, a stop or a foreground agent's result, is dropped. `woken` says whether an end of its own work came after its
// last turn's end, and is read for an agent's own transcript alone. `at` holds the time of each id's kept word.
#[derive(Clone, Default)]
pub(super) struct Read {
    pub(super) ids: HashMap<String, Said>,
    pub(super) woken: bool,
    at: HashMap<String, String>,
}

// Every line that says a word of an id - a launch, a notice or a stop - holds one of these, by the patterns of [`events`]. Each
// is searched for with a finder built once. A line that holds none is passed unparsed where no turn's end is asked for.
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
    // Folds one line in, in the transcript's order. `me` is the agent whose own transcript it is, since every line there names
    // it, and is empty for a session's. A word older than its id's kept one is passed over.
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

// How the reading of a session's transcript is kept: a line for each id, `<id> <L|I|-> <time|->`, with its word (launched,
// interim, or none for an end) and the time of that word. `woken` is not kept, since it is read for an agent's own transcript
// alone.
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
// PROCESS: SESSION_SET_DOWN_CHECKED.running_read_in_order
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

// The version of the kept reading. It must change with [`Read::line`] or the form of the kept lines, so that every file kept
// before is read as foreign.
const VERSION: &str = "last-words-1";

// Asks `answer` of the session transcript's reading, kept by the transcript's growth (`transcript::grown`), and gives the bytes
// folded for it beside the answer.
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

// The answer of [`super::still_running`], and the bytes of the session's transcript folded for it, which are only those appended
// since the last reading.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.starter_waits`
pub(super) fn still_running(path: &Path, id: &str) -> std::io::Result<(bool, u64)> {
    let dir = subagents(path);
    let (is, bytes) = kept_read(path, |read| {
        alive(read, &dir, id, &mut HashMap::new(), HOPS)
    })?;
    Ok((is?, bytes))
}
