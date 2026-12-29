// PROCESS: `GM_REVIEW_AFTER_LANDING.one_list_outside_git`
//
// THE QUESTIONS THAT WAIT ON THE GM, one list for the whole project: `karo-gm-questions.jsonl` in the git common directory, which every
// worktree shares and git does not track. A question said to him once was forgotten when he missed it, and one he had answered stood open
// because nothing closed it; so the list holds when each was said and how it was closed.
//
// It is a log of events, a line each, that are only ever added: `asked`, `kept` (escalation-check's verdict), `said` (a final message that
// put it to him) and `closed`. Trees that write at once lose nothing. [`read`] folds the events into questions; a closed question is never
// opened again, whatever line comes later.
//
// Questions asked before the list stood were rows of `gm-review.jsonl`, in git. [`sync`] adds the open ones of the coordinator's tree under
// their old ids (`449#8`), which holds name, and closes one that tree now shows reviewed.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_os::iso::epoch;
use karo_os::os_lock;
use karo_text::layout::{common_dir, Layout, Shape};
use serde_json::{json, Value};

use crate::features::spec_dir;

mod due;
pub use due::{due, unsaid_too_long, Turn, BACK_S, URGENT_S};

// The list, in the git common directory.
pub const FILE: &str = "karo-gm-questions.jsonl";
// The guards' state beside it, whose field [`GM_AT`] holds when the GM last wrote.
const STATE: &str = "escalation-state.json";
// The field of the guards' state that holds the time of the GM's last message, in UTC.
pub const GM_AT: &str = "gm_prompt_at";

// How soon the GM must hear of a question, most urgent first.
// PROCESS: GM_REVIEW_AFTER_LANDING.level_given
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    // Something is being lost while it waits.
    Urgent,
    // Something waits on his answer.
    Normal,
    // Decided already: he need only have seen it.
    Know,
}

impl Level {
    // The level `word` names; none for any other word.
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        [Self::Urgent, Self::Normal, Self::Know]
            .into_iter()
            .find(|l| l.word() == word)
    }

    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::Normal => "normal",
            Self::Know => "know",
        }
    }
}

// Where a question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    // Asked, and not yet judged by escalation-check.
    Owed,
    // Judged the GM's.
    Kept,
    Closed,
}

// One question, its events folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    // `Q7`, or the old row it came from (`449#8`).
    pub id: String,
    pub question: String,
    // What raised it.
    pub source: String,
    pub level: Level,
    // The task, feature or subject it is about; "" where it names none.
    pub about: String,
    // What waits on its answer; "" for nothing.
    pub waits: String,
    pub status: Status,
    // When it was asked, and when escalation-check kept it ("" before that), in UTC.
    pub asked: String,
    pub kept: String,
    // Why escalation-check kept it.
    pub escalation: String,
    // When it was last said to him ("" for never), how often, and the key of the message that said it.
    pub said: String,
    pub times: usize,
    said_by: String,
    // The closing event, null while it is open.
    pub closed: Value,
}

// What a new question holds.
#[derive(Debug, Clone, Copy)]
pub struct New<'a> {
    pub question: &'a str,
    pub source: &'a str,
    pub level: Level,
    pub about: &'a str,
    pub waits: &'a str,
}

fn path(common: &Path) -> PathBuf {
    common.join(FILE)
}

// Every question of the list under `common`, in the order asked. A line that does not parse is passed over, so that one broken line
// hides no question; none where there is no list.
#[must_use]
pub fn read(common: &Path) -> Vec<Question> {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    let mut out: Vec<Question> = Vec::new();
    for e in text.lines().filter_map(|l| serde_json::from_str(l).ok()) {
        fold(&mut out, &e);
    }
    out
}

// The event `e` taken into `out`.
fn fold(out: &mut Vec<Question>, e: &Value) {
    let text = |k: &str| field(e, k).to_owned();
    let at = out.iter_mut().find(|q| q.id == field(e, "id"));
    match (field(e, "event"), at) {
        ("asked", None) => out.push(Question {
            id: text("id"),
            question: text("question"),
            source: text("source"),
            level: Level::of(field(e, "level")).unwrap_or(Level::Normal),
            about: text("about"),
            waits: text("waits"),
            status: Status::Owed,
            asked: text("utc"),
            kept: String::new(),
            escalation: String::new(),
            said: String::new(),
            times: 0,
            said_by: String::new(),
            closed: Value::Null,
        }),
        ("kept", Some(q)) if q.status == Status::Owed => {
            q.status = Status::Kept;
            q.kept = text("utc");
            q.escalation = text("reason");
            q.level = Level::of(field(e, "level")).unwrap_or(q.level);
        }
        ("said", Some(q)) => {
            q.said = text("utc");
            q.times += 1;
            q.said_by = text("by");
        }
        ("closed", Some(q)) if q.status != Status::Closed => {
            q.status = Status::Closed;
            q.closed = e.clone();
        }
        _ => {}
    }
}

// The open questions for a reader in the tree at `tree`, urgent first, then in the order asked; none outside a repository. Where no list
// stands yet, the old rows are added first ([`sync`]), so that no hold on one is let go before the list is made.
#[must_use]
pub fn open(tree: &Path) -> Vec<Question> {
    let Some(common) = common_dir(tree) else {
        return Vec::new();
    };
    if !path(&common).exists() {
        // a list that cannot be made is an empty one: the commands that write say why
        let _ = sync(tree);
    }
    let mut out = read(&common);
    out.retain(|q| q.status != Status::Closed);
    out.sort_by_key(|q| q.level);
    out
}

// Adds `events` to the list under `common`, made where there is none.
fn add(common: &Path, events: &[Value]) -> Result<(), String> {
    let p = path(common);
    let text: String = events.iter().map(|e| format!("{e}\n")).collect();
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("{}: {e}", p.display()))
}

// Runs `f` with the list under `common` locked, so that no two writers take one id or add one old row twice.
fn locked<T>(common: &Path, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let p = common.join(format!("{FILE}.lock"));
    let lock = std::fs::File::create(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    // the lock is let go with its file, at the end of this function
    os_lock::asked(&lock, os_lock::LOCK_EX).map_err(|e| format!("{}: {e}", p.display()))?;
    f()
}

// Asks a question at `now` (UTC): its id, one run of numbers for the project.
//
// # Errors
// The list cannot be written.
pub fn ask(common: &Path, q: &New, now: &str) -> Result<String, String> {
    locked(common, || {
        let last = read(common)
            .iter()
            .filter_map(|q| q.id.strip_prefix('Q')?.parse::<usize>().ok())
            .max();
        let id = format!("Q{}", last.unwrap_or(0) + 1);
        add(
            common,
            &[
                json!({"utc": now, "id": id, "event": "asked", "question": q.question, "source": q.source,
                "level": q.level.word(), "about": q.about, "waits": q.waits}),
            ],
        )?;
        Ok(id)
    })
}

// Records that escalation-check kept the question `id`, `level` in place of its own where one is given.
//
// # Errors
// The list cannot be written.
pub fn keep(
    common: &Path,
    id: &str,
    reason: &str,
    level: Option<Level>,
    now: &str,
) -> Result<(), String> {
    let mut e = json!({"utc": now, "id": id, "event": "kept", "reason": reason});
    if let Some(l) = level {
        e["level"] = json!(l.word());
    }
    add(common, &[e])
}

// Closes the question `id`: `how` in a word (`cut`, `answered`, `seen`, `overtaken`), and what else the closing holds.
//
// # Errors
// The list cannot be written.
pub fn close(
    common: &Path,
    id: &str,
    how: &str,
    more: &[(&str, &str)],
    now: &str,
) -> Result<(), String> {
    let mut e = json!({"utc": now, "id": id, "event": "closed", "how": how});
    for (k, v) in more {
        e[*k] = json!(v);
    }
    add(common, &[e])
}

// Records that the message keyed `by` put each open question of `ids` to the GM, once a message.
//
// # Errors
// The list cannot be written.
pub fn say(common: &Path, ids: &[String], by: &str, now: &str) -> Result<(), String> {
    let events: Vec<Value> = read(common)
        .iter()
        .filter(|q| q.status != Status::Closed && ids.contains(&q.id) && q.said_by != by)
        .map(|q| json!({"utc": now, "id": q.id, "event": "said", "by": by}))
        .collect();
    if events.is_empty() {
        return Ok(());
    }
    add(common, &events)
}

// The old question rows of the coordinator's tree taken into the list: an open one added under its old id, one reviewed since closed. The
// coordinator's tree is read whichever tree asks, since another can stand behind it and show an answered question open.
//
// # Errors
// The list cannot be written.
pub fn sync(tree: &Path) -> Result<(), String> {
    let common = common_dir(tree).ok_or("no git common directory")?;
    let from = Layout::of(tree)
        .filter(|l| l.shape() == Shape::Layout)
        .map_or_else(|| tree.to_path_buf(), |l| l.coordinator());
    let rows = old_rows(&from);
    locked(&common, || {
        let have = read(&common);
        let mut events = Vec::new();
        for (id, (about, r)) in &rows {
            let done = r.get("reviewed").is_some() || field(r, "status") == "cut";
            match have.iter().find(|q| q.id == *id) {
                None if !done => events.extend(taken(id, about, r)),
                Some(q) if done && q.status != Status::Closed => events.push(
                    json!({"utc": field(r, "reviewed"), "id": id, "event": "closed", "how": "reviewed", "words": field(r, "gm_words")}),
                ),
                _ => {}
            }
        }
        add(&common, &events)
    })
}

// Every question row of the `gm-review.jsonl` files in the tree `from`, by its id `<feature>#<row>`, with the feature it is about. A copy
// that `make task-move` made of a row stands for it under the first one's id, which a hold may name, and is about the feature moved to.
fn old_rows(from: &Path) -> BTreeMap<String, (String, Value)> {
    let (mut own, mut copies) = (BTreeMap::new(), BTreeMap::new());
    for d in spec_dir::all(from) {
        let key = karo_text::names::key_of(&spec_dir::name(&d));
        let text = std::fs::read_to_string(d.join("gm-review.jsonl")).unwrap_or_default();
        let rows = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok());
        for (i, r) in rows.enumerate().filter(|(_, r)| is_question_row(r)) {
            let old = karo_text::names::key_of(field(&r["moved_from"], "feature"));
            match r["moved_from"]["row"].as_u64() {
                Some(row) => copies.insert(format!("{old}#{row}"), (key.clone(), r)),
                None => own.insert(format!("{key}#{i}"), (key.clone(), r)),
            };
        }
    }
    own.extend(copies);
    own
}

// Whether a row of `gm-review.jsonl` is an old question, which that file's readers pass over: this list has it.
#[must_use]
pub fn is_question_row(r: &Value) -> bool {
    field(r, "kind") == "question"
}

// The events that make the old row `r` the question `id`. No old row had a level, and each waited on an answer, so each is `normal`.
fn taken(id: &str, about: &str, r: &Value) -> Vec<Value> {
    let mut out = vec![
        json!({"utc": field(r, "utc"), "id": id, "event": "asked", "question": field(r, "question"),
        "source": field(r, "source"), "level": Level::Normal.word(), "about": about, "waits": ""}),
    ];
    if field(r, "status") == "kept" {
        out.push(json!({"utc": field(r, "kept"), "id": id, "event": "kept", "reason": field(r, "escalation")}));
    }
    out
}

// Whether `text` holds `word` whole (`T4`, not `T43`; `Q1`, not `Q12`), in any case.
#[must_use]
pub fn holds(text: &str, word: &str) -> bool {
    let (text, word) = (text.to_lowercase(), word.to_lowercase());
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    !word.is_empty()
        && text.match_indices(&word).any(|(i, _)| {
            !part(text[..i].chars().next_back()) && !part(text[i + word.len()..].chars().next())
        })
}

impl Question {
    // Whether it names the task `id` of the feature keyed `key` (`standalone` for a standalone task): in full (`F449.T4`, `449 T4`), or by its
    // id alone where that id is the project's (`S1530`) or the question is about that feature.
    #[must_use]
    pub fn asks(&self, key: &str, id: &str) -> bool {
        let own = id.starts_with('S') || self.feature() == key;
        [&self.about, &self.question, &self.waits].iter().any(|t| {
            holds(t, &format!("F{key}.{id}"))
                || holds(t, &format!("{key} {id}"))
                || (own && holds(t, id))
        })
    }

    // [`Question::asks`] of the task under each name it has had by the task map `moves` too, so that a question asked before the task moved still
    // holds it.
    #[must_use]
    pub fn asks_ever(&self, moves: &[crate::features::moved::Move], key: &str, id: &str) -> bool {
        let names = crate::features::moved::ids(moves, key, id);
        names.iter().any(|(f, t)| self.asks(f, t))
    }

    // The key of the feature it is about; "" where it is about none.
    fn feature(&self) -> &str {
        let word = self.about.split(['.', ' ', '-']).next().unwrap_or_default();
        let key = word.strip_prefix('F').unwrap_or(word);
        if karo_text::names::is_key(key) {
            key
        } else {
            ""
        }
    }

    // Whether `said` puts it to the GM: a line that names its id with five words (a GUESS) or more beside it, since a bare id asks him nothing.
    #[must_use]
    pub fn put_in(&self, said: &str) -> bool {
        said.lines()
            .any(|l| holds(l, &self.id) && l.split_whitespace().count() > 5)
    }

    // The question on one line for the session: its id, its level, what waits on it, and its words.
    #[must_use]
    pub fn line(&self) -> String {
        let waits = if self.waits.is_empty() {
            String::new()
        } else {
            format!("; waits on it: {}", self.waits)
        };
        let owed = if self.status == Status::Owed {
            format!(
                "\n    owed escalation-check: dispatch it, then make gm-escalated ID={} VERDICT=<KEEP or CUT> REASON=\"<why>\"",
                self.id
            )
        } else {
            String::new()
        };
        format!(
            "{} ({}{waits}): {}{owed}",
            self.id,
            self.level.word(),
            self.question
        )
    }
}

// When the GM last wrote, as the prompt hook records it under `common`, in seconds since the epoch; none where it has recorded nothing.
#[must_use]
pub fn gm_wrote(common: &Path) -> Option<f64> {
    let text = std::fs::read_to_string(common.join(STATE)).ok()?;
    let state: Value = serde_json::from_str(&text).ok()?;
    let at = field(&state, GM_AT);
    (!at.is_empty()).then(|| epoch(at))
}

// `v[k]` as text, or "". Its own, as `rulings.rs`'s is: `karo_base::state::field` would tie this crate to `karo_base`, whose every edit
// then rebuilds the crates on this one.
fn field<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

#[cfg(test)]
mod tests;
