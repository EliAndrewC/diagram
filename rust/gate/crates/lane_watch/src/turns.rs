// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.busy_day_said
//
// The coordinating session's turns, counted by local day and by what started each, with the tokens read. Each turn reads the session's
// whole context again, so a day of many wakes costs what the GM meant by "really chatty" (2026-12-24), and nothing counted them. Beside them, the words written to the GM in turns
// they did not start (`words`) and the lines those stand in (`lines`): each text the session wrote, before a command or at the turn's end.
// And of those turns, the ones that ended with nothing to tell, by what started each (`quiet`): a wake that asked nothing. Those that said
// so by a lone mark (`marks`) showed the GM a message with nothing in it (2026-12-25, S1532).
//
// `spoke` is the turns that showed the GM any text. From 2026-12-25 to 2026-12-28 (S1588, S2284) they were shown only the marked messages of
// such a turn (`karo_lane_facts::shown`), which its prompt's line says in the transcript: there the others are counted apart (`held`).
//
// Beside them the commands it ran, by the hour (`hours`): with the turns the GM did not start they are the day's two rates ([`pace`]), and
// an ended day past either's line waits to be filed as a task ([`karo_lane_facts::busy_day`]).
//
// The transcript runs to hundreds of megabytes, so it is read once from its start and after that only where it has grown. The watchdog
// asks for that reading each minute, of a child ([`crate::watchdog::apart`]), and the counts are kept in [`FILE`]:
//
//     {"files": {"<transcript>": {"at": <the offset read to>, "request": "<the last request counted>",
//         "gm": <whether the turn there is the GM's>, "by": "<what started it, where it is not>", "end": "<how it stands, [`End`]>",
//         "held": <whether that turn's texts are held back>, "spoke": <whether it showed one>}},
//      "ends": true, "hours": true, "judged": true,
//      "days": {"2026-12-24": {"tokens": 1, "words": 1, "lines": 1, "turns": {"command": 1}, "quiet": {"command": 1}, "marks": 1,
//         "spoke": 1, "held": 1, "needed": 1, "needless": 1, "hours": {"2026-12-24T15": <the tool calls of that UTC hour>}}}}
//
// The status line and `make session-turns` read that file.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use karo_gate_core::record::bundle::thousands;
use karo_gate_core::Reply;
use karo_lane::lane_wake::watchdog::NEWS;
use karo_lane_facts::{busy_day, knobs, shown};
use serde_json::{json, Value};

use crate::watchdog::reply;

pub mod drawn;
pub mod screen;

// The counts' file and the lock of its writers, in the lane's directory.
pub use karo_lane_facts::turns::FILE;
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
const CAUSES: &[(&str, &str)] = &[
    ("gm", "GM"),
    ("command", "commands"),
    ("agent", "agents"),
    ("hook", "hooks"),
    ("watchdog", "watchdog"),
    ("news", "news"),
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
    let done = karo_os::spawn::output(c.args(["-d", &format!("{hour}:00Z"), "+%F"])).ok()?;
    let said = String::from_utf8_lossy(&done.stdout).trim().to_owned();
    (done.status.success() && !said.is_empty()).then_some(said)
}

fn file(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join(FILE)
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

// Which notice `said` is: a hook's that woke the session, the watchdog's told apart and, of those, the ones that bring the GM news, or the end of an agent, whose id is `a` and 16
// digits, or of a background command.
fn notified(said: &str) -> &'static str {
    if said.contains("<summary>Stop hook feedback</summary>") {
        return if said.contains(NEWS) {
            "news"
        } else if said.contains(": watchdog: ") {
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
// A block is a line, whatever its length; one with no letter or digit is none, and [`Place::quiet`] counts it. Where the turn's texts are
// `held`, those under a mark alone; the last count is the texts not shown. A verdict on a wake is neither, and [`judged`] counts it.
fn wrote(r: &Value, held: bool) -> (u64, u64, u64) {
    let blocks = r["message"]["content"].as_array();
    blocks
        .into_iter()
        .flatten()
        .filter_map(|b| b["text"].as_str())
        .filter(|t| t.contains(char::is_alphanumeric))
        .fold((0, 0, 0), |(words, lines, unshown), t| {
            if held && shown::verdict(t).is_some() {
                return (words, lines, unshown);
            }
            if held && !shown::marked(t) {
                return (words, lines, unshown + 1);
            }
            let more = t.split_whitespace().count() as u64;
            (words + more, lines + 1, unshown)
        })
}

// The verdicts on a hook's wake that `r`, a record of the session's, gives: needed, and not, a text's first on whichever line it stands.
fn judged(r: &Value) -> [u64; 2] {
    let blocks = r["message"]["content"].as_array();
    let said = blocks
        .into_iter()
        .flatten()
        .filter_map(|b| b["text"].as_str());
    said.filter_map(shown::verdict_within)
        .fold([0, 0], |[yes, no], v| {
            let needless = u64::from(v.starts_with("NOT"));
            [yes + 1 - needless, no + needless]
        })
}

// The tools that `r`, a record of the session's, calls.
fn commands(r: &Value) -> u64 {
    let blocks = r["message"]["content"].as_array();
    let calls = blocks.into_iter().flatten();
    calls.filter(|b| b["type"] == "tool_use").count() as u64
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

// Whether `r` is the prompt's line that says the turn's texts are held back.
fn holds(r: &Value) -> bool {
    r["attachment"]["hookEvent"] == "UserPromptSubmit"
        && ["/content", "/stdout", "/content/0"]
            .iter()
            .filter_map(|k| r["attachment"].pointer(k)?.as_str())
            .any(|said| said.contains(shown::HELD_WORDS))
}

// `n` added to the count `at`, which is made where it is missing.
fn add(at: &mut Value, n: u64) {
    *at = json!(at.as_u64().unwrap_or(0) + n);
}

// The words that a line saying only that there is nothing to tell is made of, after its `nothing`.
const EMPTY: [&str; 18] = [
    "new", "needed", "owed", "else", "is", "to", "tell", "report", "say", "for", "from", "you",
    "yet", "now", "right", "here", "at", "all",
];

// Whether `said` is a line that says in words that there is nothing to tell (`Nothing for you yet.`, `Nothing new for you.`), the
// forms the session's transcript held to 2026-12-25, or is one word (`Noted.`), as the prompt's line asks such a turn to end.
fn says_nothing(said: &str) -> bool {
    let said = said.to_lowercase();
    let mut words = said
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty());
    match words.next() {
        Some("nothing") => words.all(|w| EMPTY.contains(&w)),
        Some(_) => words.next().is_none(),
        None => false,
    }
}

// How a turn's last request stands: nothing to judge by yet, or a command still to be answered; ended with no text, or with a line that
// says there is nothing to tell; with a text that holds no letter or digit; or with news.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Open,
    Silent,
    Mark,
    Told,
}

const ENDS: [(End, &str); 4] = [
    (End::Open, ""),
    (End::Silent, "silent"),
    (End::Mark, "mark"),
    (End::Told, "told"),
];

impl End {
    // The end after the session's record `r`, one block of a request or several. A text that is `held` back from the GM tells them nothing.
    fn after(self, r: &Value, held: bool) -> Self {
        let empty = |t: &str| says_nothing(t) || (held && !shown::marked(t));
        let blocks = r["message"]["content"].as_array();
        let ended = r["message"]["stop_reason"] == "end_turn";
        blocks.into_iter().flatten().fold(self, |end, b| {
            match (b["type"].as_str(), b["text"].as_str()) {
                (Some("tool_use"), _) => Self::Open,
                (_, Some(t)) if t.contains(char::is_alphanumeric) && !empty(t) => Self::Told,
                (_, Some(t)) if end != Self::Told && t.contains(char::is_alphanumeric) => {
                    Self::Silent
                }
                (_, Some(_)) if end != Self::Told => Self::Mark,
                _ if ended && end == Self::Open => Self::Silent,
                _ => end,
            }
        })
    }
}

// What one record adds to its day: the turn it opens, by its cause, or the tokens its request read and its texts in a turn the GM did not
// start - those shown, those held back, and whether it is the turn's first shown.
#[derive(Default)]
struct Added {
    by: Option<&'static str>,
    tokens: u64,
    words: u64,
    lines: u64,
    held: u64,
    spoke: u64,
    judged: [u64; 2],
    commands: u64,
}

// How far a transcript is read: to which offset, the last request counted, whether the turn there is the GM's, and where it is not, what
// started it and how it stands. One kept before that was read is taken as theirs, so that no word is laid to the session wrongly.
struct Place {
    at: u64,
    request: String,
    gm: bool,
    by: String,
    end: End,
    held: bool,
    spoke: bool,
}

impl Place {
    fn of(kept: &Value) -> Self {
        Self {
            at: kept["at"].as_u64().unwrap_or(0),
            request: kept["request"].as_str().unwrap_or_default().to_owned(),
            gm: kept["gm"].as_bool().unwrap_or(true),
            by: kept["by"].as_str().unwrap_or_default().to_owned(),
            end: ENDS
                .into_iter()
                .find(|(_, said)| kept["end"] == *said)
                .map_or(End::Open, |(end, _)| end),
            held: kept["held"] == true,
            spoke: kept["spoke"] == true,
        }
    }

    // The place as the file keeps it.
    fn kept(&self) -> Value {
        let end = ENDS.iter().find(|(e, _)| *e == self.end).map(|(_, s)| *s);
        json!({"at": self.at, "request": self.request, "gm": self.gm, "by": self.by, "end": end,
            "held": self.held, "spoke": self.spoke})
    }

    // What started the turn that `r` ends, where it ended with nothing to tell and the GM neither started it nor wrote into it, and
    // whether it left a lone mark; none for any other record. A turn ends at the harness's own mark, or where another one opens: one that
    // a held Stop sends on has the hook for its cause, as in the count of turns.
    fn quiet(&mut self, r: &Value) -> Option<(String, bool)> {
        let opens = (r["type"] == "user").then(|| cause(r)).flatten();
        let ended = (opens.is_some() || r["subtype"] == "turn_duration")
            .then(|| (self.by.clone(), self.end))
            .filter(|(by, end)| !by.is_empty() && matches!(end, End::Silent | End::Mark));
        if opens.is_some() || ended.is_some() || theirs(r, None) == Some(true) {
            let by = opens.filter(|c| *c != "gm").unwrap_or_default();
            (self.by, self.end) = (by.to_owned(), End::Open);
        } else if r["type"] == "assistant" {
            self.end = self.end.after(r, self.held);
        }
        ended.map(|(by, end)| (by, end == End::Mark))
    }

    // What `r` adds to its day; none where it adds nothing.
    fn adds(&mut self, r: &Value) -> Option<Added> {
        let by = (r["type"] == "user").then(|| cause(r)).flatten();
        if let Some(gm) = theirs(r, by) {
            self.gm = gm;
            (self.held, self.spoke) = (false, false);
        }
        self.held |= holds(r);
        if r["type"] != "assistant" {
            return by.map(|c| Added {
                by: Some(c),
                ..Added::default()
            });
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
        let (words, lines, held) = if self.gm {
            (0, 0, 0)
        } else {
            wrote(r, self.held)
        };
        let spoke = lines > 0 && !self.spoke;
        self.spoke |= spoke;
        Some(Added {
            by: None,
            tokens: read,
            words,
            lines,
            held,
            spoke: u64::from(spoke),
            judged: if self.gm { [0, 0] } else { judged(r) },
            commands: commands(r),
        })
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
        let quiet = place.quiet(&r);
        let added = place.adds(&r);
        if quiet.is_none() && added.is_none() {
            continue;
        }
        let new = added.unwrap_or_default();
        if !days.contains_key(hour) {
            let local = day(hour).ok_or_else(|| format!("turns: `date` did not read {hour}"))?;
            days.insert(hour.to_owned(), local);
        }
        let today = &mut state["days"][&days[hour]];
        if let Some(c) = new.by {
            add(&mut today["turns"][c], 1);
        }
        for (name, n) in [
            ("tokens", new.tokens),
            ("words", new.words),
            ("lines", new.lines),
            ("spoke", new.spoke),
            ("held", new.held),
        ] {
            add(&mut today[name], n);
        }
        // most records give none, and a day with none says nothing of them
        for (name, n) in ["needed", "needless"].into_iter().zip(new.judged) {
            if n > 0 {
                add(&mut today[name], n);
            }
        }
        add(&mut today["hours"][hour], new.commands);
        if let Some((by, mark)) = quiet {
            add(&mut today["quiet"][by], 1);
            add(&mut today["marks"], u64::from(mark));
        }
    }
    state["files"][&name] = place.kept();
    Ok(())
}

// What the kept counts say they hold: the quiet ends, the commands, and the verdicts that stand below a text's first line.
const WHOLE: [&str; 3] = ["ends", "hours", "judged"];

// `state` with the words, the lines and what [`WHOLE`] names counted too: counts kept before the last of them was are made again, so that the days before
// a change of the prompt's line can be set against those after it. Where a transcript is gone its days could not be made again, and all stand as they are.
fn whole(mut state: Value, day: &Day) -> Result<Value, String> {
    if WHOLE.iter().all(|k| state[k] == true) {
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
    for k in WHOLE {
        state[k] = json!(true);
    }
    Ok(state)
}

// Counts what `transcript` has gained into the counts under `common`.
//
// # Errors
// Another count that does not end, a transcript or a time that does not read, or counts that could not be written. Nothing is kept
// then, so the next reading counts the same lines.
pub fn count(common: &Path, transcript: &Path, day: &Day) -> Result<(), String> {
    let lock = karo_text::names::lane_dir(common).join(LOCK);
    let _held = karo_os::tool::flock_within(&lock, WAIT_S)
        .map_err(|e| format!("turns: {} not locked: {e}", lock.display()))?
        .ok_or("turns: another count goes on")?;
    let mut state = whole(kept(common), day)?;
    let before = newest(&state);
    gained(&mut state, transcript, day)?;
    let (at, new) = (file(common), file(common).with_extension("new"));
    std::fs::write(&new, state.to_string())
        .and_then(|()| std::fs::rename(&new, &at))
        .map_err(|e| format!("turns: {} not written: {e}", at.display()))?;
    // a day has ended: its figure waits for the GM's next prompt, since a wake of its own would be one turn more
    if let Some(day) = before.filter(|d| newest(&state).as_ref() != Some(d)) {
        shown::day_ended(common, &spoke_line(&state, &day));
        past(common, &state, &day)?;
    }
    Ok(())
}

// The settings an ended day is held to, an hour's turns that the GM did not start and an hour's commands, and each where it does not read.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed
const LINES: [(&str, usize); 2] = [
    ("coordinator-wakes-hour", 4),
    ("coordinator-commands-hour", 80),
];

// The turns of the day `d` that neither the GM nor news for them started, its commands, and the hours it was at work; none for a day whose hours were never
// counted.
fn pace(d: &Value) -> Option<[u64; 3]> {
    let hours = d["hours"].as_object().filter(|h| !h.is_empty())?;
    let commands = hours.values().filter_map(Value::as_u64).sum();
    let news = d["turns"]["news"].as_u64().unwrap_or(0);
    Some([
        unasked(d).saturating_sub(news),
        commands,
        hours.len() as u64,
    ])
}

// Keeps the ended day `day` to be filed where it is past either of [`LINES`].
//
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed
fn past(common: &Path, state: &Value, day: &str) -> Result<(), String> {
    let Some([wakes, commands, hours]) = pace(&state["days"][day]) else {
        return Ok(());
    };
    let [most_wakes, most_commands] =
        LINES.map(|(knob, unread)| knobs::count(common, knob, unread) as u64);
    if wakes <= most_wakes * hours && commands <= most_commands * hours {
        return Ok(());
    }
    let said = format!(
        "was woken {} times an hour by neither the GM nor news for them and ran {} commands an hour (the lines: {most_wakes} and {most_commands})",
        rate(wakes, hours),
        rate(commands, hours)
    );
    let figures = format!("```\n{}```\n", pace_table(state, DAYS));
    busy_day::keep(common, day, &said, &figures).map_err(|e| format!("turns: {day} not kept: {e}"))
}

// `n` an hour over `hours`, to one decimal.
fn rate(n: u64, hours: u64) -> String {
    let tenths = (n * 10 + hours / 2) / hours.max(1);
    format!("{}.{}", tenths / 10, tenths % 10)
}

// The turns of the day `d` that the GM did not start.
fn unasked(d: &Value) -> u64 {
    total(&d["turns"]).saturating_sub(d["turns"]["gm"].as_u64().unwrap_or(0))
}

// The last `last` days' two rates, and what woke the session by cause; nothing where no day's hours are counted.
fn pace_table(state: &Value, last: usize) -> String {
    let days = lately(state, last);
    let mut rows = days.iter().filter_map(|(day, d)| {
        let [wakes, commands, hours] = pace(d)?;
        Some(format!(
            "{day:<10}  {hours:>5}  {wakes:>5}  {:>7}  {commands:>8}  {:>7}{}\n",
            rate(wakes, hours),
            rate(commands, hours),
            cells(&d["turns"])
        ))
    });
    let Some(first) = rows.next() else {
        return String::new();
    };
    format!(
        "{:<10}  {:>5}  {:>5}  {:>7}  {:>8}  {:>7}{}\n{first}{}",
        "day",
        "hours",
        "wakes",
        "an hour",
        "commands",
        "an hour",
        causes(),
        rows.collect::<String>()
    )
}

// The last day that the counts `state` hold.
fn newest(state: &Value) -> Option<String> {
    lately(state, 1).first().map(|(day, _)| (*day).clone())
}

// The turns that the counts `by` of each cause hold, together.
fn total(by: &Value) -> u64 {
    CAUSES.iter().filter_map(|(c, _)| by[c].as_u64()).sum()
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
    let turns = total(&d["turns"]);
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

// The last `last` days of the counts `state`, in the days' order.
fn lately(state: &Value, last: usize) -> Vec<(&String, &Value)> {
    let mut days: Vec<_> = state["days"].as_object().into_iter().flatten().collect();
    days.sort_by_key(|(day, _)| *day);
    days.split_off(days.len().saturating_sub(last))
}

// The counts `by` of each cause, as cells of a row.
fn cells(by: &Value) -> String {
    CAUSES.iter().fold(String::new(), |mut row, (c, said)| {
        let n = by[c].as_u64().unwrap_or(0);
        let _ = write!(row, "  {n:>w$}", w = said.len().max(8));
        row
    })
}

// The names of the causes, over their cells.
fn causes() -> String {
    CAUSES.iter().fold(String::new(), |mut row, (_, said)| {
        let _ = write!(row, "  {said:>8}");
        row
    })
}

// The last `last` days of the counts `state` as a table, a row a day.
fn table(state: &Value, last: usize) -> String {
    let mut out = format!(
        "{:<10}  {:>5}{}  {:>13}  {:>13}  {:>13}\n",
        "day",
        "turns",
        causes(),
        "tokens read",
        "words unasked",
        "lines unasked"
    );
    for (day, d) in lately(state, last) {
        let turns = total(&d["turns"]);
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
            "{day:<10}  {turns:>5}{}  {:>13}  {words:>13}  {lines:>13}{past}",
            cells(&d["turns"]),
            thousands(read)
        );
    }
    out
}

// How many turns the GM did not start the day `day` had by the counts `state`, how many of them showed the GM a text, and the words of
// those; nothing where the day has none counted. A day counted in part before the turns that spoke were says so by `-`.
fn spoke_line(state: &Value, day: &str) -> String {
    let d = &state["days"][day];
    let unasked = unasked(d);
    if unasked == 0 {
        return String::new();
    }
    let of = |k: &str| d[k].as_u64().map_or("-".to_owned(), |n| n.to_string());
    let judged = |k: &str| d[k].as_u64().unwrap_or(0);
    let wakes = match (judged("needed"), judged("needless")) {
        (0, 0) => String::new(),
        (yes, no) => format!("; a hook's wakes, by the session's own word: {yes} needed, {no} not"),
    };
    // none has been held since 2026-12-28
    let held = d["held"].as_u64().filter(|n| *n > 0);
    let held = held.map_or(String::new(), |n| format!(", {n} texts held back"));
    format!(
        "turns the GM did not start, {day}: {unasked}, {} of them showed the GM a text ({} words in all){held}{wakes}\n",
        of("spoke"),
        of("words")
    )
}

// The same days' turns that ended with nothing to tell, by what woke them; nothing where no day is counted.
fn quiet_table(state: &Value, last: usize) -> String {
    let days = lately(state, last);
    if days.is_empty() {
        return String::new();
    }
    let mut out = format!(
        "\nturns the GM did not start that ended with nothing to tell, by what woke them\n{:<10}  {:>5}{}  {:>14}\n",
        "day",
        "turns",
        causes(),
        "by a lone mark"
    );
    for (day, d) in days {
        let _ = writeln!(
            out,
            "{day:<10}  {:>5}{}  {:>14}",
            total(&d["quiet"]),
            cells(&d["quiet"]),
            d["marks"].as_u64().unwrap_or(0)
        );
    }
    out
}

// `karo-gate lane watchdog turns` (`make session-turns [DAYS=<n>]`): the counts brought up to date from `transcript`, the asking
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
    let state = kept(common);
    let spoke: String = lately(&state, last)
        .iter()
        .map(|(day, _)| spoke_line(&state, day))
        .collect();
    let gap = |part: &str| if part.is_empty() { "" } else { "\n" };
    let pace = pace_table(&state, last);
    let said = table(&state, last)
        + &quiet_table(&state, last)
        + gap(&spoke)
        + &spoke
        + gap(&pace)
        + &pace;
    reply(said, String::new(), 0)
}

#[cfg(test)]
mod tests;
