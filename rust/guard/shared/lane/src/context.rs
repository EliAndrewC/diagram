// A transcript's context, its last model call's usage - the caller's own last iteration of it, an advisor call's iteration and the
// one before it left out (451 T68) - read from its tail (feature 451 T12's reader, moved here by 451 T58 so the event log, which the
// gate's crates read, builds without the context-cap guard).

use std::fs::File;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

// How far back the transcript is read for its last model call: 16 MiB. A transcript row is one tool call's result at most, and the
// largest builder transcript of the window, 50 MB, was scanned whole in 0.07 s (research R2); a last call further back than this is
// no call the guard can see, and passes.
pub const TAIL_BYTES: u64 = 16 << 20;

// The context, in tokens, past which a builder's next tool call is refused: MEASURED, retuned by 472 T01 from 300,000 to 300,000 -
// per-call speed flat by context (10-12 ms an output token in every 50k band from 50k to 450k+, 5-6 s a call past 100k;
// `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-01/472-t01-close/results.md` (e)), agreeing with the 2026-11-25 decision (time a wash from 300k to
// 800k, tokens favoring the handoff; `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap/`). It was a GUESS (spec FR-006), set between the
// window's two figures, a 400k cap saving about 44 minutes and a 200k one about 95. The context-cap guard's (`context_cap_hooks::CONTEXT_CAP_TOKENS`), here since 451 T193 so the
// idle check tells a builder past it - which FR-006 resumes only by a fresh dispatch - from one a message wakes.
// PROCESS: BUILDER_CONTEXT_CAP.cap
// PROCESS: BUILDER_CONTEXT_CAP.idle_shared
pub const CAP_TOKENS: u64 = 300_000;

// The bytes read a step, backwards.
const CHUNK: u64 = 64 << 10;

// The brief of the builder whose own transcript is `own`: its first row carrying a `message` - the prompt it was dispatched with -
// its text; empty where it will not read (451 T237's reader, moved here from `context_cap_hooks/split.rs` by 470 T06: the
// confinement guard reads the brief's marker for the builder's task and tree). The first row with a `message`, within
// [`PREAMBLE_ROWS`], not the first row (468 T92): a headless session's transcript (`claude -p`, the lane runner's builder) opens with
// rows that carry none - its owner, its queue's operations (measured 2026-12-02: four such rows before the prompt in each sdk-cli
// transcript of the scratchpad's probes) - where a subagent's opens with its prompt. A row that will not parse ends the search.
#[must_use]
pub fn brief(own: &Path) -> String {
    let Ok(file) = File::open(own) else {
        return String::new();
    };
    let row = BufReader::new(file)
        .lines()
        .take(PREAMBLE_ROWS)
        .map_while(Result::ok)
        .map(|l| serde_json::from_str::<Value>(&l).unwrap_or(Value::Null))
        .find(|r| r.get("message").is_some() || !r.is_object())
        .unwrap_or(Value::Null);
    let content = &row["message"]["content"];
    content
        .as_str()
        .or_else(|| {
            content
                .as_array()
                .and_then(|bs| bs.iter().find_map(|b| b["text"].as_str()))
        })
        .unwrap_or_default()
        .to_owned()
}

// How many rows [`brief`] reads for the first that carries a `message`: four preamble rows measured, sixteen allowed (a GUESS).
const PREAMBLE_ROWS: usize = 16;

// THE HEADLESS BUILDER (468 T92): a session the lane's runner started, or a child session (`lane`: `lane_wake::agent::headless_by`
// on the hook's process, 500 T25) with no `agent_id` - a top-level `claude -p` - whose first prompt, the session's own transcript's [`brief`], holds the
// `BUILDER-BRIEF` marker: its session id and that transcript. None for the main session, a subagent, the runner's tier-cycle agent
// (no marker) and a payload missing either field. WHY: the guards that know a builder by `agent_id` (the context cap, its band and
// exit, the claims split, the confinement) let the runner's fix-up builder (468 T87) run unbounded.
#[must_use]
// PROCESS: BUILDER_CONTEXT_CAP.builders_only
pub fn headless(input: &Value, lane: bool) -> Option<(String, PathBuf)> {
    let text = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or_default();
    if !lane || !text("agent_id").is_empty() || text("session_id").is_empty() {
        return None;
    }
    let own = PathBuf::from(Some(text("transcript_path")).filter(|t| !t.is_empty())?);
    crate::builder_brief::parse(&brief(&own))?;
    Some((text("session_id").to_owned(), own))
}

// The builder behind a call and its own transcript: a subagent's `agent_id` and [`own_transcript`], else a [`headless`] builder's
// session id and the session's transcript; None where neither reads.
#[must_use]
pub fn builder_transcript(input: &Value, lane: bool) -> Option<(String, PathBuf)> {
    let text = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or_default();
    match text("agent_id") {
        "" => headless(input, lane),
        a => Some((a.to_owned(), own_transcript(text("transcript_path"), a)?)),
    }
}

// The subagent's own transcript, derived from the session's (D9; R2).
#[must_use]
pub fn own_transcript(session_transcript: &str, agent: &str) -> Option<PathBuf> {
    let stem = session_transcript.strip_suffix(".jsonl")?;
    Some(
        Path::new(stem)
            .join("subagents")
            .join(format!("agent-{agent}.jsonl")),
    )
}

// The context of a transcript's last model call: its last `assistant` row's [`usage_of`], read backwards in [`CHUNK`]s at most
// [`TAIL_BYTES`] deep; None where none is found.
#[must_use]
pub fn context(path: &Path) -> Option<u64> {
    let mut f = File::open(path).ok()?;
    let mut pos = f.metadata().ok()?.len();
    // the bytes from `pos` to the end of what is not yet scanned
    let mut buf: Vec<u8> = Vec::new();
    let mut read = 0;
    loop {
        // each line after a newline in `buf` is whole: scanned from the last back
        while let Some(i) = buf.iter().rposition(|&b| b == b'\n') {
            let line = buf.split_off(i + 1);
            buf.pop();
            if let Some(n) = usage_of(&line) {
                return Some(n);
            }
        }
        if pos == 0 {
            return usage_of(&buf);
        }
        if read >= TAIL_BYTES {
            return None;
        }
        let step = CHUNK.min(pos);
        pos -= step;
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut chunk = vec![0; usize::try_from(step).ok()?];
        f.read_exact(&mut chunk).ok()?;
        chunk.extend_from_slice(&buf);
        buf = chunk;
        read += step;
    }
}

// The context one transcript row reports: an `assistant` row's input, cache read and cache creation, None for any other row or a
// sum of zero. They are read from the row's last own iteration (`usage.iterations`' last of type `message`), else its top level:
// on a row carrying an advisor call the top level is the builder's own two iterations, before and after the call, summed - twice
// its context - and the advisor's iteration is in neither, so the top level refused 33 of the cap's 34 refusals since T12 at a
// context of 151k to 290k (451 T68, measured 2026-11-21 on the 581 advisor rows of the session's subagent transcripts and the guard
// log's past-cap rows). The call's cost, [`call_of`], stays the top level's: both own iterations are billed.
#[must_use]
// PROCESS: BUILDER_CONTEXT_CAP.own_iteration
pub fn usage_of(line: &[u8]) -> Option<u64> {
    let usage = message_of(line)?.get_mut("usage")?.take();
    let prompt = |u: &Value| -> u64 {
        [
            "input_tokens",
            "cache_read_input_tokens",
            "cache_creation_input_tokens",
        ]
        .iter()
        .map(|k| u.get(k).and_then(Value::as_u64).unwrap_or(0))
        .sum()
    };
    let own = usage
        .get("iterations")
        .and_then(Value::as_array)
        .and_then(|its| {
            its.iter()
                .rfind(|i| i.get("type").and_then(Value::as_str) == Some("message"))
        })
        .map(prompt)
        .filter(|&n| n > 0);
    let sum = own.unwrap_or_else(|| prompt(&usage));
    (sum > 0).then_some(sum)
}

// An `assistant` row's `message`, None for any other row or a row naming no `usage`.
fn message_of(line: &[u8]) -> Option<Value> {
    const NEEDLE: &[u8] = b"\"usage\"";
    if !line.windows(NEEDLE.len()).any(|w| w == NEEDLE) {
        return None;
    }
    let mut row: Value = serde_json::from_slice(line).ok()?;
    if row.get("type").and_then(Value::as_str) != Some("assistant") {
        return None;
    }
    Some(row.get_mut("message")?.take())
}

// One model call's usage as an `assistant` transcript row reports it at its top level - the event log's `tok` (feature 451 T07,
// plan D6), a call's cost; the row's parse is the one [`usage_of`], which [`context`] reads, shares (451 T68).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Call {
    // The row's `message.id`: one call's streamed reply is several rows of one id ("" where the row names none).
    pub id: String,
    pub input: u64,
    pub cached: u64,
    pub created: u64,
    pub out: u64,
}

// An `assistant` row's `message.usage`, None for any other row: a `user` row holding an Agent call's result carries that child's usage.
pub fn call_of(line: &[u8]) -> Option<Call> {
    let message = message_of(line)?;
    let usage = message.get("usage")?;
    let n = |k: &str| usage.get(k).and_then(Value::as_u64).unwrap_or(0);
    Some(Call {
        id: message
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        input: n("input_tokens"),
        cached: n("cache_read_input_tokens"),
        created: n("cache_creation_input_tokens"),
        out: n("output_tokens"),
    })
}

#[cfg(test)]
mod tests;
