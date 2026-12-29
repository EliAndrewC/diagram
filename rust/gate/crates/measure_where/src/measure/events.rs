// The events a feature's report reads: the lines of the feature's event log, and the rows of any transcript named, deduplicated and in
// time order. The log stands in the root's git common directory, which every tree writes to ([`event_logs`]). With them stand the small
// readings of a JSON value, a time or a number that the reports share.
//
// The conversions follow Python's rules (what counts as true, how a number is rounded, which times parse), since that is how the reports'
// tables are defined. Where a report cannot do without a key or a time, a missing or unreadable one is an error and not a skipped line.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use karo_event_log::guards::event_log_hooks::read::{from_transcript, read_jsonl, universal};
use karo_os::iso;
use karo_os::log::civil;
use karo_text::py_text::{repr, strip};
use serde_json::{Map, Value};

pub use karo_gate_core::cohort::truthy;
pub use karo_gate_core::record::bundle::{head, py_str};

mod box_log;
mod kept_lines;
mod packed;
mod stored;
pub use box_log::box_log;
pub use packed::{Event, Word};
pub use stored::{Lines, Stored, Stretch, Writing};

// The text of an error, worded as a Python exception: `KeyError: 'ev'`.
pub type Raised = String;

// A gap between two events longer than this means the session was left alone, and is counted apart.
pub const IDLE_CAP_S: f64 = 3600.0;

// Compiles a pattern written in this source, which therefore cannot fail.
#[must_use]
pub fn re(pattern: &str) -> fancy_regex::Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// The value of `key`, [`Value::Null`] where it is missing.
#[must_use]
pub fn get(e: &Event, key: &str) -> Value {
    e.get(key).unwrap_or_default()
}

// The value of `key` as text; a missing one reads `None`.
#[must_use]
pub fn s(e: &Event, key: &str) -> String {
    match get(e, key) {
        Value::String(t) => t,
        v => py_str(&v),
    }
}

// The value of `key` as text, empty where it is missing or false.
#[must_use]
pub fn or_s(e: &Event, key: &str) -> String {
    match get(e, key) {
        Value::String(t) => t,
        v => or_text(&v, ""),
    }
}

// [`or_s`] of a JSON object that is no event.
#[must_use]
pub fn field(fields: &Map<String, Value>, key: &str) -> String {
    or_text(fields.get(key).unwrap_or(&Value::Null), "")
}

// `v` as text, or `default` where `v` is false in Python's sense: null, false, 0, or an empty text, list or object.
#[must_use]
pub fn or_text(v: &Value, default: &str) -> String {
    if truthy(v) {
        py_str(v)
    } else {
        default.to_owned()
    }
}

// Whether the value of `key` is true in Python's sense.
#[must_use]
pub fn on(e: &Event, key: &str) -> bool {
    truthy(&get(e, key))
}

#[must_use]
pub fn is(e: &Event, key: &str, text: &str) -> bool {
    e.is(key, text)
}

// The value of `key`, for a reader that cannot do without it.
//
// # Errors
//
// The key is missing.
pub fn need(e: &Event, key: &str) -> Result<Value, Raised> {
    e.get(key).ok_or_else(|| format!("KeyError: {}", repr(key)))
}

// A time's seconds since the epoch. A time that names no zone is read as the machine's local time.
//
// # Errors
//
// `text` is no ISO time.
pub fn ts(text: &str) -> Result<f64, Raised> {
    let text = text.replace('Z', "+00:00");
    let bad = || format!("ValueError: Invalid isoformat string: {}", repr(&text));
    let (moment, zone) = iso::moment(&text).ok_or_else(bad)?;
    match zone {
        #[expect(
            clippy::cast_precision_loss,
            reason = "microseconds since the epoch, inside f64's exact range"
        )]
        Some(offset) => Ok((moment - offset) as f64 / 1e6),
        None => iso::parse(&text).ok_or_else(bad),
    }
}

// The event's time in seconds since the epoch.
//
// # Errors
//
// The event has no `t`, or one that is no text or no ISO time.
pub fn t_of(e: &Event) -> Result<f64, Raised> {
    if let Some(at) = e.seconds("t") {
        return Ok(at);
    }
    match need(e, "t")? {
        Value::String(t) => ts(&t),
        _ => Err("AttributeError: an event's time is no text".to_owned()),
    }
}

// The components of a path, the empty ones and `.` left out.
#[must_use]
pub fn py_path_parts(text: &str) -> Vec<String> {
    text.split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .map(str::to_owned)
        .collect()
}

// A time in any zone as `YYYY-MM-DDTHH:MM:SSZ`.
//
// # Errors
//
// `iso` is no ISO time.
pub fn iso_utc(iso: &str) -> Result<String, Raised> {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "seconds since the epoch, after it"
    )]
    let secs = ts(iso)?.floor().max(0.0) as u64;
    let (y, mo, d, h, mi, sec) = civil(secs);
    Ok(format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}Z"))
}

// The event's time as text, empty where it has none; [`load_all`] keeps no such event.
#[must_use]
pub fn t_text(e: &Event) -> String {
    match get(e, "t") {
        Value::String(t) => t,
        _ => String::new(),
    }
}

// `x` with `n` decimals. The exact binary value is what is rounded, so 0.125 becomes 0.12 and 2.675 becomes 2.67.
#[must_use]
pub fn fixed(x: f64, n: usize) -> String {
    format!("{x:.n$}")
}

// A duration as `N min`, or as `H h MM min` from an hour up; half a minute goes to the even minute.
#[must_use]
pub fn hm(seconds: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Python's round() of a duration in minutes"
    )]
    let m = (seconds / 60.0).round_ties_even() as i64;
    if m >= 60 {
        format!("{} h {:02} min", m.div_euclid(60), m.rem_euclid(60))
    } else {
        format!("{m} min")
    }
}

// A time of day, `HH:MM` in UTC. The fraction is rounded to whole microseconds first, so that a sum a hair below a minute, by float error
// alone, reads as that minute.
#[must_use]
pub fn hhmm(t: f64) -> String {
    let mut whole = t.trunc();
    let us = ((t - whole) * 1e6).round_ties_even();
    if us >= 1e6 {
        whole += 1.0;
    } else if us < 0.0 {
        whole -= 1.0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "seconds since the epoch, after it"
    )]
    let secs = whole.max(0.0) as u64;
    let (_, _, _, h, m, _) = civil(secs);
    format!("{h:02}:{m:02}")
}

pub use karo_text::py_text::{py_float_of, py_float_text};

// A text read as a whole number the way Python's `int()` reads it: white space around it and a sign are allowed, and an underscore
// between two digits.
//
// # Errors
//
// `text` is no whole number.
pub fn py_int(text: &str) -> Result<i128, Raised> {
    let bad = || {
        format!(
            "ValueError: invalid literal for int() with base 10: {}",
            repr(text)
        )
    };
    let t = strip(text);
    let (sign, digits) = match t.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, t.strip_prefix('+').unwrap_or(t)),
    };
    let b = digits.as_bytes();
    if b.is_empty()
        || !b.iter().enumerate().all(|(i, c)| {
            c.is_ascii_digit()
                || (*c == b'_'
                    && i > 0
                    && b[i - 1].is_ascii_digit()
                    && b.get(i + 1).is_some_and(u8::is_ascii_digit))
        })
    {
        return Err(bad());
    }
    digits
        .replace('_', "")
        .parse::<i128>()
        .map(|n| sign * n)
        .map_err(|_| bad())
}

// Compares two floats. Neither is ever NaN here, so the fallback is never taken.
#[must_use]
pub fn cmp_f(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

// Sums by key, kept in the order the keys first came, so that keys with equal sums are listed in that order.
#[derive(Clone, Debug, Default)]
pub struct Tally<K> {
    items: Vec<(K, f64)>,
}

impl<K: PartialEq + Clone> Tally<K> {
    pub fn add(&mut self, key: &K, by: f64) {
        match self.items.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v += by,
            None => self.items.push((key.clone(), by)),
        }
    }

    // The sum for `key`, 0 where it has none.
    #[must_use]
    pub fn get(&self, key: &K) -> f64 {
        self.items
            .iter()
            .find(|(k, _)| k == key)
            .map_or(0.0, |(_, v)| *v)
    }

    // The items in the order their keys first came.
    #[must_use]
    pub fn items(&self) -> &[(K, f64)] {
        &self.items
    }

    // The items by their sum, the largest first.
    #[must_use]
    pub fn most_common(&self) -> Vec<(K, f64)> {
        let mut out = self.items.clone();
        out.sort_by(|a, b| cmp_f(b.1, a.1));
        out
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

// What git prints for `args` in `root`, its line ends made `\n`; empty where git exits with an error.
//
// # Errors
//
// There is no git to run, or its output is not UTF-8.
pub fn git(root: &Path, args: &[&str]) -> Result<String, Raised> {
    git_with("git", root, args)
}

// [`git`] with the program named, so that a test can name one that does not exist.
fn git_with(program: &str, root: &Path, args: &[&str]) -> Result<String, Raised> {
    let done = karo_os::spawn::output(Command::new(program).arg("-C").arg(root).args(args))
        .map_err(|e| format!("FileNotFoundError: {program}: {e}"))?;
    text_of(done)
}

// A finished run's output, empty where it exited with an error. The error stream is decoded too, only so that one that is not UTF-8 is an
// error.
fn text_of(done: Output) -> Result<String, Raised> {
    let text = |b: Vec<u8>| {
        String::from_utf8(b).map_err(|e| format!("UnicodeDecodeError: git's output: {e}"))
    };
    let out = text(done.stdout)?;
    text(done.stderr)?;
    Ok(if done.status.success() {
        universal(&out)
    } else {
        String::new()
    })
}

// A file's text, its line ends made `\n`.
//
// # Errors
//
// The file cannot be read or is not UTF-8.
pub fn read_text(path: &Path) -> Result<String, Raised> {
    let bytes = std::fs::read(path).map_err(|e| format!("OSError: {}: {e}", path.display()))?;
    String::from_utf8(bytes)
        .map(|t| universal(&t))
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))
}

// A file's text, empty where there is no such file.
//
// # Errors
//
// As [`read_text`].
pub fn text_if_file(path: &Path) -> Result<String, Raised> {
    if path.is_file() {
        read_text(path)
    } else {
        Ok(String::new())
    }
}

// The names in a directory, sorted; none where it cannot be read.
#[must_use]
pub fn names(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out
}

// The paths from `root` at which the feature `name` may have stood: `specs/<name>`, where features stood at first, the open and the closed
// folder, and the one it stands at now where that is none of them. A reader of its git history needs them all, since moving the directory
// splits the history between them: a closed feature worked on in the open folder has its commits there.
#[must_use]
pub fn homes(root: &Path, name: &str) -> Vec<String> {
    let mut out = ["specs", "specs/open/features", "specs/closed/features"]
        .map(|at| format!("{at}/{name}"))
        .to_vec();
    let now = karo_records::features::lookup::dir_named(root, name)
        .map(|d| karo_records::features::lookup::place_of(&d).1);
    out.extend(now.filter(|n| !out.contains(n)));
    out
}

// The paths from `root`, or git's pathspecs, whose history holds the ticks of the tasks of the feature `name`: its lists and the archive
// of its finished tasks wherever it stood, and the files of its finished tasks; of the standalone tasks, their files in both folders.
#[must_use]
pub fn ticked_in(root: &Path, name: &str) -> Vec<String> {
    if karo_records::features::lookup::is_home(name) {
        return karo_records::features::task_diff::STANDALONE_FILES
            .map(str::to_owned)
            .to_vec();
    }
    let lists = [
        "tasks.md",
        "tasks-done.md",
        "archive/tasks-done",
        "tasks/closed",
    ];
    homes(root, name)
        .iter()
        .flat_map(|home| lists.map(|f| format!("{home}/{f}")))
        .collect()
}

// The directory of the feature numbered `feature`, wherever under `specs/` it stands, or the standalone tasks' home by their word.
//
// # Errors
//
// `feature` is no whole number.
pub fn spec_dir(root: &Path, feature: &str) -> Result<Option<PathBuf>, Raised> {
    if karo_records::features::lookup::is_home(feature) {
        return Ok(karo_records::features::lookup::dir_named(root, feature));
    }
    let prefix = format!("{:03}-", py_int(feature)?);
    Ok(karo_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .find(|d| karo_records::features::py_name(d).starts_with(&prefix)))
}

// The event log of the feature directory `name`, where there is one. Every tree of the repository shares the root's git common directory,
// so this one log holds the lines of them all.
// PROCESS: HOOK_EVENTS_LOGGED.report_reads_log
#[must_use]
pub fn event_logs(root: &Path, name: &str) -> Vec<PathBuf> {
    common_of(root)
        .map(|common| common.join("karo-events").join(format!("{name}.jsonl")))
        .filter(|p| p.is_file())
        .into_iter()
        .collect()
}

// The git common directory of the tree whose top is `base`. It is resolved and not taken to be `<base>/.git`, because in a linked tree
// `.git` is a file that names its git directory. None where `base` has no `.git`, so that a directory inside a checkout is not resolved
// upward to the checkout's, or where that `.git` names no git directory.
fn common_of(base: &Path) -> Option<PathBuf> {
    if !base.join(".git").exists() {
        return None;
    }
    karo_text::layout::common_dir(base)
}

// The two kinds of turn line: a turn opens at its prompt and closes at its `Stop`.
pub const TURN: [&str; 2] = ["Stop", "UserPromptSubmit"];

// The turn lines ([`TURN`]) of the sessions `sids` inside [since, until], from EVERY feature's log. A turn line is filed under whichever
// feature was active when it was written, while a tool line is filed under the feature that its command, its agent's brief or its tree
// names, where one does. A reader of one feature's log would therefore miss turns of the same session, book the time between them as the
// model's, and never see the wait that a background run held open.
#[must_use]
pub fn turn_lines(root: &Path, sids: &[String], (since, until): (&str, &str)) -> Vec<Event> {
    let mut out = lines_of(root, sids, &TURN);
    out.retain(|e| {
        let t = or_s(e, "t");
        (since.is_empty() || t.as_str() >= since) && (until.is_empty() || t.as_str() <= until)
    });
    out
}

// The lines of the kinds `kinds` of the sessions `sids`, from every feature's log; `SubagentStart` and `SubagentStop` lines are filed by
// the active feature too. A line that is no JSON object is passed over: a log that is being written can end on half a line.
#[must_use]
pub fn lines_of(root: &Path, sids: &[String], kinds: &[&str]) -> Vec<Event> {
    let quoted: Vec<String> = kinds.iter().map(|k| format!("\"{k}\"")).collect();
    let mut out = Vec::new();
    if let Some(common) = common_of(root) {
        let dir = common.join("karo-events");
        for name in names(&dir) {
            let p = dir.join(name);
            let text = std::fs::read_to_string(&p).unwrap_or_default();
            for l in text
                .lines()
                .filter(|l| quoted.iter().any(|q| l.contains(q.as_str())))
            {
                let Ok(Value::Object(e)) = serde_json::from_str::<Value>(l) else {
                    continue;
                };
                let e = Event::from(e);
                if kinds.iter().any(|k| is(&e, "ev", k)) && sids.contains(&or_s(&e, "sid")) {
                    out.push(e);
                }
            }
        }
    }
    out
}

// `stream` with the lines of `turns` that it lacks, in time order. A line both hold (the same session, kind and second) stands once.
//
// A turn may belong to another feature. If the session did none of this feature's work between a prompt and its `Stop`, it was working on
// that other feature, and the line is marked [`FOREIGN`]; unmarked, its span would be booked as this feature's model time. So a `Stop` is
// unmarked only if work lies between it and the prompt before it, and a prompt only if work lies between it and the `Stop` after it.
#[must_use]
pub fn with_turns(stream: &[Event], turns: Vec<Event>) -> Vec<Event> {
    let key = |e: &Event| {
        (
            or_s(e, "sid"),
            or_s(e, "ev"),
            head(&or_s(e, "t"), 19).to_owned(),
        )
    };
    let have: std::collections::HashSet<_> = stream.iter().map(key).collect();
    let mut all: Vec<(Event, bool)> = stream.iter().map(|e| (e.clone(), true)).collect();
    all.extend(
        turns
            .into_iter()
            .filter(|e| !have.contains(&key(e)))
            .map(|e| (e, false)),
    );
    all.sort_by_cached_key(|(e, _)| t_text(e));
    // The session's own work: a line from `stream` that is no turn line and no subagent's.
    let work = |(e, own): &(Event, bool)| {
        *own && !TURN.iter().any(|k| is(e, "ev", k))
            && !on(e, "by")
            && !is(e, "ev", "SubagentStart")
            && !is(e, "ev", "SubagentStop")
    };
    let mut keep = vec![true; all.len()];
    for (i, (e, own)) in all.iter().enumerate() {
        if *own {
            continue;
        }
        let sid = or_s(e, "sid");
        let mine = |(x, _): &&(Event, bool)| or_s(x, "sid") == sid;
        keep[i] = if is(e, "ev", "Stop") {
            all[..i]
                .iter()
                .rev()
                .filter(mine)
                .take_while(|x| !is(&x.0, "ev", "UserPromptSubmit"))
                .any(work)
        } else {
            all[i + 1..]
                .iter()
                .filter(mine)
                .take_while(|x| !is(&x.0, "ev", "Stop"))
                .any(work)
        };
    }
    all.into_iter()
        .zip(keep)
        .map(|((mut e, _), k)| {
            if !k {
                e.insert(FOREIGN, &Value::Bool(true));
            }
            e
        })
        .collect()
}

// The field [`with_turns`] marks a line of another feature's turn with. The line is marked and not left out, so that the span is booked
// `another feature`: without the line, it would be booked as this feature's waiting.
pub const FOREIGN: &str = "another feature";

// What makes two lines the same event: the call's id where there is one; for an agent's start or stop, the agent, the kind and the
// second; else the session, the kind and the second. The second is part of an agent's key because a resumed agent starts and stops again
// under the same id, and all but its first span would be dropped without it.
#[derive(Hash, PartialEq, Eq)]
enum Key {
    Two(String, String),
    Three(String, String, String),
    Agent(String, String, String),
}

fn key_text(v: &Value) -> String {
    v.to_string()
}

// The kinds of line that mark no hook event: the end of a background run (`BgEnd`), and a span or a mark that a tool or a hook wrote
// beside the events (`Phase`), such as a gate's step. They are kept apart from the stream, because the tables book the gap between two
// events of one session. In the stream, a `Phase` line inside a `make static` call would book the rest of that call to whatever follows
// it, a `BgEnd` would split one wait in two, and a `Phase` line that names no session would count as a session of its own.
// PROCESS: HOOK_EVENTS_LOGGED.other_lines_kept
pub const ASIDE: [&str; 2] = ["BgEnd", "Phase"];

#[derive(Debug, Default)]
pub struct Loaded {
    // The events whose gaps the tables book, deduplicated and in time order.
    pub stream: Vec<Event>,
    // The lines of the [`ASIDE`] kinds inside the window, in time order.
    pub aside: Vec<Event>,
}

// The [`Loaded::stream`] of [`load_all`].
//
// # Errors
//
// As [`load_all`].
pub fn load_events(
    logs: &[PathBuf],
    transcripts: &[PathBuf],
    since: &str,
    until: &str,
) -> Result<Vec<Event>, Raised> {
    Ok(load_all(logs, transcripts, since, until)?.stream)
}

// The events of every source inside [since, until], and the lines set aside from them.
//
// # Errors
//
// A source cannot be read, a line of a log is no object, or an event's time is no text.
pub fn load_all(
    logs: &[PathBuf],
    transcripts: &[PathBuf],
    since: &str,
    until: &str,
) -> Result<Loaded, Raised> {
    load_cut(logs, transcripts, (since, until), until)
}

// [`load_all`] with the stream cut at `stream_until` and the lines set aside at `until`. `make task-time` reads the set-aside lines to
// the end of the logs but the stream only to the end of its window, and a stream line past that is never built.
//
// # Errors
//
// As [`load_all`].
pub fn load_cut(
    logs: &[PathBuf],
    transcripts: &[PathBuf],
    (since, until): (&str, &str),
    stream_until: &str,
) -> Result<Loaded, Raised> {
    let open = |p: &Path| read_jsonl(p).map_err(|e| format!("OSError: {}: {e}", p.display()));
    let mut kept = Kept::default();
    let cut = ((since, until), stream_until);
    let asked = kept_lines::Cut {
        window: (since, until),
        stream_until,
    };
    for p in logs {
        // each line is packed as it is read, so that no log is ever held whole
        kept_lines::read(p, asked, &mut |e| kept.take(e, cut))?;
    }
    for p in transcripts {
        for row in from_transcript(&open(p)?)? {
            kept.take(row.into(), cut)?;
        }
    }
    let Kept {
        mut stream,
        mut aside,
        ..
    } = kept;
    stream.sort_by_cached_key(t_text);
    aside.sort_by_cached_key(t_text);
    // A `Phase` line has no id, and two steps of one session can end in the same second, so only a line repeated whole is dropped. The
    // lines of one time stand together here, so a line is compared with those alone.
    let mut once: Vec<Event> = Vec::with_capacity(aside.len());
    let mut from = 0;
    for e in aside {
        if once.last().is_some_and(|last| t_text(last) != t_text(&e)) {
            from = once.len();
        }
        if !once[from..].contains(&e) {
            once.push(e);
        }
    }
    Ok(Loaded {
        stream,
        aside: once,
    })
}

// The lines [`load_cut`] keeps, as it reads them.
#[derive(Default)]
struct Kept {
    seen: std::collections::HashSet<Key>,
    stream: Vec<Event>,
    aside: Vec<Event>,
}

impl Kept {
    // `e`, where it is inside [since, until] and, a line of the stream, no later than `stream_until` and not there yet.
    fn take(
        &mut self,
        e: Event,
        ((since, until), stream_until): ((&str, &str), &str),
    ) -> Result<(), Raised> {
        let t = or_s(&e, "t");
        // A row that names no event is passed over. Older logs hold such rows, `{"sid": "", "ev": ""}`, and together they would read as a
        // session of their own whose gaps were booked as idle.
        if t.is_empty()
            || or_s(&e, "ev").is_empty()
            || (!since.is_empty() && t.as_str() < since)
            || (!until.is_empty() && t.as_str() > until)
        {
            return Ok(());
        }
        if !get(&e, "t").is_string() {
            return Err("TypeError: an event's time is no text".to_owned());
        }
        if ASIDE.iter().any(|k| is(&e, "ev", k)) {
            self.aside.push(e);
            return Ok(());
        }
        if !stream_until.is_empty() && t.as_str() > stream_until {
            return Ok(());
        }
        let ev = key_text(&get(&e, "ev"));
        let key = if on(&e, "id") {
            Key::Two(ev, key_text(&get(&e, "id")))
        } else if on(&e, "aid") {
            Key::Agent(key_text(&get(&e, "aid")), ev, head(&t, 19).to_owned())
        } else {
            Key::Three(key_text(&get(&e, "sid")), ev, head(&t, 19).to_owned())
        };
        if self.seen.insert(key) {
            self.stream.push(e);
        }
        Ok(())
    }
}

#[cfg(test)]
pub mod tests;
