// PROCESS: `POOL_TREES_KEPT_BUSY.queue_file`
// THE READING OF A QUEUE LINE: the one format of the builders' queue file, a line's [`Entry`] and the words its `waits=` takes. It is
// here, below the queue (`l7r_queue::builder_queue`, which re-exports it and computes each entry's state), so that a crate that only
// reads the file does not name the queue and is not recompiled by its edits (519 T26).
//
// THE FILE is `specs/open/features/<feature>/queue.txt`, ONE ENTRY A LINE IN THE ORDER TO HAND OUT, a `#` line a comment:
//
// ```text
// <task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>] [note=<the rest of the line>]
// ```
//
// WHY THIS FORM AND NOT TAB-SEPARATED COLUMNS: a tab is the hand edit's hazard - it cannot be seen, an editor may write spaces for
// it, and a row one cell short reads as another row. Here only the two words every entry has are placed by position (what `make
// builder-brief` takes as `T=` and `KIND=`); every other field is named, in any order, split on any whitespace, so a missing or
// misspelled field is refused by its name and line. WHY A FILE OF ITS OWN: a fenced block in a document can be broken by an edit
// of the prose around it, and that prose goes stale beside the entries.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use l7r_text::names::QUEUE_FILE;
use l7r_text::py_text::is_task;

// The kinds a queue line may name, as `make builder-brief` takes them.
pub const KINDS: [&str; 4] = ["fix", "measurement", "build-half", "closing-half"];
const SHAPE: &str = "<task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>] [note=<the rest of the line>]";

// One entry: a dispatch of `tasks` as `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "load, gm, alone and session are four independent words of a queue line, each read alone; 470 T72's session made the fourth"
)]
pub struct Entry {
    // Its line in the file, from 1.
    pub line: usize,
    pub tasks: Vec<String>,
    pub kind: String,
    // `JOBS=`, `MEASURES=` and `LOAD=1` of its brief; empty and false where the line names none.
    pub jobs: String,
    pub measures: String,
    pub load: bool,
    // The crate directories and the files or path prefixes it is expected to change, no trailing slash.
    pub crates: Vec<String>,
    pub files: Vec<String>,
    // The tasks that must be done first: `T<n>` of the line's own feature, or `<feature>:T<n>`.
    pub waits: Vec<String>,
    // It waits on a decision of the GM's: the open question `gm_row` names, or with none one naming its task.
    pub gm: bool,
    pub gm_row: String,
    // It waits on the lane: each batch or repair id whose batch must land first (`builder_queue::lane`).
    pub lane: Vec<String>,
    // It runs with no other task in flight.
    pub alone: bool,
    // The coordinating session runs it itself, never a builder: it waits on `builder_queue::SESSION` until the word is edited out.
    pub session: bool,
    // The procedure its task's line names (`[procedure: <name>]`, [`l7r_records::procedure`]), copied by `make queue-add`; empty for the
    // default.
    #[serde(default)]
    pub procedure: String,
    pub note: String,
    // ITS NAME AMONG ITS FIRST TASK'S LINES, from 1: `make builder-brief ENTRY=` records it and `make builder-done` writes it on its
    // `done` line, so an entry is built when a done line names it. Stable while lines stay until their task lands; a bundle is named
    // by its first task, as `make builder-done`'s `T=` names it first.
    pub ordinal: usize,
}

// A field's comma-separated list, `-` and nothing both none, a path's trailing slash dropped.
#[must_use]
pub fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|p| p.trim_end_matches('/'))
        .filter(|p| !p.is_empty() && *p != "-")
        .map(str::to_owned)
        .collect()
}

fn or_none(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(",")
    }
}

impl Entry {
    // Its tasks as a command names them: `T313`, a bundle `T313,T395`.
    #[must_use]
    pub fn name(&self) -> String {
        self.tasks.join(",")
    }

    // The entry as its line of the file.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!("{} {}", self.name(), self.kind);
        for (key, value) in [("jobs", &self.jobs), ("measures", &self.measures)] {
            if !value.is_empty() {
                let _ = write!(out, " {key}={value}");
            }
        }
        if self.load {
            out.push_str(" load=1");
        }
        let _ = write!(
            out,
            " crates={} files={}",
            or_none(&self.crates),
            or_none(&self.files)
        );
        if !self.procedure.is_empty() {
            let _ = write!(out, " procedure={}", self.procedure);
        }
        let mut waits = self.waits.clone();
        waits.extend(gm_word(self));
        waits.extend(lane_words(self));
        waits.extend(self.alone.then(|| "alone".to_owned()));
        waits.extend(self.session.then(|| "session".to_owned()));
        if !waits.is_empty() {
            let _ = write!(out, " waits={}", waits.join(","));
        }
        if !self.note.is_empty() {
            let _ = write!(out, " note={}", self.note);
        }
        out
    }

    // The command that hands it out, for the feature keyed `key`.
    #[must_use]
    pub fn command(&self, key: &str) -> String {
        let mut out = format!(
            "make builder-brief T={} F={key} KIND={}",
            self.name(),
            self.kind
        );
        for (name, value) in [("JOBS", &self.jobs), ("MEASURES", &self.measures)] {
            if !value.is_empty() {
                let _ = write!(out, " {name}={value}");
            }
        }
        if !self.crates.is_empty() {
            let _ = write!(out, " CRATE=\"{}\"", self.crates.join(" "));
        }
        if self.load {
            out.push_str(" LOAD=1");
        }
        let _ = write!(out, " ENTRY={}", self.ordinal);
        out
    }

    // The crates and the paths it is expected to change.
    pub fn paths(&self) -> impl Iterator<Item = &String> {
        self.crates.iter().chain(&self.files)
    }
}

// One line as an entry, or why it is none.
fn entry(line: usize, raw: &str) -> Result<Entry, String> {
    let flat = raw.replace('\t', " ");
    let (head, note) = flat.split_once(" note=").unwrap_or((&flat, ""));
    let words: Vec<&str> = head.split_whitespace().collect();
    if words.len() < 3 {
        return Err(format!(
            "{} field(s) found, at least 3 expected ({SHAPE})",
            words.len()
        ));
    }
    let tasks = list(words[0]);
    if tasks.is_empty() || !tasks.iter().all(|t| is_task(t)) {
        return Err(format!(
            "`{}` is no task or bundle (T<n>, or T<n>,T<m>)",
            words[0]
        ));
    }
    if !KINDS.contains(&words[1]) {
        return Err(format!("`{}` is no kind ({})", words[1], KINDS.join(", ")));
    }
    let mut e = Entry {
        line,
        tasks,
        kind: words[1].to_owned(),
        note: note.trim().to_owned(),
        ..Entry::default()
    };
    let mut seen = BTreeSet::new();
    for word in &words[2..] {
        let Some((key, value)) = word.split_once('=') else {
            return Err(format!("`{word}` is no key=value field ({SHAPE})"));
        };
        if !seen.insert(key) {
            return Err(format!("`{key}=` is given twice"));
        }
        let waits = list(value);
        match key {
            "jobs" if matches!(value, "1" | "2" | "3") => value.clone_into(&mut e.jobs),
            "measures" if value.parse::<usize>().is_ok() => value.clone_into(&mut e.measures),
            "load" if value == "1" => e.load = true,
            "crates" => e.crates = waits,
            "files" => e.files = waits,
            "procedure" if l7r_records::procedure::is_name(value) => {
                value.clone_into(&mut e.procedure);
            }
            "waits"
                if waits.iter().all(|t| {
                    is_task(t)
                        || qualified(t).is_some()
                        || is_gm(t)
                        || is_lane(t)
                        || matches!(t.as_str(), "alone" | "session")
                }) =>
            {
                (e.gm, e.gm_row) = gm_of(&waits);
                e.lane = lane_of(&waits);
                e.alone = waits.iter().any(|t| t == "alone");
                e.session = waits.iter().any(|t| t == "session");
                e.waits = waits
                    .into_iter()
                    .filter(|t| is_task(t) || qualified(t).is_some())
                    .collect();
            }
            _ => return Err(format!("`{word}` is no field of an entry ({SHAPE})")),
        }
    }
    if !seen.contains("crates") && !seen.contains("files") {
        return Err("it names neither crates= nor files= (`-` says none)".to_owned());
    }
    if e.kind == "measurement" && e.measures.is_empty() {
        return Err("a measurement names measures=<the things measured>, which make builder-brief sizes it by".to_owned());
    }
    Ok(e)
}

// The queue's entries in order.
//
// # Errors
// Every malformed line, one line each: `queue.txt line <n>: <why>: <the line>`.
pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let (mut entries, mut errors) = (Vec::new(), Vec::new());
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match entry(i + 1, line) {
            Ok(mut e) => {
                let first = &e.tasks[0];
                e.ordinal = 1 + entries
                    .iter()
                    .filter(|o: &&Entry| o.tasks.contains(first))
                    .count();
                entries.push(e);
            }
            Err(why) => errors.push(format!("{QUEUE_FILE} line {}: {why}: {line}", i + 1)),
        }
    }
    if errors.is_empty() {
        Ok(entries)
    } else {
        Err(errors.join("\n"))
    }
}

// `477:T5` read as a qualified wait: its feature's number and its task.
#[must_use]
pub fn qualified(word: &str) -> Option<(&str, &str)> {
    let (feature, task) = word.split_once(':')?;
    (l7r_text::names::is_key(feature) && is_task(task)).then_some((feature, task))
}

// A GM wait's word: `GM`, or `GM:<a question's id>`.
fn is_gm(w: &str) -> bool {
    w == "GM"
        || w.strip_prefix("GM:")
            .is_some_and(crate::pool_hold::on::question)
}

// A line's GM wait from its `waits=` words: whether it has one, and the question id it names ("" for none).
fn gm_of(waits: &[String]) -> (bool, String) {
    let gm = waits.iter().find(|t| is_gm(t));
    let id = gm.and_then(|t| t.strip_prefix("GM:")).unwrap_or_default();
    (gm.is_some(), id.to_owned())
}

// The entry's GM wait as its line writes it, none without one.
fn gm_word(e: &Entry) -> Option<String> {
    let id = if e.gm_row.is_empty() {
        String::new()
    } else {
        format!(":{}", e.gm_row)
    };
    e.gm.then(|| format!("GM{id}"))
}

// A lane wait's word: `lane:<id>`, the id of ASCII letters, digits and `-`.
fn is_lane(w: &str) -> bool {
    w.strip_prefix("lane:").is_some_and(|id| {
        !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

// A line's lane waits' ids, from its `waits=` words.
fn lane_of(waits: &[String]) -> Vec<String> {
    waits
        .iter()
        .filter(|w| is_lane(w))
        .filter_map(|w| w.strip_prefix("lane:"))
        .map(str::to_owned)
        .collect()
}

// The entry's lane waits as its line writes them.
fn lane_words(e: &Entry) -> impl Iterator<Item = String> + '_ {
    e.lane.iter().map(|id| format!("lane:{id}"))
}

// The queue's `text` with the closed `tasks` taken out: an entry of theirs alone goes, and one of several tasks keeps the others. `None`
// where no entry names one. A comment stays, and so does a line that is no entry (a queue of another form).
#[must_use]
pub fn without(text: &str, tasks: &[&str]) -> Option<String> {
    let kept: String = text
        .split_inclusive('\n')
        .filter_map(|raw| {
            let line = raw.trim();
            let named = |e: &Entry| e.tasks.iter().any(|t| tasks.contains(&t.as_str()));
            let Some(e) = entry(1, line).ok().filter(named) else {
                return Some(raw.to_owned());
            };
            let left: Vec<&str> = e
                .tasks
                .iter()
                .map(String::as_str)
                .filter(|t| !tasks.contains(t))
                .collect();
            let rest = line.split_once(char::is_whitespace).map_or("", |(_, r)| r);
            (!left.is_empty()).then(|| format!("{} {rest}\n", left.join(",")))
        })
        .collect();
    (kept != text).then_some(kept)
}

// THE CLOSED TASKS' LINES TAKEN OUT of the queue of the feature directory `d` ([`without`]), by the tick and by the withdrawal, in the change that
// closes the task: a line left behind is offered, briefed and refused each time a branch moves. Returns whether the file was changed.
//
// # Errors
// The file unreadable, though there, or not written.
pub fn take_out(d: &std::path::Path, tasks: &[&str]) -> Result<bool, String> {
    let path = d.join(QUEUE_FILE);
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    let text = match std::fs::read_to_string(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        read => read.map_err(said)?,
    };
    let Some(kept) = without(&text, tasks) else {
        return Ok(false);
    };
    std::fs::write(&path, kept).map_err(said)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
