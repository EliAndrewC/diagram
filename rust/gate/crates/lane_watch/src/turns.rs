// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.busy_day_said
//
// The coordinating session's turns, counted by local day and by what started each, with the tokens read. Each turn reads the session's
// whole context again, so a day of many wakes costs what the GM meant by "really chatty" (2026-12-24), and nothing counted them. Beside them, the words written to the GM in turns
// they did not start (`words`) and the lines those stand in (`lines`): each text the session wrote, before a command or at the turn's end.
//
// The transcript runs to hundreds of megabytes, so it is read once from its start and after that only where it has grown. The watchdog
// asks for that reading each minute, of a child ([`crate::watchdog::apart`]), and the counts are kept in [`FILE`]:
//
//     {"files": {"<transcript>": {"at": <the offset read to>, "request": "<the last request counted>",
//         "gm": <whether the turn there is the GM's>}},
//      "lines": true,
//      "days": {"2026-12-24": {"tokens": 1, "words": 1, "lines": 1, "turns": {"command": 1}}}}
//
// The status line and `make session-turns` read that file.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use l7r_gate_core::record::bundle::thousands;
use l7r_gate_core::Reply;
use serde_json::{json, Value};

use crate::watchdog::reply;

// The counts' file and the lock of its writers, in the lane's directory.
pub const FILE: &str = "turns.json";
const LOCK: &str = "turns.lock";

// The turns a day may take before the status line says so. 2026-12-18 to 12-22 took 233 to 286 by this count, and the two days the GM
// complained of 529 and 654.
// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.busy_day_said
pub const BAR: u64 = 300;

// How long a count waits for another to end, in seconds: a first reading of a long transcript takes a few.
// PROCESS: GUESS
const WAIT_S: f64 = 30.0;

// The days that `make session-turns` prints where `DAYS=` names none.
// PROCESS: GUESS
const DAYS: usize = 14;

// What starts a turn, as the file names it, and as the table and the status line do.
const CAUSES: [(&str, &str); 8] = [
    ("gm", "GM"),
    ("command", "commands"),
    ("agent", "agents"),
    ("hook", "hooks"),
    ("watchdog", "watchdog"),
    ("session", "other sessions"),
    ("check", "own checks"),
    ("other", "other"),
];

// The local day of a UTC hour (`2026-12-25T12`), as `date` gives it.
pub type Day<'a> = dyn Fn(&str) -> Option<String> + 'a;

// [`Day`] by the machine's `date`.
#[must_use]
pub fn local_day(hour: &str) -> Option<String> {
    let mut c = std::process::Command::new("date");
    let done = l7r_base::spawn::output(c.args(["-d", &format!("{hour}:00Z"), "+%F"])).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    (done.status.success() && !said.is_empty()).then_some(said)
}

fn file(common: &Path) -> PathBuf {
    l7r_base::names::lane_dir(common).join(FILE)
}

// The counts kept under `common`; empty where none are.
fn kept(common: &Path) -> Value {
    std::fs::read_to_string(file(common))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}))
}

// The text of a message's content: the text itself, or its blocks' joined. None where it holds a tool's result, which answers the model
// within a turn.
fn text(content: &Value) -> Option<String> {
    let Some(blocks) = content.as_array() else {
        return Some(content.as_str().unwrap_or_default().to_owned());
    };
    if blocks.iter().any(|b| b["type"] == "tool_result") {
        return None;
    }
    Some(blocks.iter().filter_map(|b| b["text"].as_str()).collect())
}

// What started the turn that the `user` record `r` opens; none for a record that opens none: a tool's result, the summary after a
// compaction, or what a local command printed.
fn cause(r: &Value) -> Option<&'static str> {
    let said = text(&r["message"]["content"])?;
    match r["origin"]["kind"].as_str() {
        Some("human") => return Some("gm"),
        Some("peer") => return Some("session"),
        _ => {}
    }
    if r["scheduledTaskId"].is_string() {
        return Some("check");
    }
    if said.starts_with("<task-notification>") {
        return Some(notified(&said));
    }
    // a Stop that a hook held: the model goes on
    if said.starts_with("Stop hook feedback:") {
        return Some("hook");
    }
    // anything else that the harness itself sent
    (r["promptSource"] == "system").then_some("other")
}

// Which notice `said` is: a hook's that woke the session, the watchdog's told apart, or the end of an agent, whose id is `a` and 16
// digits, or of a background command.
fn notified(said: &str) -> &'static str {
    if said.contains("<summary>Stop hook feedback</summary>") {
        return if said.contains(": watchdog: ") {
            "watchdog"
        } else {
            "hook"
        };
    }
    let id = said
        .split_once("<task-id>")
        .and_then(|(_, rest)| rest.split_once('<'))
        .map_or("", |(id, _)| id);
    if id.len() == 17 && id.starts_with('a') {
        "agent"
    } else {
        "command"
    }
}

// The tokens that request `r` read: cached, written to the cache, and fresh.
fn tokens(r: &Value) -> u64 {
    let usage = &r["message"]["usage"];
    [
        "cache_read_input_tokens",
        "cache_creation_input_tokens",
        "input_tokens",
    ]
    .iter()
    .filter_map(|k| usage[k].as_u64())
    .sum()
}

// The words and the lines of what `r`, a record of the session's, wrote to the GM: its blocks of text, no thinking and no call of a tool.
// A block is a line, whatever its length; one with no letter or digit, as the lone `.` that ends a silent turn, is none.
fn wrote(r: &Value) -> (u64, u64) {
    let blocks = r["message"]["content"].as_array();
    blocks
        .into_iter()
        .flatten()
        .filter_map(|b| b["text"].as_str())
        .filter(|t| t.contains(char::is_alphanumeric))
        .fold((0, 0), |(words, lines), t| {
            (words + t.split_whitespace().count() as u64, lines + 1)
        })
}

// Whether the GM has the turn after `r`, whose cause is `by`; none where `r` changes nothing. They have one that they start, and any that
// they write into while it runs. A Stop that a hook held goes on with the turn it held.
fn theirs(r: &Value, by: Option<&str>) -> Option<bool> {
    let queued = &r["attachment"];
    if queued["type"] == "queued_command" && queued["origin"]["kind"] == "human" {
        return Some(true);
    }
    let held = by == Some("hook") && r["origin"]["kind"].is_null();
    by.filter(|_| !held).map(|c| c == "gm")
}

// `n` added to the count `at`, which is made where it is missing.
fn add(at: &mut Value, n: u64) {
    *at = json!(at.as_u64().unwrap_or(0) + n);
}

// How far a transcript is read: to which offset, the last request counted, and whether the turn there is the GM's. One kept before that was
// read is taken as theirs, so that no word is laid to the session wrongly.
struct Place {
    at: u64,
    request: String,
    gm: bool,
}

impl Place {
    fn of(kept: &Value) -> Self {
        Self {
            at: kept["at"].as_u64().unwrap_or(0),
            request: kept["request"].as_str().unwrap_or_default().to_owned(),
            gm: kept["gm"].as_bool().unwrap_or(true),
        }
    }

    // What `r` adds to its day, by the count's name; none where it adds nothing.
    fn adds(&mut self, r: &Value) -> Option<(Option<&'static str>, u64, (u64, u64))> {
        let by = (r["type"] == "user").then(|| cause(r)).flatten();
        self.gm = theirs(r, by).unwrap_or(self.gm);
        if r["type"] != "assistant" {
            return by.map(|c| (Some(c), 0, (0, 0)));
        }
        // a request's reply fills a line for each of its blocks, each with the request's usage
        let read = if r["requestId"] == self.request.as_str() {
            0
        } else {
            r["requestId"]
                .as_str()
                .unwrap_or_default()
                .clone_into(&mut self.request);
            tokens(r)
        };
        Some((None, read, if self.gm { (0, 0) } else { wrote(r) }))
    }
}

// The records that `transcript` has gained since `state` was last kept, counted into it. A last line not yet ended is left for the next
// reading.
fn gained(state: &mut Value, transcript: &Path, day: &Day) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("turns: {} not read: {e}", transcript.display());
    let name = transcript.display().to_string();
    let mut place = Place::of(&state["files"][&name]);
    let mut lines = BufReader::new(std::fs::File::open(transcript).map_err(failed)?);
    lines.seek(SeekFrom::Start(place.at)).map_err(failed)?;
    let mut days: HashMap<String, String> = HashMap::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = lines.read_until(b'\n', &mut line).map_err(failed)?;
        if line.last() != Some(&b'\n') {
            break;
        }
        place.at += read as u64;
        let Ok(r) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        if r["isSidechain"] == true {
            continue;
        }
        let Some(hour) = r["timestamp"].as_str().and_then(|t| t.get(..13)) else {
            continue;
        };
        let Some((by, read, (words, lines))) = place.adds(&r) else {
            continue;
        };
        if !days.contains_key(hour) {
            let local = day(hour).ok_or_else(|| format!("turns: `date` did not read {hour}"))?;
            days.insert(hour.to_owned(), local);
        }
        let today = &mut state["days"][&days[hour]];
        if let Some(c) = by {
            add(&mut today["turns"][c], 1);
        }
        add(&mut today["tokens"], read);
        add(&mut today["words"], words);
        add(&mut today["lines"], lines);
    }
    state["files"][&name] = json!({"at": place.at, "request": place.request, "gm": place.gm});
    Ok(())
}

// `state` with the words and the lines counted too: counts kept before the lines were are made again, so that the days before the prompt's
// line and its later words can be set against those after them. Where a transcript is gone its days could not be made again, and all stand as they are.
fn whole(mut state: Value, day: &Day) -> Result<Value, String> {
    if state["lines"] == true {
        return Ok(state);
    }
    let files = state["files"].as_object();
    let read: Vec<PathBuf> = files.into_iter().flatten().map(|(f, _)| f.into()).collect();
    if !read.is_empty() && read.iter().all(|f| f.is_file()) {
        state = json!({});
        for f in &read {
            gained(&mut state, f, day)?;
        }
    }
    state["lines"] = json!(true);
    Ok(state)
}

// Counts what `transcript` has gained into the counts under `common`.
//
// # Errors
// Another count that does not end, a transcript or a time that does not read, or counts that could not be written. Nothing is kept
// then, so the next reading counts the same lines.
pub fn count(common: &Path, transcript: &Path, day: &Day) -> Result<(), String> {
    let lock = l7r_base::names::lane_dir(common).join(LOCK);
    let _held = l7r_base::tool::flock_within(&lock, WAIT_S)
        .map_err(|e| format!("turns: {} not locked: {e}", lock.display()))?
        .ok_or("turns: another count goes on")?;
    let mut state = whole(kept(common), day)?;
    gained(&mut state, transcript, day)?;
    let (at, new) = (file(common), file(common).with_extension("new"));
    std::fs::write(&new, state.to_string())
        .and_then(|()| std::fs::rename(&new, &at))
        .map_err(|e| format!("turns: {} not written: {e}", at.display()))
}

// The turns of a day `d` of the counts, together.
fn total(d: &Value) -> u64 {
    CAUSES
        .iter()
        .filter_map(|(c, _)| d["turns"][c].as_u64())
        .sum()
}

// A day past the bar: its turns, and its three largest causes, as `213 commands`.
#[derive(Debug, PartialEq, Eq)]
pub struct Busy {
    pub turns: u64,
    pub causes: Vec<String>,
}

// The local day `day` as the counts under `common` have it, where it is past [`BAR`].
#[must_use]
pub fn busy(common: &Path, day: &str) -> Option<Busy> {
    let d = &kept(common)["days"][day];
    let turns = total(d);
    if turns <= BAR {
        return None;
    }
    let mut by: Vec<(u64, &str)> = CAUSES
        .iter()
        .filter_map(|(c, said)| Some((d["turns"][c].as_u64()?, *said)))
        .collect();
    by.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    let causes = by.iter().take(3).map(|(n, c)| format!("{n} {c}")).collect();
    Some(Busy { turns, causes })
}

// The last `last` days of the counts `state` as a table, a row a day.
fn table(state: &Value, last: usize) -> String {
    let mut out = format!("{:<10}  {:>5}", "day", "turns");
    for (_, said) in CAUSES {
        let _ = write!(out, "  {said:>8}");
    }
    let _ = writeln!(
        out,
        "  {:>13}  {:>13}  {:>13}",
        "tokens read", "words unasked", "lines unasked"
    );
    let none = serde_json::Map::new();
    let mut days: Vec<(&String, &Value)> =
        state["days"].as_object().unwrap_or(&none).iter().collect();
    days.sort_by_key(|(day, _)| *day);
    for (day, d) in &days[days.len().saturating_sub(last)..] {
        let turns = total(d);
        let _ = write!(out, "{day:<10}  {turns:>5}");
        for (c, said) in CAUSES {
            let n = d["turns"][c].as_u64().unwrap_or(0);
            let _ = write!(out, "  {n:>w$}", w = said.len().max(8));
        }
        let read = usize::try_from(d["tokens"].as_u64().unwrap_or(0)).unwrap_or(usize::MAX);
        let of = |k: &str| {
            d[k].as_u64().map_or("-".to_owned(), |n| {
                thousands(usize::try_from(n).unwrap_or(usize::MAX))
            })
        };
        let (words, lines) = (of("words"), of("lines"));
        let past = if turns > BAR {
            format!("  over {BAR}")
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "  {:>13}  {words:>13}  {lines:>13}{past}",
            thousands(read)
        );
    }
    out
}

// `l7r-gate lane watchdog turns` (`make session-turns [DAYS=<n>]`): the counts brought up to date from `transcript`, the asking
// session's own where it has one, and printed.
#[must_use]
pub fn cli(common: &Path, transcript: Option<&Path>, days: Option<&str>, day: &Day) -> Reply {
    let given = days.map(str::trim).filter(|d| !d.is_empty());
    let Some(last) = given.map_or(Some(DAYS), |d| d.parse().ok().filter(|n| *n > 0)) else {
        let said = format!(
            "session-turns: DAYS={} is no number of days, 1 or more\n",
            given.unwrap_or_default()
        );
        return reply(String::new(), said, 2);
    };
    // a builder's transcript or a hand session's is not the coordinator's: only one already counted is read again
    let known = kept(common);
    let own = transcript.filter(|t| known["files"][t.display().to_string()].is_object());
    if let Some(Err(e)) = own.map(|t| count(common, t, day)) {
        return reply(String::new(), format!("{e}\n"), 1);
    }
    reply(table(&kept(common), last), String::new(), 0)
}

#[cfg(test)]
mod tests;
