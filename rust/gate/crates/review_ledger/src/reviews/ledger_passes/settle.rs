// The logged passes, read, costed from their transcripts, kept, and matched with the ledger's rows.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use karo_check_rounds::checks::reply::read_lossy;
use karo_records::ledger::cost::{cells, cost, py_mtime, segments};
use karo_records::ledger::{measured_cells, measured_rows, COLUMNS, MEASURED_HEADING};
use karo_text::py_text::py_lines;
use karo_text::pyjson::falsy;
use serde_json::{json, Map, Value};

use super::{field, norm, py_path, required, text, Pass};
use crate::record::bundle::py_str;

// Where the costed passes are kept. A pass's cells, once costed, are kept with its transcript's path, size and mtime: a finished
// transcript never changes, and a resumed agent's appends change both. So a run where every pass is already costed reads no
// transcript, and the transcripts are listed only for the passes that are new.
pub const SETTLED: &str = "karo-cache/ledger-settled.json";

// The logged passes, oldest first; a line that is not a pass is skipped.
//
// # Errors
//
// Where the log is not UTF-8.
pub fn load_passes(path: &Path) -> Result<Vec<Pass>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let body = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(py_lines(&body)
        .into_iter()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|rec| match rec {
            Value::Object(m) if !falsy(m.get("check")) && !falsy(m.get("wall")) => Some(
                m.into_iter()
                    .map(|(k, v)| (k, Value::String(py_str(&v))))
                    .collect(),
            ),
            _ => None,
        })
        .collect())
}

// A path's size and mtime, empty where it cannot be read.
fn stat(path: &Path) -> Vec<Value> {
    std::fs::metadata(path).map_or_else(
        |_| Vec::new(),
        |m| vec![json!(m.len()), json!(py_mtime(&m))],
    )
}

// Whether a stat equals a kept one, number by number: the kept one went through JSON, so an integer equals the float of its value.
fn same_stat(stat: &[Value], kept: Option<&Value>) -> bool {
    let number = |v: &Value| match v {
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        other => other.as_f64(),
    };
    kept.and_then(Value::as_array).is_some_and(|k| {
        k.len() == stat.len()
            && k.iter()
                .zip(stat)
                .all(|(a, b)| number(a).is_some() && number(a) == number(b))
    })
}

// The newest transcript of each agent, from one listing of every subagent transcript, made on the first lookup, because the listing
// is most of this check's time. It lists names alone: only the asked agent's own files are asked their times, since a time is a read
// of the disk for each of thousands of files. Of two transcripts equally new, the first listed stays.
//
// An agent the costing placed is not looked up again. [`costed`] notes each pass's transcript from its kept cost, or its kept miss,
// and the run's later readers - whose a pass is (`left`), a plan review's reply (`rows`) - ask this same index. So a commit's
// notice lists nothing where every pass is costed.
pub(super) struct Transcripts<'a> {
    root: &'a Path,
    // each agent's transcripts, in the order listed
    index: Option<HashMap<String, Vec<PathBuf>>>,
    // each check-wave agent's transcript, listed on the first ask for one ([`Transcripts::wave`])
    waves: Option<BTreeMap<String, PathBuf>>,
    // where the costing found each agent's transcript; none where it found none
    known: HashMap<String, Option<PathBuf>>,
    // whether each plan review's reply quotes its recorded verdict (`rows`' `PLAN_RECORDED`). A finished transcript's answer cannot
    // change, so it is kept in the transcript's entry beside its stat (`"quoted"`) and read back while the stat holds; reading
    // every owed review's reply again was a large share of a commit notice's work.
    said: HashMap<PathBuf, bool>,
    // each plan review transcript's kept entries, which a reading learned this run is written into
    keys: HashMap<PathBuf, Vec<String>>,
    // the kept costs as the costing left them, for that second write
    kept: Map<String, Value>,
    // what the transcripts said of whose the owed passes are, kept between runs
    pub(super) facts: super::facts::Facts,
    // a reading was learned this run (`learn`), so the kept costs are written again (`keep_learned`)
    learned: bool,
}

impl<'a> Transcripts<'a> {
    // The transcripts under `root`, listed on the first lookup.
    pub(super) fn new(root: &'a Path) -> Self {
        Self {
            root,
            index: None,
            waves: None,
            known: HashMap::new(),
            said: HashMap::new(),
            keys: HashMap::new(),
            kept: Map::new(),
            facts: super::facts::Facts::default(),
            learned: false,
        }
    }

    // As [`Transcripts::new`], the facts kept beside the kept costs `kept_file` read, for [`Facts::keep`](super::facts::Facts::keep).
    pub(super) fn with_facts(root: &'a Path, kept_file: Option<PathBuf>) -> Self {
        let facts = super::facts::Facts::beside(kept_file, &root.to_string_lossy());
        Self {
            facts,
            ..Self::new(root)
        }
    }

    // A plan review's kept entry `key` is the transcript at `path`, its kept reading `quoted` where it has one.
    fn saw(&mut self, key: &str, path: &Path, quoted: Option<&Value>) {
        if let Some(Value::Bool(b)) = quoted {
            self.said.insert(path.to_path_buf(), *b);
        }
        self.keys
            .entry(path.to_path_buf())
            .or_default()
            .push(key.to_owned());
    }

    // Whether the plan review's reply in `path` quotes its recorded verdict, as kept; none where no reading is kept.
    pub(super) fn quoted(&self, path: &Path) -> Option<bool> {
        self.said.get(path).copied()
    }

    // The reading of `path` learned this run, kept in each of its entries for the next run.
    pub(super) fn learn(&mut self, path: &Path, quoted: bool) {
        self.said.insert(path.to_path_buf(), quoted);
        for key in self.keys.get(path).into_iter().flatten() {
            if let Some(Value::Object(entry)) = self.kept.get_mut(key) {
                entry.insert("quoted".to_owned(), Value::Bool(quoted));
                self.learned = true;
            }
        }
    }

    // `agent`'s transcript is `path` (none: it has none here), as the costing found it. A miss never undoes a transcript found.
    fn know(&mut self, agent: &str, path: Option<PathBuf>) {
        let known = self.known.entry(agent.to_owned()).or_default();
        if path.is_some() {
            *known = path;
        }
    }

    pub(super) fn find(&mut self, agent: &str) -> Option<PathBuf> {
        if let Some(path) = self.known.get(agent) {
            return path.clone();
        }
        let root = self.root;
        let index = self.index.get_or_insert_with(|| {
            let mut found: HashMap<String, Vec<PathBuf>> = HashMap::new();
            for path in paths(root)
                .flat_map(|project| paths(&project))
                .flat_map(|session| paths(&session.join("subagents")))
            {
                if let Some(id) = agent_of(&path) {
                    found.entry(id).or_default().push(path);
                }
            }
            found
        });
        let asked = index.get(agent).into_iter().flatten();
        let mut newest: Option<(f64, &PathBuf)> = None;
        for (at, path) in asked.filter_map(|p| Some((py_mtime(&p.metadata().ok()?), p))) {
            if newest.is_none_or(|(was, _)| at > was) {
                newest = Some((at, path));
            }
        }
        // a reviewer that a program started headless is a session of its own, its id a UUID
        let own = || {
            let uuid = agent.contains('-');
            uuid.then(|| karo_records::ledger::cost::session_transcript(agent, root))
        };
        newest.map(|(_, p)| p.clone()).or_else(|| own().flatten())
    }

    // A check-wave unit's transcript. A Workflow agent's stands under `<session>/subagents/workflows/<run>/`, one level below where
    // [`Transcripts::find`] looks; the last by path where two runs hold one id. The costing looks only where `find` does, so a wave
    // pass keeps its logged cells, which the rows already written for such passes carry.
    //
    // The runs are listed once for all: many owed passes can ask, and each listing walks every session.
    pub(super) fn wave(&mut self, agent: &str) -> Option<PathBuf> {
        let root = self.root;
        self.waves
            .get_or_insert_with(|| waves(root))
            .get(agent)
            .cloned()
    }

    // An agent's transcript wherever it is kept: where the costing found it, else a wave unit's, else a hand-dispatched one's. No run
    // is listed for an agent already found, whose id no wave's unit has.
    pub(super) fn any(&mut self, agent: &str) -> Option<PathBuf> {
        if agent.is_empty() {
            return None;
        }
        if let Some(Some(path)) = self.known.get(agent) {
            return Some(path.clone());
        }
        self.wave(agent).or_else(|| self.find(agent))
    }
}

// The paths in `dir`, none where it is no directory.
fn paths(dir: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}

// The agent whose transcript `path` is, `agent-<id>.jsonl`; none for any other file.
fn agent_of(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_string_lossy();
    let id = name.strip_prefix("agent-")?.strip_suffix(".jsonl")?;
    Some(id.to_owned())
}

// Every `*/*/subagents/workflows/*/agent-<id>.jsonl` under `root` by its agent, the last by path where two runs hold one id.
fn waves(root: &Path) -> BTreeMap<String, PathBuf> {
    let mut found: Vec<PathBuf> = paths(root)
        .flat_map(|project| paths(&project))
        .flat_map(|session| paths(&session.join("subagents").join("workflows")))
        .flat_map(|run| paths(&run))
        .collect();
    found.sort();
    found
        .into_iter()
        .filter_map(|p| Some((agent_of(&p)?, p)))
        .collect()
}

// The kept costs, `{}` where the file is missing, unreadable, not JSON or not an object.
fn read_kept(kept_file: Option<&Path>) -> Map<String, Value> {
    kept_file
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| match v {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default()
}

// The kept costs written whole in one step. A failure is ignored because it costs the next run its speed, never its answer. The map
// is lent to the dump and given back, not copied: it is large, and the run keeps it for a second write ([`keep_learned`]).
fn write_kept(kept_file: &Path, kept: &mut Map<String, Value>) {
    let whole = Value::Object(std::mem::take(kept));
    let text = karo_text::pyjson::dumps(&whole, None, true);
    if let Value::Object(m) = whole {
        *kept = m;
    }
    let _ = kept_file
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| karo_os::file_swap::put(kept_file, text.as_bytes()));
}

// The pass with the cells laid over it, a new key after the pass's own.
fn merged(mut p: Pass, cells: &Map<String, Value>) -> Pass {
    for (k, v) in cells {
        p.insert(k.clone(), v.clone());
    }
    p
}

// Each pass with its cells counted again from its agent's finished transcript, the segment it logged being its return: the cells
// `make review-cost` prints. The hook logs at `SubagentStop`, before the agent's last call reaches the disk, so its own cells fall
// short; they stand only where the costing finds no transcript, or not the return in it. A pass already costed is served from
// `kept_file` while its transcript is unchanged.
//
// # Errors
//
// A kept entry whose path is no string or whose cells are no object, a transcript that cannot be read, or one whose cost cannot be
// given.
pub fn settled(
    passes: &[Pass],
    root: &Path,
    kept_file: Option<&Path>,
) -> Result<Vec<Pass>, String> {
    costed(passes.to_vec(), &mut Transcripts::new(root), kept_file)
}

// [`settled`], each pass's transcript noted in `index` as it is placed ([`Transcripts`]) for the run's later readers.
//
// A pass whose transcript is not found is kept as such, with the root it was looked for in (`{"absent": <root>}`), and keeps its
// logged cells: one such pass looked up again would list every transcript on every run. The miss is final, because a pass is logged
// when its agent stops, with its transcript already written.
//
// The passes are taken and given their cells in place: there are thousands, and copying them all took a noticeable share of a
// commit notice's time.
//
// # Errors
//
// As [`settled`].
pub(super) fn costed(
    passes: Vec<Pass>,
    index: &mut Transcripts,
    kept_file: Option<&Path>,
) -> Result<Vec<Pass>, String> {
    let mut kept = read_kept(kept_file);
    let root = index.root.to_string_lossy().into_owned();
    let (mut added, mut out) = (false, Vec::new());
    for owned in passes {
        let p = &owned;
        let key = format!(
            "{}#{}#{}#{}",
            text(p, "agent"),
            text(p, "segment"),
            text(p, "check"),
            text(p, "wall")
        );
        let review = text(p, "subject").starts_with(super::rows::PLAN_REVIEW);
        let hit = if text(p, "agent").is_empty() {
            None
        } else {
            kept.get(&key)
        };
        if hit.is_some_and(|h| h["absent"] == json!(root)) {
            index.know(text(p, "agent"), None);
            out.push(owned);
            continue;
        }
        if let Some(Value::Object(h)) = hit {
            let path = match h.get("path") {
                None => "",
                Some(Value::String(s)) => s.as_str(),
                Some(_) => return Err("TypeError: a kept path is no string".to_owned()),
            };
            // a transcript since deleted (Claude Code removes them after 30 days) keeps the cells it was costed at, since it can
            // change no more; without this its answered pass would read as owed again
            let at = py_path(path);
            let now = stat(&at);
            if now.is_empty() || same_stat(&now, h.get("stat")) {
                if !now.is_empty() {
                    if review {
                        index.saw(&key, &at, h.get("quoted"));
                    }
                    index.know(text(p, "agent"), Some(at));
                }
                out.push(match h.get("cells") {
                    Some(Value::Object(c)) => merged(owned, c),
                    c if falsy(c) => owned,
                    _ => return Err("TypeError: kept cells are no mapping".to_owned()),
                });
                continue;
            }
        }
        let path = if text(p, "agent").is_empty() {
            None
        } else {
            index.find(text(p, "agent"))
        };
        let parts = match &path {
            Some(t) => {
                let body = read_lossy(t).ok_or_else(|| format!("{}: unreadable", t.display()))?;
                segments(&py_lines(&body))
            }
            None => Vec::new(),
        };
        // a line that logs no segment is settled only where its agent returned once, since its return can then be no other
        let segment = text(p, "segment");
        let n = if !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_digit()) {
            segment.parse().unwrap_or(usize::MAX)
        } else if parts.len() == 1 {
            0
        } else {
            parts.len()
        };
        let mut new_cells = Map::new();
        if let Some(part) = parts.get(n) {
            let both = cells(&cost(part)?);
            let (wall, tokens) = both.split_once(" | ").unwrap_or((&both, ""));
            // the logged cells are kept beside the new ones: a row written from them, before the pass was counted again, still
            // answers its pass
            new_cells.insert("wall".to_owned(), json!(wall));
            new_cells.insert("tokens".to_owned(), json!(tokens));
            new_cells.insert(
                "logged".to_owned(),
                json!(format!("{} | {}", text(p, "wall"), text(p, "tokens"))),
            );
        }
        if let Some(t) = &path {
            if review {
                index.saw(&key, t, None);
            }
            kept.insert(
                key,
                json!({"path": t.to_string_lossy(), "stat": stat(t), "cells": new_cells}),
            );
            added = true;
        } else if !text(p, "agent").is_empty() {
            kept.insert(key, json!({"absent": root}));
            added = true;
        }
        out.push(merged(owned, &new_cells));
    }
    if let Some(f) = kept_file.filter(|_| added) {
        write_kept(f, &mut kept);
    }
    index.kept = kept;
    Ok(out)
}

// What the run learned of its plan reviews' replies ([`Transcripts::learn`]) written into the kept costs, where it learned any.
pub(super) fn keep_learned(index: &mut Transcripts, kept_file: Option<&Path>) {
    if let Some(f) = kept_file.filter(|_| index.learned) {
        write_kept(f, &mut index.kept);
    }
}

// The passes, an agent's identical line only once: each logged line is a pass, since every return of a resumed agent is one, but
// one return can be seen by two hook events and logged twice.
#[must_use]
pub fn distinct(passes: &[Pass]) -> Vec<Pass> {
    passes
        .iter()
        .zip(firsts(passes))
        .filter(|&(_, first)| first)
        .map(|(p, _)| p.clone())
        .collect()
}

// Whether each pass is the first of its kind ([`distinct`]'s key).
fn firsts(passes: &[Pass]) -> Vec<bool> {
    // a string borrowed, any other value its JSON, the two tagged apart so that `"1"` and `1` stay two keys; making JSON of every
    // value took a noticeable share of a commit notice's time
    fn value_of<'a>(p: &'a Pass, k: &str) -> Option<(bool, std::borrow::Cow<'a, str>)> {
        p.get(k).map(|v| match v {
            Value::String(s) => (true, std::borrow::Cow::Borrowed(s.as_str())),
            other => (false, std::borrow::Cow::Owned(other.to_string())),
        })
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for p in passes {
        let key = if p.contains_key("segment") {
            vec![
                value_of(p, "agent"),
                value_of(p, "check"),
                value_of(p, "segment"),
            ]
        } else {
            vec![
                value_of(p, "agent"),
                value_of(p, "check"),
                None,
                Some((true, norm(text(p, "wall")).into())),
                Some((true, norm(text(p, "tokens")).into())),
            ]
        };
        out.push(seen.insert(key));
    }
    out
}

// [`distinct`], the passes taken and the first of each kept, so that none is copied.
pub(super) fn distinct_owned(passes: Vec<Pass>) -> Vec<Pass> {
    let firsts = firsts(&passes);
    passes
        .into_iter()
        .zip(firsts)
        .filter_map(|(p, first)| first.then_some(p))
        .collect()
}

// The pass a measured row records: its check and its two cost cells, each normalized.
pub type RowKey = (String, String, String);

// The pass a row records, the one identity of a ledger row: a whole row's check, wall and tokens. None for a row short of a cell or
// with one too many, which answers no pass. [`unanswered`] asks it of every row, and the merge of two ledgers asks it by line
// ([`line_key`]), so that both take a row for the same pass.
fn row_key<S: AsRef<str>>(cells: &[S]) -> Option<RowKey> {
    let at = |column: &str| {
        COLUMNS
            .iter()
            .position(|c| *c == column)
            .map_or("", |i| cells[i].as_ref())
    };
    (cells.len() == COLUMNS.len())
        .then(|| (norm(at("check")), norm(at("wall")), norm(at("tokens"))))
}

// [`row_key`] of one line of the ledger, read as the measured table's own reader reads a row; none where the line is no whole row
// of it (a heading, the table's head or rule, prose, a row short of a cell).
#[must_use]
pub fn line_key(line: &str) -> Option<RowKey> {
    measured_rows(&format!("{MEASURED_HEADING}\n{line}\n"))
        .into_iter()
        .find_map(|(_, cells)| row_key(&cells))
}

// The passes no measured row answers: a row of the same check carrying the pass's wall and tokens cells, or the cells it logged.
//
// One row answers one pass. A row carries no agent id, and two short passes of one check can have the same cost cells, so the rows
// are counted by key and each pass, oldest first, spends one: a row of its own cells first, else one of its logged ones.
//
// # Errors
//
// Where a pass has no wall, tokens or check cell.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_answers_pass
pub fn unanswered(passes: &[Pass], ledger_text: &str) -> Result<Vec<Pass>, String> {
    let mut rows: HashMap<RowKey, usize> = HashMap::new();
    for key in measured_cells(ledger_text)
        .into_iter()
        .filter_map(|(_, c)| row_key(&c))
    {
        *rows.entry(key).or_default() += 1;
    }
    let mut out = Vec::new();
    for p in passes {
        let mut cells = vec![(required(p, "wall")?, required(p, "tokens")?)];
        if let Some(pair) = field(p, "logged").and_then(|l| l.split_once(" | ")) {
            cells.push(pair);
        }
        let check = norm(required(p, "check")?);
        let spent = cells
            .iter()
            .map(|(w, k)| (check.clone(), norm(w), norm(k)))
            .find(|key| rows.get(key).is_some_and(|n| *n > 0));
        match spent.and_then(|key| rows.get_mut(&key)) {
            Some(n) => *n -= 1,
            None => out.push(p.clone()),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
