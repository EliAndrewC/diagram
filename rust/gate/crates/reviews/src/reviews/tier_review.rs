//! THE TIER REVIEW'S FINDINGS LOG (feature 464 T06; FR-012 as amended 2026-11-28, late evening): at the tier `review-tier` names
//! (`l7r_shared::tiers::ReviewTier`, develop-to-main to start) ONE plan-review dispatch reads the `Decisions:` lists and the code of
//! every change the tier lands (the lane crate's `review` writes its bundle), and its reply is recorded here, in
//! `l7r-lane/findings.jsonl` of the git common directory, one JSON line a transition:
//!
//! - `reviewed` - `batch`, `changes` (the done commits read), `findings` (the ids it filed), `verdict` (`CLEAR` or `FINDINGS`);
//! - `finding` - `id` (`f<n>`, one past the file's highest), `batch`, `commit`, `feature`, `tasks`, `class` ([`Class`]), `dependent`
//!   (a change built on it had to change), `occurred` (the wrong case had happened before the fix), `text`;
//! - `fixed` - `batch`, `ids`, `commit` (the fix-up's commit that answered them).
//!
//! A FINDING IS A RED of the tier (FR-012: "`main` moves only on a green batch, the review included"), fixed by FR-004's one fix-up
//! builder on top of the batch as a coverage or lint red is: [`state`] reads a batch as `Owed` (no `reviewed` line), `Red` (a
//! finding no `fixed` line answers) or `Green`. A fixed batch is not reviewed again: the fix-up's delta is gated by the checks the
//! batch runs again (the algorithmically easier route; the record is silent on a second round).
//!
//! NEVER A BARE COUNT (the GM, 2026-11-28: "number of code changes is the wrong metric unless we are classifying those code
//! changes"): a finding is refused unless its reply line names its class and both yes/no answers, and [`counts`] gives the process
//! reviewer's figures a class at a time, each with its dependent and occurred counts. The classes are the session's rubric of
//! 2026-11-28 (`dev/measurements/2026-11-28/review-blocks-classified/results.md`: edge, interface, internal redo, scope only, prose
//! only).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// The log's file, in the lane's directory of the git common directory.
pub const FILE: &str = "findings.jsonl";
/// A reply's finding line opens so: `FINDING <commit> | <class> | dependent: yes|no | occurred: yes|no | <text>`.
pub const FINDING: &str = "FINDING ";
/// A reply's verdict line opens so: `VERDICT: CLEAR` or `VERDICT: FINDINGS`.
pub const VERDICT: &str = "VERDICT:";

/// A finding's class (FR-012's five, in its order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// An edge case inside the task: nothing built on it changes.
    Edge,
    /// The mechanism redone.
    Redo,
    /// An interface others use changed.
    Interface,
    /// Scope only: the task did more or less than its line.
    Scope,
    /// Prose only: a comment, a doc, a message.
    Prose,
}

impl Class {
    /// Every class, in FR-012's order.
    pub const ALL: [Self; 5] = [
        Self::Edge,
        Self::Redo,
        Self::Interface,
        Self::Scope,
        Self::Prose,
    ];

    /// The word a reply and the log write.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Edge => "edge",
            Self::Redo => "redo",
            Self::Interface => "interface",
            Self::Scope => "scope",
            Self::Prose => "prose",
        }
    }

    /// What the word means, for the bundle's rubric and the figures' rows.
    #[must_use]
    pub const fn means(self) -> &'static str {
        match self {
            Self::Edge => "an edge case inside the task",
            Self::Redo => "the mechanism redone",
            Self::Interface => "an interface others use changed",
            Self::Scope => "scope only",
            Self::Prose => "prose only",
        }
    }

    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.word() == word)
    }
}

/// A change the review read: its done commit, and the hand-in's feature and tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub commit: String,
    pub feature: String,
    pub tasks: Vec<String>,
}

/// One finding of a reply, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub commit: String,
    pub class: Class,
    pub dependent: bool,
    pub occurred: bool,
    pub text: String,
}

/// A batch's review as the log reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// No `reviewed` line: the dispatch is owed.
    Owed,
    /// Findings no `fixed` line answers, by id: a red of the tier, each a unit `review <id> <class>`.
    Red(Vec<(String, Class)>),
    Green,
}

impl State {
    /// The red units, as the batch's `run` line and the fix-up's brief name them.
    #[must_use]
    pub fn units(&self) -> Vec<String> {
        match self {
            Self::Red(open) => open
                .iter()
                .map(|(id, c)| format!("review {id} {}", c.word()))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// The log under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(l7r_shared::lane_wake::DIR).join(FILE)
}

/// Every line of the log; a line that does not parse is passed over.
#[must_use]
pub fn read(common: &Path) -> Vec<Value> {
    std::fs::read_to_string(path(common))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn append(common: &Path, lines: &[Value]) -> Result<(), String> {
    let file = path(common);
    let text = lines.iter().fold(String::new(), |mut t, l| {
        let _ = writeln!(t, "{l}");
        t
    });
    std::fs::create_dir_all(file.parent().unwrap_or(common))
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&file)
        })
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("tier review: {}: {e}", file.display()))
}

fn yes_no(field: &str, name: &str) -> Result<bool, String> {
    match field
        .strip_prefix(name)
        .and_then(|r| r.strip_prefix(':'))
        .map(str::trim)
    {
        Some("yes") => Ok(true),
        Some("no") => Ok(false),
        _ => Err(format!("`{field}` is not `{name}: yes` or `{name}: no`")),
    }
}

/// The reply's findings and its verdict line (the module's doc), each finding's commit one of `changes` (a prefix of it). The
/// reply's other lines are the reviewer's reasoning, kept in its file and not read.
///
/// # Errors
///
/// No verdict line, `CLEAR` beside a finding or `FINDINGS` with none, and each finding line that names no change of the batch, no
/// class of the five or not both yes/no answers - every such line named, so the reviewer's reply is mended once.
pub fn parse(reply: &str, changes: &[Change]) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    let mut verdict = None;
    for line in reply.lines().map(str::trim) {
        if let Some(v) = line.strip_prefix(VERDICT) {
            verdict = Some(v.trim().to_owned());
            continue;
        }
        let Some(rest) = line.strip_prefix(FINDING) else {
            continue;
        };
        match finding(rest, changes) {
            Ok(f) => found.push(f),
            Err(e) => wrong.push(format!("  {line}\n    {e}")),
        }
    }
    match verdict.as_deref() {
        None => wrong.push(format!(
            "  no `{VERDICT} CLEAR` or `{VERDICT} FINDINGS` line"
        )),
        Some("CLEAR") if !found.is_empty() => wrong.push(format!(
            "  `{VERDICT} CLEAR` beside {} finding line(s)",
            found.len()
        )),
        Some("FINDINGS") if found.is_empty() && wrong.is_empty() => {
            wrong.push(format!("  `{VERDICT} FINDINGS` with no `{FINDING}` line"));
        }
        Some("CLEAR" | "FINDINGS") => {}
        Some(v) => wrong.push(format!("  `{VERDICT} {v}` is neither CLEAR nor FINDINGS")),
    }
    if wrong.is_empty() {
        return Ok(found);
    }
    Err(format!(
        "tier review: the reply is not recorded - each finding is `{FINDING}<commit> | <class> | dependent: yes|no | occurred: yes|no | <what is wrong>`, the class one of {}:\n{}\n",
        Class::ALL.map(Class::word).join(", "),
        wrong.join("\n")
    ))
}

fn finding(rest: &str, changes: &[Change]) -> Result<Finding, String> {
    let fields: Vec<&str> = rest.splitn(5, '|').map(str::trim).collect();
    let [commit, class, dependent, occurred, text] = fields.as_slice() else {
        return Err("not five fields split by |".to_owned());
    };
    let named: Vec<&Change> = changes
        .iter()
        .filter(|c| !commit.is_empty() && c.commit.starts_with(commit))
        .collect();
    let [change] = named.as_slice() else {
        return Err(format!("`{commit}` names no one change of the batch"));
    };
    let class = Class::of(class).ok_or_else(|| format!("`{class}` is no class"))?;
    Ok(Finding {
        commit: change.commit.clone(),
        class,
        dependent: yes_no(dependent, "dependent")?,
        occurred: yes_no(occurred, "occurred")?,
        text: (*text).to_owned(),
    })
}

/// The reply recorded for `batch`: its findings (each with its ids), then the `reviewed` line; the ids filed.
///
/// # Errors
///
/// A reply [`parse`] refuses, or the log that cannot be written.
pub fn record(
    common: &Path,
    now: &str,
    batch: &str,
    changes: &[Change],
    reply: &str,
) -> Result<Vec<String>, String> {
    let found = parse(reply, changes)?;
    let log = read(common);
    let highest = log
        .iter()
        .filter_map(|l| l["id"].as_str()?.strip_prefix('f')?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    let mut ids = Vec::new();
    for (n, f) in (highest + 1..).zip(&found) {
        let id = format!("f{n}");
        let change = changes.iter().find(|c| c.commit == f.commit);
        lines.push(json!({"utc": now, "event": "finding", "id": id, "batch": batch, "commit": f.commit,
            "feature": change.map(|c| c.feature.clone()), "tasks": change.map(|c| c.tasks.clone()),
            "class": f.class.word(), "dependent": f.dependent, "occurred": f.occurred, "text": f.text}));
        ids.push(id);
    }
    let verdict = if ids.is_empty() { "CLEAR" } else { "FINDINGS" };
    let commits: Vec<&str> = changes.iter().map(|c| c.commit.as_str()).collect();
    lines.push(json!({"utc": now, "event": "reviewed", "batch": batch, "changes": commits, "findings": ids, "verdict": verdict}));
    append(common, &lines)?;
    Ok(ids)
}

/// The fix-up's `commit` recorded as answering every finding of `batch` still open; the ids it answered.
///
/// # Errors
///
/// A batch with no finding open, or the log that cannot be written.
pub fn fixed(common: &Path, now: &str, batch: &str, commit: &str) -> Result<Vec<String>, String> {
    let State::Red(open) = state(&read(common), batch) else {
        return Err(format!("tier review: batch {batch} has no finding open\n"));
    };
    let ids: Vec<String> = open.into_iter().map(|(id, _)| id).collect();
    append(
        common,
        &[json!({"utc": now, "event": "fixed", "batch": batch, "ids": ids, "commit": commit})],
    )?;
    Ok(ids)
}

/// `batch`'s review as the log `log` reads it (the module's doc).
#[must_use]
pub fn state(log: &[Value], batch: &str) -> State {
    let own: Vec<&Value> = log.iter().filter(|l| l["batch"] == batch).collect();
    if !own.iter().any(|l| l["event"] == "reviewed") {
        return State::Owed;
    }
    let answered: Vec<&str> = own
        .iter()
        .filter(|l| l["event"] == "fixed")
        .flat_map(|l| l["ids"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    let open: Vec<(String, Class)> = own
        .iter()
        .filter(|l| l["event"] == "finding")
        .filter_map(|l| {
            Some((
                l["id"].as_str()?.to_owned(),
                Class::of(l["class"].as_str()?)?,
            ))
        })
        .filter(|(id, _)| !answered.contains(&id.as_str()))
        .collect();
    if open.is_empty() {
        State::Green
    } else {
        State::Red(open)
    }
}

/// One class's figures: its findings, how many a dependent had to change for, how many had occurred before the fix.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Count {
    pub findings: usize,
    pub dependent: usize,
    pub occurred: usize,
}

/// The process reviewer's figures (the module's doc): each class's [`Count`] over the log, every class present, and the batches
/// reviewed.
#[must_use]
pub fn counts(log: &[Value]) -> (BTreeMap<Class, Count>, usize) {
    let mut out: BTreeMap<Class, Count> = Class::ALL
        .into_iter()
        .map(|c| (c, Count::default()))
        .collect();
    for l in log.iter().filter(|l| l["event"] == "finding") {
        let Some(c) = l["class"].as_str().and_then(Class::of) else {
            continue;
        };
        let n = out.entry(c).or_default();
        n.findings += 1;
        n.dependent += usize::from(l["dependent"] == true);
        n.occurred += usize::from(l["occurred"] == true);
    }
    let reviewed = log.iter().filter(|l| l["event"] == "reviewed").count();
    (out, reviewed)
}

/// [`counts`] as the figures' table: a row a class, never a bare total.
#[must_use]
pub fn figures(log: &[Value]) -> String {
    let (by, reviewed) = counts(log);
    let mut out = format!(
        "tier review findings, by class, over {reviewed} batch review(s) (l7r-lane/{FILE}):\n"
    );
    let _ = writeln!(
        out,
        "  {:<10} {:>8} {:>10} {:>9}  meaning",
        "class", "findings", "dependent", "occurred"
    );
    for (c, n) in by {
        let _ = writeln!(
            out,
            "  {:<10} {:>8} {:>10} {:>9}  {}",
            c.word(),
            n.findings,
            n.dependent,
            n.occurred,
            c.means()
        );
    }
    out
}

#[cfg(test)]
mod tests;
