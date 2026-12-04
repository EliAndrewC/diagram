//! THE COORDINATOR'S HANDOVER RECORD (feature 470 T59): the coordinating session's context grew past 400k-590k tokens, re-read on
//! every call (2026-12-02: cache reads 87-93% of its input-equivalent cost; the reviewer notes' fiftieth entry), so past the knob
//! `handover-at` (`crate::tiers::handover_at`, a GUESS of 200k) its Stop is held (`pool-idle-hooks`' handover rule) until `make
//! coordinator-handover` has written the state a fresh session needs, and the session is restarted from that file.
//!
//! Two files under `<git common dir>/l7r-handover/`, shared by the guard and the gate (the guard reaches no gate crate):
//! - `session.json`: the coordinating session's id, transcript and context at its last Stop, written by the Stop rule - only a
//!   hook's payload names the session's transcript, and the command that writes the handover is a `make` run, which has none;
//! - `log.jsonl`: a line a handover written (its time, session, context, the threshold and the file), which the Stop rule reads to
//!   pass once the session has handed over, and which the measurement of cost per closed task before and after cuts its windows at;
//! - `taken`: the handover file last handed to a fresh coordinator by its `SessionStart` after `/clear` (470 T87, [`take`]).
// GUARD_EDIT_OK: feature 470 T59 - a new operation, the coordinator handover record shared by its Stop rule and its make target

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The record's directory under the git common directory.
pub const DIR: &str = "l7r-handover";
const SESSION: &str = "session.json";
const LOG: &str = "log.jsonl";
/// The handover file last handed to a fresh session (470 T87).
const TAKEN: &str = "taken";

/// The coordinating session as its last Stop saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// Its session id.
    pub session: String,
    /// Its transcript's path.
    pub transcript: String,
    /// Its context in tokens at that Stop.
    pub tokens: u64,
    /// When, ISO UTC.
    pub utc: String,
}

/// The record's directory of the clone whose git common directory is `common`.
#[must_use]
pub fn dir(common: &Path) -> PathBuf {
    common.join(DIR)
}

/// Write `seen` as the coordinating session (the Stop rule, each coordinator Stop); a failure to write is no failure of the Stop.
pub fn note(common: &Path, seen: &Seen) {
    let body = json!({
        "session": seen.session,
        "transcript": seen.transcript,
        "tokens": seen.tokens,
        "utc": seen.utc,
    });
    let _ = std::fs::create_dir_all(dir(common));
    let _ = std::fs::write(dir(common).join(SESSION), body.to_string());
}

/// The coordinating session the last Stop wrote; None where none was written or it does not parse.
#[must_use]
pub fn seen(common: &Path) -> Option<Seen> {
    let text = std::fs::read_to_string(dir(common).join(SESSION)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    Some(Seen {
        session: v["session"].as_str()?.to_owned(),
        transcript: v["transcript"].as_str()?.to_owned(),
        tokens: v["tokens"].as_u64().unwrap_or(0),
        utc: v["utc"].as_str().unwrap_or("").to_owned(),
    })
}

/// The handovers written, oldest first: each log line that parses.
#[must_use]
pub fn log(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(dir(common).join(LOG)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Append one handover's line to the log.
///
/// # Errors
/// The directory or the log cannot be written.
pub fn logged(common: &Path, line: &Value) -> std::io::Result<()> {
    use std::io::Write as _;
    std::fs::create_dir_all(dir(common))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir(common).join(LOG))?;
    writeln!(f, "{line}")
}

/// The last handover the session `session` wrote, where one was.
#[must_use]
pub fn last_of(common: &Path, session: &str) -> Option<Value> {
    log(common)
        .into_iter()
        .rfind(|l| l["session"].as_str() == Some(session))
}

/// Whether the session `session` has written a handover at a context of `at` tokens or more: the Stop rule then passes, the
/// restart the GM's.
#[must_use]
pub fn handed_over(common: &Path, session: &str, at: u64) -> bool {
    log(common).iter().any(|l| {
        l["session"].as_str() == Some(session) && l["tokens"].as_u64().is_some_and(|t| t >= at)
    })
}

/// How far the coordinating session's noted context may stand past its latest handover's and the handover still be its last state
/// (review f212): the turn that wrote it ends at its next Stop a few thousand tokens on - the command's output and the closing
/// message. A GUESS knob; the live record that asked for it stood 49k past (285k handed over, 334k at its last Stop).
pub const FRESH_MARGIN: u64 = 20_000;

/// The latest handover's file, where it exists, no fresh session was handed it yet, and it is still the coordinating session's last
/// state - then marked taken (`taken`, its path), so a later `/clear` is handed nothing until a new handover is written (470 T87).
/// A mark that cannot be written hands it again: a pointer said twice costs less than a restart left without one.
///
/// STILL ITS LAST STATE (review f212): the log line names the session `session.json` notes and that session's noted context stands
/// within [`FRESH_MARGIN`] of the handover's tokens. A session that handed over and worked on (its Stops pass the handover rule
/// once it has handed over) left a file that no longer says where it stands, so a `/clear` after that is handed nothing.
#[must_use]
pub fn take(common: &Path) -> Option<PathBuf> {
    let last = log(common).pop()?;
    let file = PathBuf::from(last["file"].as_str()?);
    let now = seen(common)?;
    let tokens = last["tokens"].as_u64().unwrap_or(0);
    if last["session"].as_str() != Some(now.session.as_str())
        || now.tokens.saturating_sub(tokens) > FRESH_MARGIN
    {
        return None;
    }
    let mark = dir(common).join(TAKEN);
    let taken = std::fs::read_to_string(&mark).unwrap_or_default();
    if !file.is_file() || taken.trim() == file.display().to_string() {
        return None;
    }
    let _ = std::fs::write(mark, file.display().to_string());
    Some(file)
}

/// `secs` since the epoch as ISO UTC, `2026-12-02T20:00:00Z`.
#[must_use]
pub fn utc(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = crate::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{dir, handed_over, last_of, log, logged, note, seen, take, utc, Seen};

    #[test]
    fn a_time_is_written_iso_utc() {
        assert_eq!(utc(1_764_705_600), "2025-12-02T20:00:00Z");
    }
    use crate::tempdir::TempDir;

    #[test]
    fn the_stop_s_session_and_the_handovers_written_are_read_back() {
        let t = TempDir::new("handover-record");
        let common = t.path().join(".git");
        assert_eq!(seen(&common), None);
        assert!(log(&common).is_empty() && last_of(&common, "s1").is_none());
        let one = Seen {
            session: "s1".to_owned(),
            transcript: "/p/s1.jsonl".to_owned(),
            tokens: 210_000,
            utc: "2026-12-02T20:00:00Z".to_owned(),
        };
        note(&common, &one);
        assert_eq!(seen(&common), Some(one));
        // a record that does not parse, or lacks the session, is none
        std::fs::write(dir(&common).join("session.json"), "{").unwrap();
        assert_eq!(seen(&common), None);
        std::fs::write(dir(&common).join("session.json"), r#"{"transcript":"x"}"#).unwrap();
        assert_eq!(seen(&common), None);
        // no tokens or time read as nothing, never a refusal
        std::fs::write(
            dir(&common).join("session.json"),
            r#"{"session":"s","transcript":"x"}"#,
        )
        .unwrap();
        assert_eq!(
            seen(&common).map(|s| (s.tokens, s.utc)),
            Some((0, String::new()))
        );
        assert!(!handed_over(&common, "s1", 200_000));
        logged(&common, &json!({"session": "s1", "tokens": 150_000})).unwrap();
        // a handover below the threshold
        assert!(!handed_over(&common, "s1", 200_000));
        logged(&common, &json!({"session": "s2", "tokens": 250_000})).unwrap();
        assert!(!handed_over(&common, "s1", 200_000), "another session's");
        let before = std::fs::read_to_string(dir(&common).join("log.jsonl")).unwrap();
        let last = json!({"session": "s1", "tokens": 205_000, "file": "f"});
        std::fs::write(
            dir(&common).join("log.jsonl"),
            format!("{before}not json\n{last}\n"),
        )
        .unwrap();
        assert!(handed_over(&common, "s1", 200_000));
        assert_eq!(log(&common).len(), 3);
        assert_eq!(last_of(&common, "s1").unwrap()["file"], "f");
    }

    #[test]
    fn the_latest_handover_is_taken_once_and_a_missing_file_never() {
        let t = TempDir::new("handover-take");
        let common = t.path().join(".git");
        assert_eq!(take(&common), None);
        logged(&common, &json!({"session": "s1"})).unwrap();
        assert_eq!(take(&common), None, "a line naming no file");
        let file = t.path().join("h.md");
        std::fs::write(&file, "x").unwrap();
        logged(
            &common,
            &json!({"session": "s1", "tokens": 250_000, "file": file}),
        )
        .unwrap();
        assert_eq!(take(&common), None, "no session noted");
        noted(&common, "s1", 252_000);
        assert_eq!(take(&common), Some(file.clone()));
        assert_eq!(take(&common), None, "taken");
        logged(
            &common,
            &json!({"session": "s1", "tokens": 252_000, "file": t.path().join("gone.md")}),
        )
        .unwrap();
        assert_eq!(take(&common), None, "its file gone");
    }

    /// `session.json` noting the session `session` at `tokens`.
    fn noted(common: &std::path::Path, session: &str, tokens: u64) {
        let s = Seen {
            session: session.to_owned(),
            transcript: "x".to_owned(),
            tokens,
            utc: String::new(),
        };
        note(common, &s);
    }

    /// Review f212: a handover followed by later Stops of the session that wrote it - its context noted well past the handover's -
    /// is no longer its last state and is handed to no fresh session; nor is one another session wrote.
    #[test]
    fn a_handover_the_session_worked_past_is_handed_to_no_fresh_session() {
        let t = TempDir::new("handover-stale");
        let common = t.path().join(".git");
        let file = t.path().join("h.md");
        std::fs::write(&file, "x").unwrap();
        logged(
            &common,
            &json!({"session": "s1", "tokens": 285_000, "file": file}),
        )
        .unwrap();
        noted(&common, "s1", 334_000);
        assert_eq!(take(&common), None, "worked on 49k past it");
        noted(&common, "s2", 285_000);
        assert_eq!(take(&common), None, "another session noted");
        noted(&common, "s1", 285_000 + super::FRESH_MARGIN);
        assert_eq!(take(&common), Some(file), "within the margin");
    }

    #[test]
    fn an_unwritable_record_is_an_error_to_the_command_and_nothing_to_the_stop() {
        let t = TempDir::new("handover-unwritable");
        // a file where the git directory would be: neither write lands
        std::fs::write(t.path().join(".git"), "").unwrap();
        let common = t.path().join(".git");
        let s = Seen {
            session: "s".to_owned(),
            transcript: "x".to_owned(),
            tokens: 1,
            utc: String::new(),
        };
        note(&common, &s);
        assert_eq!(seen(&common), None);
        assert!(logged(&common, &json!({})).is_err());
    }
}
