// `make guard-log`: the guard firings, listed so that a refusal can be looked into afterward: what the blocked command was doing, and
// whether it could have been rewritten safely. It is a reader, not a report generator: filters and columns, nothing derived.

use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::reply;

// `passed` is a call a guard let through by a rule of its own, or one that carried an escape's token though no rule would have stopped
// it; it is never counted as an escape.
const EVENTS: [&str; 5] = ["blocked", "rewrote", "escaped", "reminded", "passed"];

// THE INDEX: one JSON line a firing, beside the entries, holding what a listing filters by and its short line, so that a listing reads
// this one file and only the entries written since the last; `--full` reads the matched entries alone (for a packed day, its whole
// archive). Without it every listing read and parsed every entry, which took about two minutes for some 200,000 of them.
//
// It is safe because an entry is linked into place whole and never rewritten (`karo_os::log`'s `place`). An entry that was removed drops
// out, since only the directory's own names are listed; a line cut by a crash is read past, and one written twice by two listings at once
// is read once. The version is in the file's name: a change of its fields is a new file, the old one ignored.
const INDEX: &str = "guard-log-index.v1.jsonl";

// One firing as the index holds it: its file's name, its time, its guard and event where each is text, its short line, and for an
// archived one the archive it is in (`archive.rs`, its `<name>:<size>`; absent from the live index's rows).
#[derive(Serialize, Deserialize)]
struct Indexed {
    n: String,
    u: String,
    g: Option<String>,
    e: Option<String>,
    l: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    a: Option<String>,
}

impl Indexed {
    fn of(n: String, row: &Value) -> Self {
        Self {
            n,
            u: text(row, "utc"),
            g: row["guard"].as_str().map(str::to_owned),
            e: row["event"].as_str().map(str::to_owned),
            l: short(row),
            a: None,
        }
    }
}

fn entry(dir: &Path, name: &str) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(name)).ok()?).ok()
}

// The entries' file names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

// The firings in `dir` and its archives on or after `since`'s day, by time.
fn firings(dir: &Path, since: Option<&str>) -> Vec<Indexed> {
    let mut rows = load(dir);
    let live: HashSet<String> = rows.iter().map(|r| r.n.clone()).collect();
    rows.extend(archive::rows(dir, since, &live));
    rows.sort_by(|a, b| a.u.cmp(&b.u));
    rows
}

// The firings in `dir`, by time: the index's rows for the entries it holds, the rest read and added to it.
fn load(dir: &Path) -> Vec<Indexed> {
    let names = names(dir);
    let index = dir.join(INDEX);
    let held = std::fs::read_to_string(&index).unwrap_or_default();
    let mut known: HashMap<String, Indexed> = held
        .lines()
        .filter_map(|l| serde_json::from_str::<Indexed>(l).ok())
        .map(|r| (r.n.clone(), r))
        .collect();
    let mut fresh = String::new();
    for n in &names {
        if known.contains_key(n) {
            continue;
        }
        if let Some(row) = entry(dir, n) {
            let r = Indexed::of(n.clone(), &row);
            fresh += &serde_json::to_string(&r).unwrap_or_default();
            fresh.push('\n');
            known.insert(n.clone(), r);
        }
    }
    if !fresh.is_empty() {
        // a line a crash cut short is ended first, so the new ones each stand on their own
        let lead = if held.is_empty() || held.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&index)
            .and_then(|mut f| f.write_all(format!("{lead}{fresh}").as_bytes()));
    }
    let mut rows: Vec<Indexed> = names.into_iter().filter_map(|n| known.remove(&n)).collect();
    rows.sort_by(|a, b| a.u.cmp(&b.u));
    rows
}

// Field `key` of `row` as text, empty when absent.
fn text(row: &Value, key: &str) -> String {
    match &row[key] {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn session_name(row: &Value) -> String {
    let named = text(row, "session_name");
    if !named.is_empty() {
        return named;
    }
    let sid = text(row, "session");
    if sid.is_empty() || sid == "unknown" || sid == "nosession" {
        "unknown".to_owned()
    } else {
        sid.chars().take(8).collect()
    }
}

// What the rows are filtered by.
#[derive(Default)]
struct Filter<'a> {
    guard: Option<&'a str>,
    since: Option<&'a str>,
    event: Option<&'a str>,
}

impl Filter<'_> {
    fn matches(&self, row: &Indexed) -> bool {
        self.guard.is_none_or(|g| row.g.as_deref() == Some(g))
            && self.since.is_none_or(|s| row.u.as_str() >= s)
            && self.event.is_none_or(|e| row.e.as_deref() == Some(e))
    }
}

fn cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn or_dash(s: String) -> String {
    if s.is_empty() {
        "-".to_owned()
    } else {
        s
    }
}

// The command (else the detail) and the rule (else the event) of a firing, and its head: time, session, guard, event/rule.
fn parts(r: &Value) -> (String, String) {
    let command = [text(r, "command"), text(r, "detail")]
        .into_iter()
        .find(|c| !c.is_empty())
        .unwrap_or_default();
    let rule = [text(r, "rule"), text(r, "event")]
        .into_iter()
        .find(|c| !c.is_empty())
        .unwrap_or_default();
    let head = format!(
        "{}  {:<18}  {:<12}  {}/{rule}",
        cut(&text(r, "utc"), 19),
        cut(&session_name(r), 18),
        text(r, "guard"),
        text(r, "event")
    );
    (head, command)
}

// A firing's one line: its head, its cwd and its command's first line.
fn short(r: &Value) -> String {
    let (head, command) = parts(r);
    let first = command.split('\n').next().unwrap_or_default();
    format!(
        "{head}  {:<36}  {}",
        cut(&or_dash(text(r, "cwd")), 36),
        cut(first, 80)
    )
}

// The rule of a firing (its event where it names none), read from its short line, whose columns before it are of fixed width.
fn rule(row: &Indexed) -> &str {
    let from = row
        .l
        .char_indices()
        .nth(41)
        .map_or(row.l.len(), |(at, _)| at);
    let named = row.l[from..].split_whitespace().nth(1).unwrap_or_default();
    named.split_once('/').map_or("", |(_, rule)| rule)
}

// `--count <rule>`: how many of `rows` are of that rule, and with `--of <rule>` how many that is for each hundred of the other's, so that
// a busy day and a quiet one compare.
fn counted(rows: &[Indexed], count: &str, of: Option<&str>) -> String {
    let held = |name: &str| rows.iter().filter(|r| rule(r) == name).count();
    let n = held(count);
    let share = of.map_or_else(String::new, |of| {
        let all = held(of);
        let tenths = n * 1_000 / all.max(1);
        let (whole, tenth) = (tenths / 10, tenths % 10);
        format!(", {whole}.{tenth} for each 100 of the {all} of {of}")
    });
    format!("{n} firing(s) of {count}{share}\n")
}

// The listing: each firing's short line, or with `full` its entry read whole - its cwd, tool, every line of its command and its
// context (an entry gone unreadable since it was indexed keeps its short line).
fn render(dir: &Path, rows: &[Indexed], full: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut unpacked = archive::Unpacked::default();
    for ix in rows {
        let read = |unpacked: &mut archive::Unpacked| match &ix.a {
            None => entry(dir, &ix.n),
            Some(key) => unpacked.entry(dir, key, &ix.n),
        };
        let Some(r) = full.then(|| read(&mut unpacked)).flatten() else {
            out.push(ix.l.clone());
            continue;
        };
        let (head, command) = parts(&r);
        out.push(head);
        out.push(format!(
            "    cwd: {}    tool: {}",
            or_dash(text(&r, "cwd")),
            or_dash(text(&r, "tool"))
        ));
        out.push(format!(
            "    command: {}",
            command.replace('\n', "\n             ")
        ));
        if !r["context"].is_null() && r["context"] != "" {
            out.push(format!("    context: {}", r["context"]));
        }
    }
    out
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}

// PROCESS: GUARD_FIRINGS_LOGGED.census_rates
// `karo-gate measure guard-log [--guard G] [--since D] [--event E] [--count R [--of R]] [--full] [--dir D]`.
pub fn cli(args: &[String], home: &Path) -> crate::Reply {
    let event = flag(args, "--event");
    if event.is_some_and(|e| !EVENTS.contains(&e)) {
        return reply(
            String::new(),
            "guard-log: --event is one of blocked, rewrote, escaped, reminded, passed\n".to_owned(),
            2,
        );
    }
    let dir = flag(args, "--dir").map_or_else(|| home.join(".claude/guard-log"), PathBuf::from);
    let filter = Filter {
        guard: flag(args, "--guard"),
        since: flag(args, "--since"),
        event,
    };
    let rows: Vec<Indexed> = firings(&dir, filter.since)
        .into_iter()
        .filter(|r| filter.matches(r))
        .collect();
    if let Some(count) = flag(args, "--count") {
        let said = counted(&rows, count, flag(args, "--of"));
        return reply(said, String::new(), 0);
    }
    if rows.is_empty() {
        return reply("(no matching firings)\n".to_owned(), String::new(), 0);
    }
    let body = render(&dir, &rows, args.iter().any(|a| a == "--full")).join("\n");
    reply(
        format!("{body}\n{} firing(s)\n", rows.len()),
        String::new(),
        0,
    )
}

mod archive;

pub use archive::each_archived;

#[cfg(test)]
pub mod testkit;

#[cfg(test)]
mod tests;
