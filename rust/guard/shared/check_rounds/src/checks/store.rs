// Where the check state is kept: the open checks in `checks-open.json`, and beside it what no open check needs - the plan reviews' holds
// in [`HOLDS`], each page's earlier texts in a file of its own under [`VERSIONS`], what the checks read of it in another
// ([`readings`]) and its round's edits and flags in a third ([`page_lists`]), what each dispatch answered for in [`OWED_BY`], the ended checks' records in [`ENDED`].
//
// They are kept apart because the calls of every tree read this state, and one that changes it takes its file's lock. In one file, the
// texts, the readings and the ended checks would make up nearly the whole of it, and calls in a few trees at once would wait many seconds on
// each other while it is read and saved.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use super::rounds::t_of;
use super::{array_mut, load, locked, map_mut, save, text};
use l7r_text::pyjson::falsy;

pub(crate) mod page_lists;
pub(crate) mod readings;

// The plan reviews' holds and the texts kept for them: read by every Bash call while it is there, so kept small and under its own lock.
pub const HOLDS: &str = "plan-holds.json";
const HOLD_KEYS: [&str; 2] = ["plan_holds", "plan_snaps"];
// The ended checks' records, a `{"tid", "row"}` line each. Only two hook paths parse them: a cascade count reaching past [`UNHEARD_S`], and
// the event log's check of an Edit that puts an earlier text back.
pub const ENDED: &str = "checks-ended.jsonl";
// What each dispatch answered for (its bundle's `owed:` lines), a `{"tid", "owed"}` line each: only a round's bundle reads them, by
// [`load_all`].
pub const OWED_BY: &str = "checks-owed.jsonl";
// The directory of each page's last texts, a file a page.
pub const VERSIONS: &str = "check-versions";
// How long after its dispatch an ended check's record stays in the state once its agent has returned, for a return of the same agent
// again: 5.5 times the latest of 5,471 readings, 10.9 minutes (`docs/process/audits/check-state-split.md`).
// PROCESS: NONE - an upkeep bound no rule states; longer only keeps the state larger.
pub const KEPT_S: f64 = 3600.0;
// The same for a check answered though its agent was never heard from, whose late return still books its reply and its round; and how far
// back [`ENDED_IN`] holds times. Well past the `WAVE_WAIT_S` of `rounds.rs` that a wave row waits.
// PROCESS: GUESS
pub const UNHEARD_S: f64 = 2.0 * 86400.0;
// When each ended check that the cascade counts was dispatched, a list for each tree that asked, in whole seconds (its window opens on
// one), for the last [`UNHEARD_S`]: a window is nearly always older than [`KEPT_S`], and the log is long.
const ENDED_IN: &str = "ended_in";
// An earlier build's one list for every tree, which leaves the state at its next save.
const ENDED_AT: &str = "ended_at";

// The holds' file beside the state at `path`, every reader's and writer's one way to it. Where it is not there yet, the holds that an
// earlier build kept in the state are carried into it first, so a review in flight as this build takes over keeps its hold. That happens
// once a clone: from then on the file stands, even with no hold in it.
#[must_use]
pub fn holds_path(path: &Path) -> PathBuf {
    let file = path.with_file_name(HOLDS);
    if !file.is_file() && path.is_file() {
        carry_holds(&file, &load(path));
    }
    file
}

// The holds and their kept texts in `state` written to `file`, where no other call has made it meanwhile.
fn carry_holds(file: &Path, state: &Value) {
    let held = locked(file);
    if !file.is_file() {
        let of = |k: &str| state.get(k).map(|v| (k.to_owned(), v.clone()));
        let holds: Map<String, Value> = HOLD_KEYS.into_iter().filter_map(of).collect();
        let _ = save(file, &Value::Object(holds));
    }
    drop(held);
}

// `subject`'s file of texts beside the state at `path`.
pub(crate) fn versions_path(path: &Path, subject: &str) -> PathBuf {
    page_file(path, VERSIONS, subject)
}

// `subject`'s file in the directory `dir` beside the state at `path`: every character but a letter, a digit, `-`, `_` and `.` written as
// `%<hex>;`, so no two subjects share a file.
fn page_file(path: &Path, dir: &str, subject: &str) -> PathBuf {
    let name: String = subject
        .chars()
        .map(|c| match c {
            '-' | '_' | '.' => c.to_string(),
            c if c.is_ascii_alphanumeric() => c.to_string(),
            c => format!("%{:x};", u32::from(c)),
        })
        .collect();
    path.with_file_name(dir).join(format!("{name}.json"))
}

// `subject`'s earlier texts, oldest first: its file's, or the state's where an earlier build wrote them there.
pub(crate) fn versions_of(path: &Path, state: &Value, subject: &str) -> Vec<Value> {
    let file = versions_path(path, subject);
    let kept = if file.is_file() {
        load(&file)
    } else {
        let old = state.get("versions").and_then(|m| m.get(subject));
        old.cloned().unwrap_or(Value::Null)
    };
    kept.as_array().cloned().unwrap_or_default()
}

// The state at `path` with every ended check's record put back, and on each record what it answered for: what the history's readers ask (a round's bundle, the arbiter's, a
// ruling's), never a hook on every call. The state is read first: a record moved between the two reads is then in both, never in neither.
#[must_use]
pub fn load_all(path: &Path) -> Value {
    let mut state = load(path);
    let mut all = logged(&path.with_file_name(ENDED), "row");
    if !all.is_empty() {
        let rows = map_mut(&mut state, "dispatches");
        all.append(rows);
        *rows = all;
    }
    let owed = logged(&path.with_file_name(OWED_BY), "owed");
    if !owed.is_empty() {
        let rows = map_mut(&mut state, "dispatches");
        for (tid, lines) in owed {
            let row = rows.get_mut(&tid).and_then(Value::as_object_mut);
            if let Some(row) = row.filter(|r| !r.contains_key("owed")) {
                row.insert("owed".to_owned(), lines);
            }
        }
    }
    state
}

// The value at `key` of each line of the log `file`, by the line's `tid`, a later line's in place of an earlier's; a torn line is passed
// over.
fn logged(file: &Path, key: &str) -> Map<String, Value> {
    let log = std::fs::read_to_string(file).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|l| (text(&l, "tid").to_owned(), l[key].clone()))
        .collect()
}

// Whether nothing will change row `d` again: answered, or returned with its reply kept on no subject, which no answer names. A row
// with no time stays: its age is not known. It ends sooner where its agent has returned, by a reply kept or a round booked.
fn ended(d: &Value, now: f64) -> bool {
    let on_none = d
        .get("subjects")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty);
    let over = text(d, "state") == "answered"
        || (text(d, "state") == "returned" && on_none && !falsy(d.get("reply")));
    let t = d.get("t").and_then(Value::as_f64);
    let heard = !falsy(d.get("reply")) || !falsy(d.get("rounded"));
    let kept = if heard { KEPT_S } else { UNHEARD_S };
    over && t.is_some_and(|t| now - t > kept)
}

// The state saved, its lock held by the caller, once what no open check needs has left it.
//
// # Errors
//
// The state cannot be written.
pub(crate) fn save_state(path: &Path, state: &mut Value, now: f64) -> std::io::Result<()> {
    retire(path, state, now);
    readings::file_readings(path, state);
    page_lists::file_lists(path, state);
    save(path, state)
}

// Ended rows to the log, and the keys an earlier build kept in the state to their own files. What cannot be written stays where it is.
fn retire(path: &Path, state: &mut Value, now: f64) {
    let texts = map_mut(state, "versions");
    texts.retain(|s, v| {
        let file = versions_path(path, s);
        !file.is_file() && save(&file, v).is_err()
    });
    let moved = texts.is_empty();
    let rows = map_mut(state, "dispatches");
    log_owed(&path.with_file_name(OWED_BY), rows);
    let lines: String = rows
        .iter()
        .filter(|(_, d)| ended(d, now))
        .map(|(tid, row)| format!("{}\n", json!({"tid": tid, "row": row})))
        .collect();
    if !lines.is_empty() && append(&path.with_file_name(ENDED), &lines).is_ok() {
        let counted = |d: &&Value| ended(d, now) && falsy(d.get("prewrite"));
        let times: Vec<(String, f64)> = rows
            .values()
            .filter(counted)
            .filter(|d| !text(d, "tree").is_empty())
            .map(|d| (text(d, "tree").to_owned(), t_of(d)))
            .collect();
        rows.retain(|_, d| !ended(d, now));
        note_times(state, &times, now);
    }
    let holds = path.with_file_name(HOLDS);
    if HOLD_KEYS.iter().any(|k| state.get(k).is_some()) {
        carry_holds(&holds, state);
    }
    let carried = holds.is_file();
    if let Some(m) = state.as_object_mut() {
        m.retain(|k, _| {
            k != ENDED_AT
                && !(carried && HOLD_KEYS.contains(&k.as_str()))
                && !(moved && k == "versions")
        });
    }
}

// `times`, each with its tree, added to [`ENDED_IN`] as whole seconds; those past [`UNHEARD_S`] dropped, and a tree left with none.
fn note_times(state: &mut Value, times: &[(String, f64)], now: f64) {
    let lists = map_mut(state, ENDED_IN);
    for (tree, t) in times {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a time in whole seconds, far below 2^53"
        )]
        array_mut(lists, tree).push(json!(t.floor() as i64));
    }
    lists.retain(|_, list| {
        let kept = list.as_array_mut();
        kept.is_some_and(|l| {
            l.retain(|t| t.as_f64().is_some_and(|t| now - t <= UNHEARD_S));
            !l.is_empty()
        })
    });
}

// When each check asked from `tree` whose record left `state` in the last [`UNHEARD_S`] was dispatched, those the cascade counts.
pub(crate) fn ended_times(state: &Value, tree: &str) -> Vec<f64> {
    let times = state.get(ENDED_IN).and_then(|m| m.get(tree));
    times
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_f64)
        .collect()
}

// What each row answered for moved to the log `file`; where that cannot be written, it stays on the rows.
fn log_owed(file: &Path, rows: &mut Map<String, Value>) {
    let some = |row: &Value| !falsy(row.get("owed"));
    let lines: String = rows
        .iter()
        .filter(|(_, row)| some(row))
        .map(|(tid, row)| format!("{}\n", json!({"tid": tid, "owed": row["owed"]})))
        .collect();
    if lines.is_empty() || append(file, &lines).is_err() {
        return;
    }
    for row in rows.values_mut().filter(|row| some(row)) {
        if let Some(m) = row.as_object_mut() {
            m.shift_remove("owed");
        }
    }
}

fn append(log: &Path, lines: &str) -> std::io::Result<()> {
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(log)?;
    f.write_all(lines.as_bytes())
}

#[cfg(test)]
mod tests;
