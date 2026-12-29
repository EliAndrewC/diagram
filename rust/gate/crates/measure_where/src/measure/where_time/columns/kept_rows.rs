// What the reports read of a transcript, kept beside it: its model calls with their tokens, its `Bash` calls' commands, the notices of its
// background runs and the runs it stopped, a line each. A transcript is only ever appended to, so a later report reads the kept rows and
// the bytes added since (`karo_base::transcript::grown`).
//
// WHY. A week's report read about 9 GB of transcripts anew each time, 87 of its 217 s of processor time (2026-12-25), and all but the last
// hours of them had not changed since the report before.
//
// The rows are kept in the session's own directory, `<sid>/karo-kept-rows/<stamp>/<transcript's name>`, and go with it; a session with no such
// directory has no agent's transcript and is read whole. No row is cut to a report's window here: each report cuts its own.
//
// Kept rows are read again only by the code that wrote them: their stamp is of the source of everything that decides a row ([`SOURCES`]).
// Two builds of different stamps report in turn while trees run builds of different commits, so each stamp has its own directory and the
// last two are kept ([`kept_dir`]). In one file a transcript, each build's report wrote over the other's rows and read all of them whole
// again: 6,000 of 9,200 within an hour on 2026-12-26 (S1806).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::SystemTime;

use karo_base::transcript::grown::{self, Kept};
use karo_event_log::guards::event_log_hooks::session_names;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use super::super::super::events::ts;
use super::super::super::lean;
use super::super::super::shared::program;
use super::marked::{self, TOOL_USE};
use super::spent::{Adv, Tok, NO_MODEL};

// The source of every definition that decides a row, this crate's and the guards'. A test holds each definition to be in one of them
// (`every_definition_that_decides_a_row_is_stamped`), so one that moves to another file brings that file here.
// An edit of one of these files has every transcript read whole again, 9 GB for a week's report, so a file edited for other reasons
// (`columns.rs`) holds none of them.
// PROCESS: NONE
const SOURCES: &[&str] = &[
    include_str!("kept_rows.rs"),
    include_str!("marked.rs"),
    include_str!("spent.rs"),
    include_str!("../../lean.rs"),
    include_str!("../../events.rs"),
    include_str!("../../shared/program.rs"),
    include_str!("../../shared/cats.rs"),
    include_str!("../../../../../../../guard/shared/os/src/iso.rs"),
    include_str!("../../../../../../../guard/shared/base/src/make.rs"),
    include_str!("../../../../../../../guard/shared/text/src/shape.rs"),
    include_str!("../../../../../../../guard/shared/text/src/regex.rs"),
    include_str!("../../../../../../../guard/shared/text/src/names.rs"),
    include_str!("../../../../../../../guard/shared/lane_facts/src/ref_names.rs"),
    include_str!("../../../../../../../guard/shared/event_log/src/guards/event_log_hooks.rs"),
    include_str!(
        "../../../../../../../guard/shared/event_log/src/guards/event_log_hooks/fields.rs"
    ),
];

// The kept rows' stamp: rows kept under another are read afresh.
// PROCESS: NONE
static STAMP: LazyLock<String> = LazyLock::new(|| grown::stamp(SOURCES));

// The tool calls of one row: (tool-use id, the tasks its input names).
pub type Uses = Vec<(String, Vec<String>)>;

// A model call's row.
#[derive(Debug, Clone, PartialEq)]
pub struct Usage {
    // Its message's id: a message is written once for each of its blocks, each row with the same usage.
    pub id: String,
    pub at: f64,
    pub tok: Tok,
    // The model it names, [`NO_MODEL`] where it names none.
    pub model: String,
    // Read of a session's own transcript alone.
    pub uses: Uses,
}

// One thing a transcript says.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    Usage(Usage),
    // A main transcript's `queue-operation` `enqueue` row: the call whose run ended, and when its notice was queued.
    Enqueued(String, f64),
    // An agent's `queued_command` attachment: the same of its own runs.
    Queued(String, f64),
    // A `Bash` call and its command, as [`program::kept`] cuts it.
    Command(String, String),
    // A `TaskStop` or `KillShell` call and the background task it stopped.
    Stopped(String, String),
}

// Which rows are read of a transcript: its queue's, being a main one, and its calls' tools, being a session's own.
#[derive(Debug, Clone, Copy)]
pub struct Reads {
    main: bool,
    uses: bool,
}

// The name of the transcript at `path` without its `.jsonl`; none of another file.
pub fn stem(path: &Path) -> Option<&str> {
    path.file_name()?.to_str()?.strip_suffix(".jsonl")
}

pub fn reads(path: &Path, main: bool) -> Reads {
    Reads {
        main,
        uses: stem(path).is_some_and(|s| !s.starts_with("agent-")),
    }
}

// A transcript's rows, in its order, as they are kept: a line each, a letter for its kind and its fields as a JSON list. A time is
// written as its bits, which give it back exactly.
#[derive(Clone, Default)]
pub struct Rows {
    text: String,
    // The last usage row's message, tokens and model, which its message's other rows repeat: they are written as their time and tools alone.
    last: Option<(String, Tok, String)>,
}

impl Kept for Rows {
    fn save(&self, out: &mut String) {
        out.push_str(&self.text);
    }

    fn load(lines: &[&str]) -> Option<Self> {
        let mut text = String::with_capacity(lines.iter().map(|l| l.len() + 1).sum());
        for l in lines {
            text.push_str(l);
            text.push('\n');
        }
        Some(Self { text, last: None })
    }
}

impl Rows {
    fn put(&mut self, kind: char, fields: &impl Serialize) {
        self.text.push(kind);
        self.text
            .push_str(&serde_json::to_string(fields).unwrap_or_default());
        self.text.push('\n');
    }

    // The rows of `text`, whole lines of the transcript, after those there are.
    pub fn read(&mut self, text: &str, reads: Reads) {
        // each line holding a word read for, found in one pass and cut once
        let lines = marked::lines(text);
        for line in marked::of(&lines, marked::USAGE) {
            self.usage(line, reads.uses);
        }
        if reads.main {
            for line in marked::of(&lines, marked::ENQUEUE) {
                self.enqueued(line);
            }
        }
        for line in marked::of(&lines, marked::TOOL) {
            self.tool(line);
        }
    }

    // A model call's row, read for its few fields alone: a subagent's content, its longest part, is scanned and never built.
    fn usage(&mut self, line: &str, uses: bool) {
        let Some(row) = lean::usage_row(line, uses) else {
            return;
        };
        let (Some(id), Some(u), Some(Ok(at))) = (
            row.id.get(),
            row.usage.as_ref(),
            row.timestamp.get().map(ts),
        ) else {
            return;
        };
        let now = (
            id.to_owned(),
            Tok::of_usage(u),
            row.model.get().unwrap_or(NO_MODEL).to_owned(),
        );
        let uses = uses_of(row.content.as_ref());
        if self.last.as_ref() == Some(&now) {
            self.put('=', &(at.to_bits(), &uses));
            return;
        }
        let (id, t, model) = &now;
        let adv = t.adv.unwrap_or_default();
        let tok = [t.fresh, t.cached, t.created, t.out, adv.input, adv.out];
        self.put('u', &(id, at.to_bits(), tok, model, &uses));
        self.last = Some(now);
    }

    // A main transcript's `queue-operation` `enqueue` row naming a `<tool-use-id>`. A row that is no JSON, or names no time, is skipped: a
    // transcript the session is still writing can end on half a row.
    fn enqueued(&mut self, line: &str) {
        let Ok(Value::Object(row)) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let of = |k: &str| row.get(k).and_then(Value::as_str);
        let (Some("queue-operation"), Some(content), Some(Ok(at))) =
            (of("type"), of("content"), of("timestamp").map(ts))
        else {
            return;
        };
        if let Ok(Some(c)) = TOOL_USE.captures(content) {
            self.put('e', &(&c[1], at.to_bits()));
        }
    }

    // What one line that names a tool says: when a background run's notice was queued, a `Bash` call's command, and the background task
    // that a `TaskStop` stopped. It is read for these fields alone, because a tool result's text is long: it is scanned, never built.
    fn tool(&mut self, line: &str) {
        let Some(row) = lean::tool_row(line) else {
            return;
        };
        if let (Some("queued_command"), Some(prompt), Some(Ok(at))) =
            (row.kind.get(), row.prompt.get(), row.at.get().map(ts))
        {
            if let Ok(Some(c)) = TOOL_USE.captures(prompt) {
                self.put('q', &(&c[1], at.to_bits()));
            }
        }
        for b in &row.blocks {
            if let (Some("Bash"), Some(id), Some(cmd)) = (b.name.get(), b.id.get(), b.command.get())
            {
                self.put('c', &(id, program::kept(cmd)));
                continue;
            }
            if let (Some(id), Some(task)) =
                (b.id.get(), b.task_id.get().or_else(|| b.shell_id.get()))
            {
                self.put('s', &(id, task));
            }
        }
    }

    // Each row, in order; a line this code never writes is passed over.
    pub fn each(&self) -> impl Iterator<Item = Said> + '_ {
        let mut last: Option<Usage> = None;
        self.text.lines().filter_map(move |line| {
            let fields = line.get(1..)?;
            let timed = || of::<(String, u64)>(fields).map(|(id, at)| (id, f64::from_bits(at)));
            Some(match line.as_bytes()[0] {
                b'u' => {
                    let row = usage_of(fields)?;
                    last = Some(row.clone());
                    Said::Usage(row)
                }
                b'=' => {
                    let (at, uses) = of::<(u64, Uses)>(fields)?;
                    Said::Usage(Usage {
                        at: f64::from_bits(at),
                        uses,
                        ..last.clone()?
                    })
                }
                b'e' => timed().map(|(id, at)| Said::Enqueued(id, at))?,
                b'q' => timed().map(|(id, at)| Said::Queued(id, at))?,
                b'c' => of(fields).map(|(id, cmd)| Said::Command(id, cmd))?,
                b's' => of(fields).map(|(id, task)| Said::Stopped(id, task))?,
                _ => return None,
            })
        })
    }
}

fn of<T: DeserializeOwned>(fields: &str) -> Option<T> {
    serde_json::from_str(fields).ok()
}

// A whole usage row, as [`Rows::usage`] writes its fields.
fn usage_of(fields: &str) -> Option<Usage> {
    let (id, at, t, model, uses) = of::<(String, u64, [f64; 6], String, Uses)>(fields)?;
    let adv = Some(Adv {
        input: t[4],
        out: t[5],
    });
    Some(Usage {
        id,
        at: f64::from_bits(at),
        tok: Tok {
            fresh: t[0],
            cached: t[1],
            created: t[2],
            out: t[3],
            adv,
        },
        model,
        uses,
    })
}

// A transcript row's tool calls, from its `message.content`: (tool-use id, the tasks its input names), in order.
fn uses_of(content: Option<&Value>) -> Uses {
    let blocks = content.and_then(Value::as_array);
    blocks
        .into_iter()
        .flatten()
        .filter(|b| b.get("type").and_then(Value::as_str) == Some("tool_use"))
        .filter_map(|b| {
            let id = b.get("id").and_then(Value::as_str)?;
            let name = b.get("name").and_then(Value::as_str).unwrap_or_default();
            let input = b.get("input").cloned().unwrap_or(Value::Null);
            Some((id.to_owned(), session_names(name, &input)))
        })
        .collect()
}

// Where the rows under `stamp` are kept in the directory `session`, made if it is not there. Making it takes away every other stamp's rows
// but the last used ones', and the files of before S1865, which stood beside the directories: 48 MB a stamp for nine days (2026-12-26).
fn kept_dir(session: &Path, stamp: &str) -> PathBuf {
    let all = session.join("karo-kept-rows");
    let own = all.join(stamp);
    if let Ok(dir) = File::open(&own) {
        // a report that finds nothing new writes nothing, and has used them all the same
        let _ = dir.set_modified(SystemTime::now());
        return own;
    }
    let entries = fs::read_dir(&all).into_iter().flatten().flatten();
    let (mut stamps, files): (Vec<_>, Vec<_>) = entries.map(|e| e.path()).partition(|p| p.is_dir());
    // another report of this stamp may have made its own since
    stamps.retain(|p| *p != own);
    stamps.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
    stamps.pop();
    for p in stamps {
        let _ = fs::remove_dir_all(p);
    }
    for p in files {
        let _ = fs::remove_file(p);
    }
    let _ = fs::create_dir_all(&own);
    own
}

// The rows of the transcript at `path`, a file of the session whose directory is `session`: those kept there, and those of the bytes added
// since. None where it cannot be read. A file that is no transcript keeps nothing.
pub fn of_file(path: &Path, session: &Path, main: bool) -> Option<Rows> {
    under(&STAMP, path, session, main)
}

// [`of_file`] for the code of `stamp`.
fn under(stamp: &str, path: &Path, session: &Path, main: bool) -> Option<Rows> {
    let kept = stem(path)
        .filter(|_| session.is_dir())
        .map(|s| kept_dir(session, stamp).join(s));
    let reads = reads(path, main);
    let step = &mut |rows: &mut Rows, block: &[u8]| {
        rows.read(&String::from_utf8_lossy(block), reads);
    };
    let (rows, _read) = grown::folded_once(path, kept.as_deref(), stamp, step).ok()?;
    #[cfg(test)]
    super::READS.with(|r| *r.borrow_mut().entry(path.to_path_buf()).or_default() += _read);
    Some(rows)
}

#[cfg(test)]
mod tests;
