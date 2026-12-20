// A BUILDER'S FINAL MESSAGE IS ITS END (494 T90): each builder the runner started - a run-list builder, a batch's fix-up builder, the
// correctness tier's repair builder - that still lives though its transcript ends in its final message is ended by
// `super::reap::Sweep::end` (TERM, KILL a minute on) once that message has stood [`FINAL_S`], its `reap` move's `why` [`FINAL`],
// whatever its process still waits on; its end is then read as any end is. `claude -p` writes its output file only as it exits, so
// the transcript (`l7r_lane::lane_wake::silent`'s place for it) is the one record of a turn that closed under a live process.
//
// ITS FINAL MESSAGE ([`last_word`]): the last line of a turn in its session's transcript is the assistant's, its turn closed
// (`end_turn`), and says `STATE:` at a line's start, as `builder-report-format.md` has it - or says anything, where that session's
// handoff (`l7r-handoffs/*<session id>.md`, the context cap's exit) is on file. A hook that sends the builder back to work writes a
// `user` line after it, so it is no longer the last. A builder with a hand-in under it ([`handing_in`]) is left until that ends.
//
// WHY: on 2026-12-19 494 T83's builder said its last word at 14:11:29Z and its end was read at 14:26:53Z, and lane-611's fix-up
// r644's at 14:50:55Z, its process gone at 15:06:48Z: the host's `memwatch wait` Stop hook (the user's own, not edited here) holds
// a `claude -p` open where a turn ends with background work in flight, and the runner gave each `super::reap::REAP_S` (900 s) or
// the silent bound (600 s). Of 555 builder sessions since 2026-12-15, 527 ended on a STATE message: 520 were gone within 6 s, 7 were
// held 783 to 1,128 s.

use std::path::{Path, PathBuf};

use l7r_lane::lane_wake::agent::{self, LOG, PID};
use l7r_lane::lane_wake::silent::builders;
use serde_json::Value;

use super::builder::{descendants, handing_in, tier, FIELD};
use super::reap::{written, Sweep, REAP};
use crate::{log, moves};

// Why a builder whose final message stands is reaped, its `reap` move's `why`.
pub const FINAL: &str = "its final message stands";
// The words a run-list builder's end line adds where the runner ended it so (`super::run::ended`).
pub const ENDED_FINAL: &str = "its process outlived its final message and the runner ended it";
// GUESS knob (`LANE_FINAL_REAP_S`): the seconds a builder's final message stands before its process is ended. Half a minute is three
// times the longest a Stop hook took to send one back to work (10.1 s, of 15 in 555 sessions since 2026-12-15) and leaves the rest of
// the minute to the runner's poll.
// PROCESS: GUESS
pub const FINAL_S: f64 = 30.0;
// The knob's variable.
pub const KNOB: &str = "LANE_FINAL_REAP_S";
// GUESS knob: the bytes read of a transcript's end - what `claude -p` writes after a closed turn is a few short lines, a hook's
// output among them.
// PROCESS: GUESS
const TAIL: u64 = 256 * 1024;

// A live builder of the runner's: its process, its tree, its output file, when it was dispatched, and the field and value its `reap`
// moves are keyed by.
struct Live {
    pid: u32,
    tree: String,
    out: String,
    started: f64,
    key: (&'static str, String),
}

// The builders the runner started under `common` that live in `proc`, the lane's log read as `lines`.
fn live(common: &Path, lines: &[Value], proc: &Path) -> Vec<Live> {
    let formed = l7r_lane::lane_log::batches(lines);
    let own = builders(lines, &formed)
        .into_iter()
        .filter(|b| agent::lives(proc, u64::from(b.pid), &b.marker))
        .map(|b| Live {
            pid: b.pid,
            key: b
                .batch
                .map_or_else(|| (LOG, b.agent_log.clone()), |id| ("batch", id)),
            tree: b.tree,
            out: b.agent_log,
            started: b.started,
        });
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let repairs = tier::at_work(common, proc).into_iter().filter_map(|l| {
        Some(Live {
            pid: u32::try_from(l[PID].as_u64()?).ok()?,
            tree: text(&l[FIELD]),
            out: text(&l[LOG]),
            started: l7r_base::iso::parse(&text(&l["utc"])).unwrap_or(0.0),
            key: ("repair", text(&l["repair"])),
        })
    });
    own.chain(repairs).collect()
}

// THE REAP (the module's doc) of the lane under `common` at `now` (`proc` the `/proc` read, `home` where the transcripts are,
// `grace` the seconds a final message stands): the move lines written, one a signal sent.
#[must_use]
pub fn reap(common: &Path, now: &str, proc: &Path, home: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = l7r_base::iso::parse(now) else {
        return Vec::new();
    };
    let lines = log::read(common);
    let reaped: Vec<&Value> = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == REAP)
        .collect();
    let sweep = Sweep {
        common,
        now,
        clock,
        proc,
        grace,
        reaped: &reaped,
    };
    let mut made = Vec::new();
    for b in live(common, &lines, proc) {
        // its launch by its prompt file, written as it started: its dispatch line's time is its sweep's start, before the builder
        // ahead of it in the tree may have said its own last word
        let fed = super::prompt_of(Path::new(&b.out));
        let since = written(&fed.to_string_lossy()).map_or(b.started, |t| t.max(b.started));
        let Some(said) = last_word(common, home, &b.tree, since) else {
            continue;
        };
        if handing_in(proc, &descendants(proc, b.pid)) {
            continue;
        }
        made.extend(sweep.end(b.pid, (said, FINAL), &b.out, (b.key.0, &b.key.1)));
    }
    made
}

// When the builder launched into `tree` at `since` said its final message (the module's doc), epoch seconds; none while it works.
#[must_use]
pub fn last_word(common: &Path, home: &Path, tree: &str, since: f64) -> Option<f64> {
    let file = session(home, tree)?;
    let text = tail(&file)?;
    // the last line of a turn: the hooks' and the harness's own lines after it are no turn
    let last = text
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|l| (l["type"] == "assistant" || l["type"] == "user") && l["isSidechain"] != true)?;
    if last["type"] != "assistant" || last["message"]["stop_reason"] != "end_turn" {
        return None;
    }
    let at = l7r_base::iso::parse(last["timestamp"].as_str()?)?;
    (at >= since && (states(&last) || handoff_of(common, &file).is_some())).then_some(at)
}

// Whether the assistant's line `l` says `STATE:` at a line's start, emphasis or not.
fn states(l: &Value) -> bool {
    let blocks = l["message"]["content"].as_array().into_iter().flatten();
    blocks
        .filter_map(|b| b["text"].as_str())
        .flat_map(str::lines)
        .any(|t| {
            t.trim_start_matches(['*', '#', '`', ' '])
                .starts_with("STATE:")
        })
}

// The handoff the session of transcript `file` (its id the file's stem) left under `common`.
pub(super) fn handoff_of(common: &Path, file: &Path) -> Option<PathBuf> {
    let id = file.file_stem().unwrap_or_default().to_string_lossy();
    let dir = std::fs::read_dir(common.join("l7r-handoffs"));
    let mut left = dir.into_iter().flatten().flatten().map(|e| e.path());
    let own = format!("{id}.md");
    left.find(|p| p.to_string_lossy().ends_with(&own))
}

// The transcript of the session last written in `tree` under `home` (its sub-agents' files stand a directory down).
pub(super) fn session(home: &Path, tree: &str) -> Option<PathBuf> {
    let dir = home
        .join(".claude/projects")
        .join(tree.replace(['/', '.'], "-"));
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .max()
        .map(|(_, p)| p)
}

// The last [`TAIL`] bytes of `file`, its first line perhaps cut; none where it cannot be read or its last line is half written.
fn tail(file: &Path) -> Option<String> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let mut f = std::fs::File::open(file).ok()?;
    let from = f.metadata().ok()?.len().saturating_sub(TAIL);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    bytes
        .ends_with(b"\n")
        .then(|| String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests;
