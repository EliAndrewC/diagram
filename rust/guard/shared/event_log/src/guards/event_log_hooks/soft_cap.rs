// The weekly soft cap's stop, and its raise, as lines of the log. The cap's hook (`~/.claude/hooks/usage_cap.py`) tells the main
// session to wind down, and nothing else in the logs says so: `make task-time` would book the hours until the cap is raised as
// ordinary waiting. That hook is outside this repository and writes no log, so the state it keeps is read here at each `Stop` and
// `UserPromptSubmit` of a main session:
//
// - the stop: `warned-<session>.json`, which the hook writes once for a session, cap and week when it tells the session to wind
//   down. It gives a `Phase` line of `step` `stop` at the file's own time, with the `cap`, `resets` (the week's end) and the
//   session's `account` (from `latest-<session>.json`);
// - the cap set: each account's `set_at` in `caps.json`. It gives a line of `step` `cap` at that time, with the `cap` (`off`
//   where it was switched off) and the `account`. The reader takes one above a stop's cap, or `off`, for the raise that ended it.
//
// Each is written once; what was written is kept beside the log in `soft-cap-seen.json`, whose name does not end in `.jsonl`, so
// that the readers which take the logs by that ending pass it over.
//
// They are `Phase` lines because a new `ev` would join the stream of events that every table books, while a `Phase` line of `src`
// [`SRC`] falls in no category and books no time anywhere. The hook's later refusal, some points above the cap, leaves no state and
// is not recorded: the stop before it already began the wait.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use super::{now_stamp, write_line};
// the cap's files are read as the pool's own pause at the cap reads them
use karo_base::soft_cap::cap_dir;
use karo_base::soft_cap::object;
use karo_base::soft_cap::safe;

// The lines' `src`.
pub const SRC: &str = "soft-cap";

// A line of `step` at `at`, its null fields left out.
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

// Write to `log` the stop and the caps set that are not yet recorded beside it. It never fails.
// PROCESS: HOOK_EVENTS_LOGGED.other_lines_kept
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
        // `cap off` leaves no number, or an old one that counts for nothing
        let off = (c["off"] == true).then(|| Value::from("off"));
        let cap = off.or_else(|| c.get("cap").cloned());
        let (Some(cap), Some(set)) = (cap, c.get("set_at").and_then(Value::as_f64)) else {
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
                ("cap", cap),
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
    let _ = karo_os::file_swap::put(&seen_path, Value::Object(seen).to_string().as_bytes());
}
