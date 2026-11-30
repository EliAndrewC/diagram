//! THE OWED LIST AND THE PROMISE RULINGS (feature 461 T143): the two files the promise rules ([`super::promise`]) read, and the
//! commands that write them - `make owe`, `make owed`, `make owed-done`, `make promise-ruled` - with the proof's replay,
//! `l7r-guard --escalation promise-scan <transcript> <YYYY-MM-DD>`.
//!
//! Both files are in the clone's COMMON GIT DIRECTORY, one JSON line a row, so writing one is no tracked write and works while a
//! landing's gate runs (the filings of 2026-11-28 17:37Z waited on T125's gate, which is what the list is for):
//! `l7r-owed.jsonl` - `utc`, `at` (its seconds), `note`, `when`, `state` (`open` or `done`), `reminded` (the seconds it was last
//! named by a held Stop), and once closed `done` and `done_note`; an item's id is its line number. `l7r-promises.jsonl` - `utc`,
//! `ruling`, `promise`, `named`.
//!
//! THE HOLD INTERVAL: the hook cannot know a trigger has come, so a Stop is held over an open item only when the item was written,
//! or last named, [`HOLD_MINUTES`] or more ago - once an item an interval, never every turn of a long wait.
//! Between two holds the open items are named, holding nothing, on one line at every prompt ([`note`]): a `UserPromptSubmit`'s
//! output is read by the session, where a Stop has no word that does not hold the turn or keep it going.
// GUARD_EDIT_OK: feature 461 T143 - the promise check and the owed list, a new module of the escalation Stop hook

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::promise::{boundary, detect, parts, promises, read, Hit, Part};
use super::top_of;
use crate::protocol::Reply;
use crate::shared::log::{self, civil};
use crate::shared::state::field;

/// GUESS knob (no measurement yet; `L7R_OWED_HOLD_MINUTES` overrides): how long an open item stands before a Stop is held over it,
/// and before it is named again. An hour is the order of a landing's gate on 2026-11-28, the wait most items were owed across.
const HOLD_MINUTES: u64 = 60;
/// GUESS knob (`L7R_PROMISE_WAIT_MINUTES` overrides): how long a Stop passes for an `escalation-check` that is out over an open
/// promise before the check is taken as lost. Five times the longest of the session's 76 escalation-check runs (median 32 s, 90th
/// percentile 65 s, longest 110 s: each agent transcript's first to last record, read 2026-11-28).
const WAIT_MINUTES: u64 = 10;
/// CONVENTION: how many open items the prompt's note names before `and <n> more`.
const NOTED: usize = 3;
const RULINGS: [&str; 4] = ["ALREADY-ENFORCED", "EXTEND", "FILE", "NOT-ENFORCED"];

pub(crate) fn hold_minutes() -> u64 {
    let set = crate::shared::env::opt("L7R_OWED_HOLD_MINUTES");
    set.and_then(|v| v.parse().ok()).unwrap_or(HOLD_MINUTES)
}

pub(crate) fn wait_minutes() -> u64 {
    let set = crate::shared::env::opt("L7R_PROMISE_WAIT_MINUTES");
    set.and_then(|v| v.parse().ok()).unwrap_or(WAIT_MINUTES)
}

/// Now, in seconds: a suite's `L7R_OWED_NOW`, else the clock.
pub(crate) fn now() -> u64 {
    let set = crate::shared::env::opt("L7R_OWED_NOW").and_then(|v| v.parse().ok());
    let clock = SystemTime::now().duration_since(UNIX_EPOCH);
    set.unwrap_or_else(|| clock.map_or(0, |d| d.as_secs()))
}

fn stamp(secs: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn dir(clone: &Path) -> PathBuf {
    crate::guards::event_log_hooks::common_git_dir(clone)
}

fn owed_file(clone: &Path) -> PathBuf {
    dir(clone).join("l7r-owed.jsonl")
}

fn rulings_file(clone: &Path) -> PathBuf {
    dir(clone).join("l7r-promises.jsonl")
}

fn rows(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn write_rows(path: &Path, rows: &[Value]) -> bool {
    let lines: Vec<String> = rows.iter().map(ToString::to_string).collect();
    let text = lines.join("\n") + "\n";
    let tmp = path.with_extension("jsonl.tmp");
    std::fs::write(&tmp, text).is_ok() && std::fs::rename(tmp, path).is_ok()
}

/// The owed list, every item, in order.
pub(crate) fn list(clone: &Path) -> Vec<Value> {
    rows(&owed_file(clone))
}

/// How many of `rows` were written at or after `start` (a turn's, to the second).
pub(crate) fn written(rows: &[Value], start: &str) -> usize {
    rows.iter().filter(|r| written_since(r, start)).count()
}

fn written_since(row: &Value, start: &str) -> bool {
    let utc: String = field(row, "utc").chars().take(19).collect();
    utc.as_str() >= start
}

/// The rulings recorded at or after `start`.
pub(crate) fn rulings_since(clone: &Path, start: &str) -> Vec<Value> {
    let all = rows(&rulings_file(clone));
    all.into_iter()
        .filter(|r| written_since(r, start))
        .collect()
}

fn secs(row: &Value, key: &str) -> u64 {
    row.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn shown(id: usize, row: &Value) -> String {
    let (note, when, utc) = (field(row, "note"), field(row, "when"), field(row, "utc"));
    format!("#{id} {note} (when: {when}; owed {utc})")
}

/// The open items written, or last named, a hold interval or more before `now`: each is marked named at `now` and returned as its
/// line.
pub(crate) fn remind(clone: &Path, now: u64) -> Vec<String> {
    let mut items = list(clone);
    let hold = hold_minutes() * 60;
    let mut late = Vec::new();
    for (i, row) in items.iter_mut().enumerate() {
        let last = secs(row, "at").max(secs(row, "reminded"));
        if field(row, "state") == "open" && now >= last + hold {
            late.push(shown(i + 1, row));
            row["reminded"] = json!(now);
        }
    }
    if !late.is_empty() {
        write_rows(&owed_file(clone), &items);
    }
    late
}

fn open_items(clone: &Path) -> Vec<String> {
    let items = list(clone);
    let open = items.iter().enumerate();
    open.filter(|(_, r)| field(r, "state") == "open")
        .map(|(i, r)| shown(i + 1, r))
        .collect()
}

/// THE PROMPT'S NOTE: the open items on one line, printed at every prompt (a `UserPromptSubmit`'s output is read by the session;
/// a Stop has no word that does not hold it, so between two hourly holds an item was named nowhere).
pub(crate) fn note(clone: &Path) -> Option<String> {
    let open = open_items(clone);
    let more = open.len().saturating_sub(NOTED);
    let mut named: Vec<String> = open.into_iter().take(NOTED).collect();
    if more > 0 {
        named.push(format!("and {more} more (`make owed`)"));
    }
    (!named.is_empty()).then(|| {
        format!(
            "OWED, OPEN - do each whose trigger has come, then `make owed-done ID=<n>`:\n  {}",
            named.join("; ")
        )
    })
}

fn record(guard: &str, event: &str, detail: &str, rule: &str) {
    let _ = log::write(&log::Entry {
        guard,
        event,
        detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

fn ok(text: String) -> Reply {
    Reply {
        stdout: text + "\n",
        stderr: String::new(),
        code: 0,
    }
}

fn no(text: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("{text}\n"),
        code: 2,
    }
}

fn owe(clone: &Path, note: &str, when: &str) -> Reply {
    if note.trim().is_empty() || when.trim().is_empty() {
        return no("make owe: NOTE=\"<what is owed>\" and WHEN=\"<its trigger, in words>\" are both required");
    }
    let (mut items, at) = (list(clone), now());
    items.push(json!({"utc": stamp(at), "at": at, "note": note, "when": when, "state": "open", "reminded": 0}));
    if !write_rows(&owed_file(clone), &items) {
        return no("make owe: the owed list could not be written");
    }
    record("owed", "owed", note, when);
    let id = items.len();
    ok(format!(
        "owed #{id}: {note} (when: {when})\nclose it with: make owed-done ID={id}"
    ))
}

fn open_list(clone: &Path) -> Reply {
    let open = open_items(clone);
    if open.is_empty() {
        return ok("nothing is owed".to_owned());
    }
    ok(open.join("\n"))
}

fn done(clone: &Path, id: &str, note: &str) -> Reply {
    let mut items = list(clone);
    let at = id.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    let Some(row) = at
        .and_then(|i| items.get_mut(i))
        .filter(|r| field(r, "state") == "open")
    else {
        return no(&format!(
            "make owed-done: no open item ID={id}; `make owed` lists them"
        ));
    };
    row["state"] = json!("done");
    row["done"] = json!(stamp(now()));
    row["done_note"] = json!(note);
    let closed = format!("closed #{id}: {}", field(row, "note"));
    record("owed", "done", field(row, "note"), note);
    write_rows(&owed_file(clone), &items);
    ok(closed)
}

fn ruled(clone: &Path, ruling: &str, promise: &str, named: &str) -> Reply {
    if !RULINGS.contains(&ruling) || promise.trim().is_empty() {
        return no(&format!(
            "make promise-ruled: RULING= is one of {} and PROMISE=\"<its words>\" is required",
            RULINGS.join(", ")
        ));
    }
    if ruling != "NOT-ENFORCED" && named.trim().is_empty() {
        return no(&format!("make promise-ruled: RULING={ruling} names its guard or its task: NAMED=\"<the guard file, or the task's id>\""));
    }
    // GUARD_EDIT_OK: feature 461 T224 - a FILE ruling ranks the task it names, or is refused with the filing that does
    let ranked = if ruling == "FILE" {
        match rank(clone, promise, named.trim()) {
            Ok(said) => format!("\n{said}"),
            Err(why) => return no(&why),
        }
    } else {
        String::new()
    };
    let path = rulings_file(clone);
    let mut all = rows(&path);
    all.push(json!({"utc": stamp(now()), "ruling": ruling, "promise": promise, "named": named}));
    write_rows(&path, &all);
    let event = format!("ruled-{}", ruling.to_lowercase());
    record("promise", &event, promise, named);
    let tail = if ruling == "NOT-ENFORCED" {
        "\nsay in the final message that it is an intention and no guarantee"
    } else {
        ""
    };
    ok(format!("promise ruled {ruling}: {promise}{ranked}{tail}"))
}

/// A FILE RULING RANKS ITS TASK (461 T224; 2026-11-30: `restart with make lane-stop NOW=1, never kill` was ruled FILE against 464
/// T89, which the scheduling policy ranked as ordinary work, built within the hour only because the session picked it): NAMED is
/// `<feature> T<n>`, an open box of that feature's tasks.md, and the box is tagged `[bugfix]` after its id - the policy's bugfix class
/// (`builder_queue::policy::bugfix`), ranked before ordinary work of any feature. A box already `[bugfix]` or `[blocking]` is left
/// as it is. A title, a bare id or a task with no open box is refused, naming `make task-add ... BUGFIX=1` and the re-run: the
/// filing allots its id under the feature's lock (the gate's), which this command does not take, so it files nothing itself.
fn rank(clone: &Path, promise: &str, named: &str) -> Result<String, String> {
    use crate::shared::builder_queue::policy;
    let key = crate::shared::env::opt("SPECIFY_FEATURE").unwrap_or_default();
    let key: String = key.chars().take_while(char::is_ascii_digit).collect();
    let feature = if key.is_empty() {
        "<feature>"
    } else {
        key.as_str()
    };
    let words: Vec<&str> = named.split_whitespace().collect();
    let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    let is_id = |w: &str| w.strip_prefix('T').is_some_and(digits);
    let rerun =
        |id: &str| format!("make promise-ruled RULING=FILE PROMISE=\"{promise}\" NAMED=\"{id}\"");
    let (f, id) = match words[..] {
        [f, id] if is_id(id) && digits(f) => (f, id),
        [id] if is_id(id) => {
            return Err(format!("make promise-ruled: RULING=FILE names its task with its feature, so the box can be ranked: {}", rerun(&format!("{feature} {id}"))));
        }
        _ => {
            return Err(format!("make promise-ruled: RULING=FILE names a task to rank, and NAMED=\"{named}\" is no `<feature> T<n>`. File it in the bugfix class, then record the ruling on its id:\n  make task-add F={feature} BUGFIX=1 TITLE=\"{named}\"\n  {}", rerun(&format!("{feature} T<n>"))));
        }
    };
    let filing = || {
        format!("make promise-ruled: RULING=FILE NAMED=\"{f} {id}\" names no open task (no open box in specs/{f}-*/tasks.md): file one in the bugfix class, then record the ruling on its id:\n  make task-add F={f} BUGFIX=1 TITLE=\"<what enforces: {promise}>\"\n  {}", rerun(&format!("{f} T<n>")))
    };
    let dirs = std::fs::read_dir(clone.join("specs"))
        .into_iter()
        .flatten()
        .flatten();
    let prefix = format!("{f}-");
    let mut found: Vec<PathBuf> = dirs
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&prefix))
        })
        .filter(|p| p.join("tasks.md").is_file())
        .collect();
    found.sort();
    let Some(dir) = found.first() else {
        return Err(filing());
    };
    let path = dir.join("tasks.md");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let open = format!("- [ ] {id} ");
    let Some(at) = text.lines().position(|l| l.trim_start().starts_with(&open)) else {
        return Err(filing());
    };
    let shown = path
        .strip_prefix(clone)
        .unwrap_or(&path)
        .display()
        .to_string();
    let line = text.lines().nth(at).unwrap_or_default();
    let (lead, rest) = line.split_at(line.find(&open).unwrap_or(0) + open.len());
    if policy::bugfix(rest) || policy::blocking(rest) {
        return Ok(format!("{f} {id} is already ranked (its box is tagged [bugfix] or [blocking]): nothing written"));
    }
    let tagged = format!("{lead}{} {rest}", policy::BUGFIX_TAG);
    let mut lines: Vec<&str> = text.lines().collect();
    lines[at] = &tagged;
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    std::fs::write(&path, out).map_err(|e| format!("make promise-ruled: {shown} cannot be written ({e}), so {f} {id} is not ranked; nothing recorded"))?;
    let staged = crate::shared::tiers::value(clone, crate::shared::tiers::HAND_IN_BASE)
        .is_ok_and(|v| v == "staged");
    let then = if staged {
        "file it onto staging so the queue reads it: make file-staged MSG=\"<subject>\""
    } else {
        "commit it with your next filing"
    };
    Ok(format!("{f} {id} tagged [bugfix] in {shown}: the scheduling policy's bugfix class ranks it before ordinary work; {then}"))
}

/// THE PROOF'S REPLAY: the main session's final messages of `day` in the transcript `path` (each assistant record that ends a
/// turn), with what the detection reads in each - in the final message alone, and in the whole turn as the Stop rule reads it. A hit
/// is counted once a turn.
fn scan(path: &str, day: &str) -> Reply {
    let Ok(file) = std::fs::File::open(path) else {
        return no(&format!("promise-scan: {path} cannot be read"));
    };
    let mark = format!("\"timestamp\":\"{day}");
    let (mut finals, mut held_final, mut held_turn) = (0, 0, 0);
    let (mut turn, mut seen, mut out): (Vec<Part>, Vec<Hit>, Vec<String>) = Default::default();
    let mut released = 0;
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if !line.contains(&mark) {
            continue;
        }
        let Ok(rec) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if boundary(&rec) {
            turn.clear();
            seen.clear();
        }
        let now = parts(&rec);
        let text = read(&now).text;
        turn.extend(now);
        if field(&rec, "type") != "assistant" {
            continue;
        }
        if rec.pointer("/message/stop_reason").and_then(Value::as_str) != Some("end_turn") {
            continue;
        }
        finals += 1;
        let alone = detect(&text);
        let (held, done) = promises(&read(&turn), "");
        released += done.len();
        let fresh: Vec<Hit> = held.into_iter().filter(|h| !seen.contains(h)).collect();
        held_final += usize::from(alone.iter().any(|h| fresh.contains(h)));
        held_turn += usize::from(!fresh.is_empty());
        let at: String = field(&rec, "timestamp").chars().skip(11).take(5).collect();
        for h in &fresh {
            let scope = if alone.contains(h) { "final" } else { "turn " };
            out.push(format!(
                "{at} {scope} {} | {} | {}",
                h.rule, h.phrase, h.line
            ));
        }
        seen.extend(fresh);
    }
    let count = |rule: &str| out.iter().filter(|l| l.contains(rule)).count();
    out.push(format!(
        "{finals} final messages on {day}: {held_turn} held reading the whole turn, {held_final} reading the final message alone; {} deferred one-offs, {} standing changes; {released} released as filed in their turn",
        count(super::promise::DEFERRAL),
        count(super::promise::CHANGE)
    ));
    ok(out.join("\n"))
}

/// The commands, each `<name> <clone> ...`; None for a word that is none of them.
pub(crate) fn cli(args: &[String]) -> Option<Reply> {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    if arg(0) == "promise-scan" {
        return Some(scan(arg(1), arg(2)));
    }
    if !["owe", "owed", "owed-done", "promise-ruled"].contains(&arg(0)) {
        return None;
    }
    let Some(clone) = top_of(Path::new(arg(1))) else {
        return Some(no(&format!("{}: {} is in no git tree", arg(0), arg(1))));
    };
    Some(match arg(0) {
        "owe" => owe(&clone, arg(2), arg(3)),
        "owed" => open_list(&clone),
        "owed-done" => done(&clone, arg(2), arg(3)),
        _ => ruled(&clone, arg(2), arg(3), arg(4)),
    })
}

#[cfg(test)]
mod tests;
