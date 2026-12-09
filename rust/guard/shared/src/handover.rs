//! THE COORDINATOR'S HANDOVER RECORD (feature 470 T59): `make coordinator-handover` writes the coordinating session's state to a
//! file, run by hand - a record that outlives a compaction's summary. The Stop hold past the knob `handover-at` and the `/clear`
//! hand-off it began with are retired (477 T269, `docs/process/audits/coordinator-handover.md`: the GM chose autocompact, so the
//! session never restarts).
//!
//! Two files under `<git common dir>/l7r-handover/`, shared by the guard and the gate (the guard reaches no gate crate):
//! - `session.json`: the coordinating session's id, transcript and context at its last Stop, written by the pool-idle Stop - only
//!   a hook's payload names the session's transcript, and the command that writes the handover is a `make` run, which has none;
//! - `log.jsonl`: a line a handover written (its time, session, context and file), from which the next handover reads the GM's
//!   messages since.
// GUARD_EDIT_OK: feature 470 T59 - a new operation, the coordinator handover record shared by its Stop rule and its make target
// GUARD_EDIT_OK: feature 477 T269 - handed_over, take and FRESH_MARGIN retired with the Stop hold and the /clear hand-off

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The record's directory under the git common directory.
pub const DIR: &str = "l7r-handover";
const SESSION: &str = "session.json";
const LOG: &str = "log.jsonl";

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

/// `secs` since the epoch as ISO UTC, `2026-12-02T20:00:00Z`.
#[must_use]
pub fn utc(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = crate::log::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{dir, last_of, log, logged, note, seen, utc, Seen};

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
        logged(&common, &json!({"session": "s1", "tokens": 150_000})).unwrap();
        logged(&common, &json!({"session": "s2", "tokens": 250_000})).unwrap();
        assert_eq!(last_of(&common, "s1").unwrap()["tokens"], 150_000);
        let before = std::fs::read_to_string(dir(&common).join("log.jsonl")).unwrap();
        let last = json!({"session": "s1", "tokens": 205_000, "file": "f"});
        std::fs::write(
            dir(&common).join("log.jsonl"),
            format!("{before}not json\n{last}\n"),
        )
        .unwrap();
        assert_eq!(log(&common).len(), 3);
        assert_eq!(last_of(&common, "s1").unwrap()["file"], "f");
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
