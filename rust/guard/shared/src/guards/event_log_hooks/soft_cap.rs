//! THE SOFT CAP'S STOP AND ITS RAISE, AS LINES OF THE LOG (471 T15, from 462 T642): the weekly soft cap (`~/.claude/hooks/usage_cap.py`)
//! told the main session to wind down on 2026-12-01 at about 12:22Z and the GM raised it at about 13:12Z; `make task-time` booked the
//! hour between as ordinary blocking (the hand-ins and the owed lane-66 fix-up check waiting across it), since nothing in the logs said
//! the cap had stopped the session. The cap's hook writes no log of its own and lives outside the repository, so this writer reads the
//! state it keeps, at each main-session `Stop` and `UserPromptSubmit`:
//! - THE STOP: `warned-<session>.json`, written once a session (per cap and week) when the wind-down note fires - a `Phase` line of
//!   `src` [`SRC`], `step` `stop`, at the file's own time (the note's, not the session's later stop), its `cap`, `resets` (the week's
//!   end, `seven_day_resets_at`) and the session's `account` (`latest-<session>.json`'s).
//! - THE CAP SET: `caps.json`'s `set_at` for each account - a line of `step` `cap` at that time, its `cap` and `account`; a raise is one
//!   whose cap is past a stop's (the reader's, `task_time::book::capped`).
//!
//! Each written once: what was written is kept beside the log in `soft-cap-seen.json` (no `.jsonl`, so no reader takes it for a log).
//! WHY A `Phase` LINE: a new `ev` would join the time-gap stream every table books (`measure::events::ASIDE`), and no category takes
//! `src` [`SRC`], so the line books no seconds anywhere (`land::carry::overlap`'s precedent); `make task-time` reads it.
//! The backstop's refusal at cap + 5 writes no state and is not recorded: the stop before it already opened the window.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use super::{now_stamp, write_line};

/// The lines' `src`.
pub const SRC: &str = "soft-cap";

/// The cap's state directory, as `usage_cap.py` reads it: `USAGE_CAP_DIR`, else `~/.claude/usage-cap`.
fn cap_dir(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("USAGE_CAP_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env("HOME")
                .filter(|h| !h.is_empty())
                .map(|h| PathBuf::from(h).join(".claude/usage-cap"))
        })
}

/// A session id as `usage_cap._sid_file` names its files: each character not `[A-Za-z0-9_-]` an underscore.
fn safe(sid: &str) -> String {
    sid.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn object(p: &Path) -> Map<String, Value> {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<Map<String, Value>>(&t).ok())
        .unwrap_or_default()
}

/// A line of `step` at `at`, its null fields left out.
fn row(at: SystemTime, sid: &str, step: &str, fields: [(&str, Value); 3]) -> Map<String, Value> {
    let t = now_stamp(at);
    let mut out = Map::new();
    for (k, v) in [
        ("t", Value::from(t.clone())),
        ("sid", Value::from(sid)),
        ("ev", Value::from("Phase")),
        ("src", Value::from(SRC)),
        ("step", Value::from(step)),
        ("t0", Value::from(t.clone())),
        ("t1", Value::from(t)),
    ]
    .into_iter()
    .chain(fields)
    {
        if !v.is_null() {
            out.insert(k.into(), v);
        }
    }
    out
}

/// The stop and the caps set that `log`'s directory has not yet recorded, written to `log` (the module's doc). Never an error.
pub(super) fn note(log: &Path, sid: &str, env: &dyn Fn(&str) -> Option<String>) {
    let Some(dir) = cap_dir(env) else { return };
    let seen_path = log.with_file_name("soft-cap-seen.json");
    let mut seen = object(&seen_path);
    let mut rows = Vec::new();
    let warned_path = dir.join(format!("warned-{}.json", safe(sid)));
    let warned = object(&warned_path);
    let key = format!("stop:{sid}");
    let mark = Value::Object(warned.clone());
    let at = std::fs::metadata(&warned_path).and_then(|m| m.modified());
    if let (Some(cap), Ok(at), false) = (
        warned.get("cap"),
        at,
        sid.is_empty() || seen.get(&key) == Some(&mark),
    ) {
        let latest = object(&dir.join(format!("latest-{}.json", safe(sid))));
        let who = latest.get("account").and_then(|a| a.get("uuid")).cloned();
        let resets = warned.get("resets_at").cloned();
        let fields = [
            ("cap", cap.clone()),
            ("resets", resets.unwrap_or_default()),
            ("account", who.unwrap_or_default()),
        ];
        rows.push(row(at, sid, "stop", fields));
        seen.insert(key, mark);
    }
    for (uuid, c) in object(&dir.join("caps.json")) {
        let (Some(cap), Some(set)) = (c.get("cap"), c.get("set_at").and_then(Value::as_f64)) else {
            continue;
        };
        let key = format!("cap:{uuid}");
        if seen.get(&key).and_then(Value::as_f64) == Some(set) || !set.is_finite() || set < 0.0 {
            continue;
        }
        let at = UNIX_EPOCH + Duration::from_secs_f64(set);
        rows.push(row(
            at,
            sid,
            "cap",
            [
                ("cap", cap.clone()),
                ("account", Value::from(uuid.clone())),
                ("resets", Value::Null),
            ],
        ));
        seen.insert(key, Value::from(set));
    }
    if rows.is_empty() {
        return;
    }
    for r in rows {
        let _ = write_line(log, r);
    }
    let _ = std::fs::write(&seen_path, Value::Object(seen).to_string());
}
