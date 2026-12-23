// THE TIER REVIEW'S FINDINGS LOG (feature 464 T06; FR-012 as amended 2026-11-28, late evening): at the tier `review-tier` names
// (`l7r_lane::tiers::ReviewTier`, develop-to-main to start) ONE plan-review dispatch reads the `Decisions:` lists and the code of
// every change the tier lands (the lane crate's `review` writes its bundle), and its reply is recorded here, in
// `l7r-lane/findings.jsonl` of the git common directory, one JSON line a transition:
//
// - `reviewed` - `batch`, `changes` (the done commits read), `findings` (the ids it filed), `verdict` (`CLEAR` or `FINDINGS`);
// - `finding` - `id` (`f<n>`, one past the file's highest), `batch`, `commit`, `feature`, `tasks`, `class` ([`Class`]), `dependent`
//   (a change built on it had to change), `occurred` (the wrong case had happened before the fix), `text`;
// - `fixed` - `batch`, `ids` (the findings the fix-up answered), `open` (those it left open), `findings` (the ids filed on the
//   fix-up's own commit), `commit` (the fix-up's commit), `checked` true;
// - `voided` - `batch`, `commit`: the fix-up's commit dropped from the batch (a cut's candidate could not take it again), so its
//   `fixed` line answers nothing, and the findings filed on that commit are moot (464 T72: its code is out of the batch);
// - `deferred` - `batch`, `id`, `task` (`<feature> T<n>`): a finding a fix-up check carried (`stops: no`) filed as that follow-up
//   task, which is its answer whatever becomes of the fix-up ([`defer`], 468 T106).
//
// A FINDING IS A RED of the tier (FR-012: "`main` moves only on a green batch, the review included"), fixed by FR-004's one fix-up
// builder on top of the batch as a coverage or lint red is: [`state`] reads a batch as `Owed` (no `reviewed` line), `Red` (a
// finding no `fixed` line answers) or `Green`.
// A finding of a class [`CARRIED`] names (`edge`; 468 T165, a trial, `prose` held back by its guard) is no red once carried: the
// lane's record files it as a task and writes its `deferred` (or `folded`) line at once, which answers it, so its batch draws no fix-up for it.
// Its `finding` line is written marked `carrying`, which answers it from that line on, so no poll reads it red while it is filed;
// a carry that fails writes `uncarried` and it is red again (468 T180, [`carrying`]); so is one whose record ended before its
// carry did, killed between the finding and its filing (468 T182: the mark holds only while its record holds the batch's lock).
//
// THE FIX-UP IS CHECKED BEFORE IT ANSWERS ANYTHING (464 T28, the tier review's 5bd10f8d1c): a `fixed` line is written only from a
// reply to the fix-up check ([`check_text`], one smaller read than the batch's review: the open findings, then the fix-up's own
// `Decisions:` list and diff) that names each open finding `ANSWERED` or `OPEN` and may file `FINDING` lines on the fix-up's own
// commit ([`check`]). A finding left `OPEN` stays red: the fix-up being spent, it is the red the fix-up's gate repeats, which ejects
// its change (FR-004). WHY a reply and not the fix-up's arrival: an arrival says nothing of whether the finding was answered, and
// the fix-up's own code and Decisions list are a change the tier lands. A `fixed` line written before 464 T28 (no `checked`) still
// answers its ids. A `voided` commit's `fixed` line answers nothing (464 T28, the review's 8fce3dbb2f): the findings it answered
// are red again, the ones filed on it moot (464 T72).
//
// A FINDING ON THE FIX-UP'S OWN COMMIT SAYS WHETHER IT STOPS THE BATCH (464 T64, the round arbiter's ruling `ask:lane-24-fixup`,
// 2026-11-29): its line carries `stops: yes|no`, yes only for a wrong outcome on main - a guard letting through what it should
// hold, a crash or hang, a wrong answer, a red test. A `stops: no` one (an over-refusal with its named escape, a stale box or record
// nit, a scope point, prose) is CARRIED: the `fixed` line names it under `carried`, which answers it as `ids` does, so a batch whose
// own findings are all `stops: no` is green and lands, each carried finding filed as a task (the lane's `review fixed`). WHY: lane-22,
// lane-23 and lane-24 each ended, or were held for a hand-written `fixed` line, over a fix-up's own findings that were no wrong
// outcome on main - about an hour each, and each batch after them grew.
//
// THE CHECK ALWAYS SAYS WHETHER IT STOPS (464 T124): each `OPEN` line says `stops: yes|no` before its text, as a finding line
// does, and the reply carries ONE `STOPS: yes|no` line, yes exactly where some `OPEN` or `FINDING` line says `stops: yes`; either
// missing, or a `STOPS:` line its lines do not bear out, is a form error [`check`] names. An open finding marked `stops: no` (a
// stale task line, a scope point) is CARRIED as a fix-up's own `stops: no` finding is - under the `fixed` line's `carried` - so
// the batch is green and the finding is filed as a task. WHY: lane-34's f56, a scope finding a stale task line alone answered,
// was left `OPEN` with no `stops:` field anywhere in the reply, so the batch could only end, and the session restated the box and
// landed it by the direct route (2026-11-30 ~07:30Z).
//
// NEVER A BARE COUNT (the GM, 2026-11-28: "number of code changes is the wrong metric unless we are classifying those code
// changes"): a finding is refused unless its reply line names its class and both yes/no answers, and [`counts`] gives the process
// reviewer's figures a class at a time, each with its dependent and occurred counts. The classes are the session's rubric of
// 2026-11-28 (`docs/process/BUILDER_PRE_REVIEW/measurements/2026-11-28/review-blocks-classified/results.md`: edge, interface, internal
// redo, scope only, prose only).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

// The log's file, in the lane's directory of the git common directory.
pub const FILE: &str = "findings.jsonl";
// A reply's finding line opens so: `FINDING <commit> | <class> | dependent: yes|no | occurred: yes|no | <text>`; on a fix-up
// check's reply, `stops: yes|no` before the text (464 T64).
pub const FINDING: &str = "FINDING ";
// A reply's verdict line opens so: `VERDICT: CLEAR` or `VERDICT: FINDINGS`.
pub const VERDICT: &str = "VERDICT:";
// A fix-up check's line for an open finding it answered: `ANSWERED <id> | <how>`.
pub const ANSWERED: &str = "ANSWERED ";
// A fix-up check's line for an open finding it left open: `OPEN <id> | stops: yes|no | <what is still wrong>` (464 T124).
pub const OPEN: &str = "OPEN ";
// A fix-up check's line saying whether the batch stops: `STOPS: yes` or `STOPS: no` (464 T124).
pub const STOPS: &str = "STOPS:";

// A finding's class (FR-012's five, in its order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    // An edge case inside the task: nothing built on it changes.
    Edge,
    // The mechanism redone.
    Redo,
    // An interface others use changed.
    Interface,
    // Scope only: the task did more or less than its line.
    Scope,
    // Prose only: a comment, a doc, a message.
    Prose,
}

impl Class {
    // Every class, in FR-012's order.
    pub const ALL: [Self; 5] = [
        Self::Edge,
        Self::Redo,
        Self::Interface,
        Self::Scope,
        Self::Prose,
    ];

    // The word a reply and the log write.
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

    // What the word means, for the bundle's rubric and the figures' rows.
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

// The classes a batch's OWN review carries as tasks rather than fixing in place (468 T165; the GM, 2026-12-05, his fifty-fourth
// message: fix-in-place applied past its use, and his follow-up: "Your other ideas are all good"): the lane's record files each
// as a task tied to its commit (a trivial one folded, 468 T152) and defers the finding to it, so it holds nothing and draws no
// fix-up; `redo`, `interface` and `scope` stay the batch's red. A TRIAL (`docs/process/process-decisions.md`): its deciding metric is
// landing throughput, its guard the tooling filed-to-closed ratio against the forty-ninth message's 0.7 bar - read at 0.92 before
// the trial, already past it, so `prose` stays fix-in-place (the task line's bar applied as written; review f239) and `edge` alone
// is carried.
// PROCESS: EDGE_FINDING_CARRIED_AS_TASK.edge_carried
// PROCESS: EDGE_FINDING_CARRIED_AS_TASK.others_in_place
// PROCESS: EDGE_FINDING_CARRIED_AS_TASK.prose_held_back
pub const CARRIED: [Class; 1] = [Class::Edge];

// A change the review read: its done commit, and the hand-in's feature and tasks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub commit: String,
    pub feature: String,
    pub tasks: Vec<String>,
}

// One finding of a reply, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub commit: String,
    pub class: Class,
    pub dependent: bool,
    pub occurred: bool,
    // A fix-up check's finding on the fix-up's own commit: whether it stops the batch (a wrong outcome on main, 464 T64); `None`
    // on the batch's own review, whose line has no such field.
    pub stops: Option<bool>,
    pub text: String,
}

// A batch's review as the log reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    // No `reviewed` line: the dispatch is owed.
    Owed,
    // Findings no `fixed` line answers, by id: a red of the tier, each a unit `review <id> <class>`.
    Red(Vec<(String, Class)>),
    Green,
}

impl State {
    // The red units, as the batch's `run` line and the fix-up's brief name them.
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

// The log under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    common.join(l7r_base::names::LANE_DIR).join(FILE)
}

// Every line of the log; a line that does not parse is passed over, and the mark of a carry whose record ended before it did is
// left off, its finding red (468 T182, [`carrying`]).
#[must_use]
pub fn read(common: &Path) -> Vec<Value> {
    read_by(common, &|batch| carrying::live(common, batch))
}

// [`read`] with which batches' carrying records are `live` handed in (491 T44).
fn read_by(common: &Path, live: carrying::Live) -> Vec<Value> {
    let mut log = raw(common);
    carrying::settle(live, &mut log);
    log
}

// Every line of the log as written.
fn raw(common: &Path) -> Vec<Value> {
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

// A reply's lines, each trimmed, a `FINDING` or `OPEN` line with the lines below it to the next blank line or line of the reply's
// form (`FINDING`, `OPEN`, `ANSWERED`, `VERDICT:`, `STOPS:`) as its own, joined by line breaks. WHY (477 T140): lane-286's f363
// ended `did not cite in:` with its four rows on the lines below, and the finding was stored and carried cut at the colon.
fn entries(reply: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for line in reply.lines().map(str::trim) {
        let form = [FINDING, OPEN, ANSWERED, VERDICT, STOPS]
            .iter()
            .any(|p| line.starts_with(p));
        match out.last_mut() {
            Some(last) if open && !form && !line.is_empty() => {
                last.push('\n');
                last.push_str(line);
            }
            _ => {
                open = line.starts_with(FINDING) || line.starts_with(OPEN);
                out.push(line.to_owned());
            }
        }
    }
    out
}

// The reply's findings and its verdict line (the module's doc), each finding's commit one of `changes` (a prefix of it); a
// finding's text runs on over the lines below it ([`entries`]). The reply's other lines are the reviewer's reasoning, kept in its
// file and not read.
//
// # Errors
//
// No verdict line, `CLEAR` beside a finding or `FINDINGS` with none, and each finding line that names no change of the batch, no
// class of the five or not both yes/no answers - every such line named, so the reviewer's reply is mended once.
pub fn parse(reply: &str, changes: &[Change]) -> Result<Vec<Finding>, String> {
    let mut found = Vec::new();
    let mut wrong = Vec::new();
    let mut verdict = None;
    for line in entries(reply) {
        let line = line.as_str();
        if let Some(v) = line.strip_prefix(VERDICT) {
            verdict = Some(v.trim().to_owned());
            continue;
        }
        let Some(rest) = line.strip_prefix(FINDING) else {
            continue;
        };
        match finding(rest, changes, false) {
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

// One finding line's fields after `FINDING `; `stops` where the line is a fix-up check's, whose sixth field is `stops: yes|no`.
fn finding(rest: &str, changes: &[Change], stops: bool) -> Result<Finding, String> {
    let n = if stops { 6 } else { 5 };
    let fields: Vec<&str> = rest.splitn(n, '|').map(str::trim).collect();
    let (commit, class, dependent, occurred, said, text) = match fields.as_slice() {
        [commit, class, dependent, occurred, text] if !stops => {
            (commit, class, dependent, occurred, None, text)
        }
        [commit, class, dependent, occurred, said, text] if stops => {
            (commit, class, dependent, occurred, Some(said), text)
        }
        _ if stops => return Err(
            "not six fields split by | (a fix-up's finding says `stops: yes|no` before its text)"
                .to_owned(),
        ),
        _ => return Err("not five fields split by |".to_owned()),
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
        stops: said.map(|s| yes_no(s, "stops")).transpose()?,
        text: (*text).to_owned(),
    })
}

// The reply recorded for `batch`: its findings (each with its ids), then the `reviewed` line; the ids filed.
//
// # Errors
//
// A reply [`parse`] refuses, or the log that cannot be written.
pub fn record(
    common: &Path,
    now: &str,
    batch: &str,
    changes: &[Change],
    reply: &str,
) -> Result<Vec<String>, String> {
    let found = parse(reply, changes)?;
    let (lines, ids) = filed(&read(common), now, batch, changes, &found);
    written(common, (now, batch), changes, lines, &ids)?;
    Ok(ids)
}

// [`record`] by a caller that carries each finding of a [`CARRIED`] class (the lane's record): those findings written marked
// carrying, answered from that line on (468 T180, [`carrying`]) while the [`carrying::Hold`] it returns lives - the caller keeps
// it to the end of its carry (468 T182). Each earlier carry its record left stranded is written `uncarried` first.
//
// # Errors
//
// [`record`]'s, or the batch's lock not taken ([`carrying`]).
pub fn record_carrying(
    common: &Path,
    now: &str,
    batch: &str,
    changes: &[Change],
    reply: &str,
) -> Result<(Vec<String>, carrying::Hold), String> {
    let found = parse(reply, changes)?;
    let hold = carrying::hold(common, batch)?;
    let live = |b: &str| carrying::live(common, b);
    let ids = carried(common, (now, batch), changes, &found, &live)?;
    Ok((ids, hold))
}

// [`record_carrying`]'s lines written once its batch's lock is held: the earlier carries stranded by a record no longer `live`
// uncarried, then `found`, the [`CARRIED`] classes marked; the ids filed (491 T44).
fn carried(
    common: &Path,
    (now, batch): (&str, &str),
    changes: &[Change],
    found: &[Finding],
    live: carrying::Live,
) -> Result<Vec<String>, String> {
    let log = raw(common);
    let mut lines = carrying::stranded_lines(live, now, &log, batch);
    let (mut own, ids) = filed(&log, now, batch, changes, found);
    carrying::mark(&mut own);
    lines.extend(own);
    written(common, (now, batch), changes, lines, &ids)?;
    Ok(ids)
}

// `lines` appended with batch `batch`'s `reviewed` line after them, its findings `ids`.
fn written(
    common: &Path,
    (now, batch): (&str, &str),
    changes: &[Change],
    mut lines: Vec<Value>,
    ids: &[String],
) -> Result<(), String> {
    let verdict = if ids.is_empty() { "CLEAR" } else { "FINDINGS" };
    let commits: Vec<&str> = changes.iter().map(|c| c.commit.as_str()).collect();
    lines.push(json!({"utc": now, "event": "reviewed", "batch": batch, "changes": commits, "findings": ids, "verdict": verdict}));
    append(common, &lines)
}

// The `finding` lines of `found` for `batch`, their ids one past the highest of `log`, each with its change of `changes`.
fn filed(
    log: &[Value],
    now: &str,
    batch: &str,
    changes: &[Change],
    found: &[Finding],
) -> (Vec<Value>, Vec<String>) {
    let highest = log
        .iter()
        .filter_map(|l| l["id"].as_str()?.strip_prefix('f')?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    let mut ids = Vec::new();
    for (n, f) in (highest + 1..).zip(found) {
        let id = format!("f{n}");
        let change = changes.iter().find(|c| c.commit == f.commit);
        lines.push(json!({"utc": now, "event": "finding", "id": id, "batch": batch, "commit": f.commit,
            "feature": change.map(|c| c.feature.clone()), "tasks": change.map(|c| c.tasks.clone()),
            "class": f.class.word(), "dependent": f.dependent, "occurred": f.occurred, "text": f.text}));
        if let (Some(stops), Some(l)) = (f.stops, lines.last_mut()) {
            l["stops"] = json!(stops);
        }
        ids.push(id);
    }
    (lines, ids)
}

// A fix-up check's reply, parsed: the open findings it answered and those it left open, by id, and its findings on the fix-up's
// own commit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Checked {
    pub answered: Vec<String>,
    // The open findings left open that stop the batch (`stops: yes`).
    pub open: Vec<String>,
    // The open findings left open that stop nothing (`stops: no`, 464 T124), each with what the check says is still wrong:
    // carried, as a `stops: no` finding is.
    pub carried: Vec<(String, String)>,
    pub found: Vec<Finding>,
}

impl Checked {
    // Whether `id` is named already, answered, open or carried.
    fn named(&self, id: &str) -> bool {
        self.answered.iter().chain(&self.open).any(|a| a == id)
            || self.carried.iter().any(|(c, _)| c == id)
    }
}

// The fix-up check's reply (the module's doc): every id of `open` named once, `ANSWERED` or `OPEN`, each `FINDING` line on the
// fix-up's `commit`, its verdict - `CLEAR` only where every finding is answered and none is filed - and its `STOPS:` line.
//
// # Errors
//
// An open finding named twice or not at all, an id that is not open, an `OPEN` line with no `stops: yes|no`, a finding line
// [`parse`] would refuse or that names another commit, no verdict or `STOPS:` line, or one the lines do not bear out - every such
// line named.
pub fn check(reply: &str, open: &[(String, Class)], commit: &str) -> Result<Checked, String> {
    let fixup = [Change {
        commit: commit.to_owned(),
        feature: String::new(),
        tasks: Vec::new(),
    }];
    let mut out = Checked::default();
    let mut wrong = Vec::new();
    let mut verdict = None;
    let mut said_stops = None;
    for line in entries(reply) {
        let line = line.as_str();
        if let Some(v) = line.strip_prefix(VERDICT) {
            verdict = Some(v.trim().to_owned());
        } else if let Some(v) = line.strip_prefix(STOPS) {
            said_stops = Some(v.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix(FINDING) {
            match finding(rest, &fixup, true) {
                Ok(f) => out.found.push(f),
                Err(e) => wrong.push(format!("  {line}\n    {e}")),
            }
        } else if let Some((said, rest)) = line
            .strip_prefix(ANSWERED)
            .map(|r| (true, r))
            .or_else(|| line.strip_prefix(OPEN).map(|r| (false, r)))
        {
            let mut fields = rest.split('|').map(str::trim);
            let id = fields.next().unwrap_or_default().to_owned();
            let stops = (!said).then(|| yes_no(fields.next().unwrap_or_default(), "stops"));
            if !open.iter().any(|(o, _)| *o == id) {
                wrong.push(format!("  {line}\n    `{id}` is no finding open"));
            } else if out.named(&id) {
                wrong.push(format!("  {line}\n    `{id}` is named twice"));
            } else {
                match stops {
                    None => out.answered.push(id),
                    Some(Ok(true)) => out.open.push(id),
                    Some(Ok(false)) => {
                        let why = fields.collect::<Vec<_>>().join(" | ");
                        out.carried.push((id, why));
                    }
                    Some(Err(_)) => wrong.push(format!(
                        "  {line}\n    `{OPEN}{id}` says no `stops: yes|no` before its text"
                    )),
                }
            }
        }
    }
    for (id, _) in open {
        if !out.named(id) && !wrong.iter().any(|w| w.contains(&format!("`{OPEN}{id}`"))) {
            wrong.push(format!("  no `{ANSWERED}{id}` or `{OPEN}{id}` line"));
        }
    }
    let clear = out.open.is_empty() && out.carried.is_empty() && out.found.is_empty();
    match verdict.as_deref() {
        Some("CLEAR") if clear => {}
        Some("FINDINGS") if !clear => {}
        Some(v @ ("CLEAR" | "FINDINGS")) => wrong.push(format!(
            "  `{VERDICT} {v}` beside {} open and {} finding line(s)",
            out.open.len() + out.carried.len(),
            out.found.len()
        )),
        Some(v) => wrong.push(format!("  `{VERDICT} {v}` is neither CLEAR nor FINDINGS")),
        None => wrong.push(format!(
            "  no `{VERDICT} CLEAR` or `{VERDICT} FINDINGS` line"
        )),
    }
    let stopping = out.open.len() + out.found.iter().filter(|f| f.stops == Some(true)).count();
    match said_stops.as_deref() {
        Some("yes") if stopping > 0 => {}
        Some("no") if stopping == 0 => {}
        Some(v @ ("yes" | "no")) => wrong.push(format!(
            "  `{STOPS} {v}` beside {stopping} line(s) saying `stops: yes`"
        )),
        Some(v) => wrong.push(format!("  `{STOPS} {v}` is neither yes nor no")),
        None => wrong.push(format!("  no `{STOPS} yes` or `{STOPS} no` line")),
    }
    if wrong.is_empty() {
        return Ok(out);
    }
    Err(format!(
        "tier review: the fix-up check's reply is not recorded - each open finding `{ANSWERED}<id> | <how>` or `{OPEN}<id> | stops: yes|no | <what is still wrong>`, a finding on the fix-up's own commit `{FINDING}<commit> | <class> | dependent: yes|no | occurred: yes|no | stops: yes|no | <what is wrong>`, and ONE `{STOPS} yes|no` line (yes where some line says `stops: yes`):\n{}\n",
        wrong.join("\n")
    ))
}

// The fix-up check of batch `batch` (the module's doc) for its open findings `open`, the folds of earlier batches handed to its
// fix-up `folds` ([`fold::handed`], 468 T152) and the fix-up's commit, `commit`, `shown` its subject, Decisions list and diff as
// the batch's bundle shows a change: the text its one dispatch reads.
#[must_use]
pub fn check_text(
    batch: &str,
    commit: &str,
    open: &[(String, String, String)],
    folds: &[fold::Folded],
    shown: &str,
) -> String {
    let mut out = format!("# The fix-up check of batch {batch}\n\n");
    let _ = writeln!(out, "MODE 4 (plan review), the fix-up check (feature 464 T28; FR-004, FR-012): the batch's tier review filed the finding(s) below, and the batch's ONE fix-up builder's commit {commit} claims to answer them. Read the fix-up against each finding: has it fixed what the finding names? Then judge the fix-up's own `Decisions:` list and code as the batch's review judges a change - find what is WRONG, never a difference of taste.\n");
    out.push_str("Reply with one line an open finding, exactly so:\n\n");
    let _ = writeln!(
        out,
        "    {ANSWERED}<id> | <how the fix-up answers it>\n    {OPEN}<id> | stops: yes|no | <what is still wrong>\n"
    );
    out.push_str("A finding a restated task line answers (a box claiming what the code does not do, the behavior fine: docs/process/feature-work/part-2.md) is ANSWERED by the fix-up's restated task line; one left open says `stops:` as a finding line does below - `stops: no` carries it as a task while the batch lands.\n\n");
    // 468 T91 (the GM 2026-12-03: "Changing behavior in small ways seems okay if it's small for these kinds of things to me")
    out.push_str("The fix-up may make a small behavior fix a finding names (an error path's give-back, a regex edge case, a missed read), with its test, in the batch's own files: judge it as the batch's review judges a change. A finding its `Decisions:` list says one pass cannot fix is `OPEN`, the reason it gives in your text - the task filed for it carries that text.\n\n");
    let _ = writeln!(out, "and for anything wrong in the fix-up's own list or code, `{FINDING}{} | <class> | dependent: yes|no | occurred: yes|no | stops: yes|no | <what is wrong and the fix>` (the class one of {}). `stops: yes` ONLY for a wrong outcome on main - a guard letting through what it should hold, a crash or hang, a wrong answer, a red test - which ends the batch; `stops: no` for the rest (an over-refusal with a named escape, a stale box or record nit, a scope point, prose), filed as a task while the batch lands (the round arbiter's ask:lane-24-fixup). End with ONE line `{VERDICT} CLEAR` (every finding answered, none filed) or `{VERDICT} FINDINGS`, then ONE line `{STOPS} yes` or `{STOPS} no` - yes exactly where some line above says `stops: yes` - which every reply carries.\n", &commit[..commit.len().min(10)], Class::ALL.map(Class::word).join(", "));
    out.push_str("## The open findings\n\n");
    for (id, on, text) in open {
        let _ = writeln!(out, "- {id} (on {}): {text}", &on[..on.len().min(10)]);
    }
    // review f221 of lane-164: a fold mended outside the batch's files is the fix-up's ask, never a scope finding
    if !folds.is_empty() {
        out.push_str("\n## The folds handed to this fix-up
\nTrivial findings of earlier batches (468 T152), folded here in place of a task: the fix-up was asked to mend each where it still stands, OUTSIDE the batch's own files too - an edit mending one is in scope, no `scope` finding. One left unmended needs a line in its `Decisions:` list saying why; one left with no such line is a `prose` finding, `stops: no`. They are no open finding: give them no ANSWERED or OPEN line.\n\n");
        for f in folds {
            let _ = writeln!(
                out,
                "- folded {} of {} ({}): {}",
                f.id, f.batch, f.class, f.text
            );
        }
    }
    let _ = writeln!(out, "\n{shown}");
    out
}

// The fix-up check's `reply` recorded for `batch` (the module's doc): its findings on the fix-up's `commit`, then ONE `fixed` line
// naming the open findings it answered, those it left open and the `stops: no` findings it carries (464 T64), its own and the open ones (464 T124); the check as parsed,
// and the ids its findings were filed under, in its findings' order.
//
// # Errors
//
// A fix-up `commit` a cut voided (468 T85: its `fixed` line would answer nothing), a batch with no finding open, a reply [`check`]
// refuses, or the log that cannot be written.
pub fn fixed(
    common: &Path,
    now: &str,
    batch: &str,
    commit: &str,
    reply: &str,
) -> Result<(Checked, Vec<String>), String> {
    let log = read(common);
    let voided = |l: &&Value| {
        l["event"] == "voided"
            && l["batch"] == batch
            && same_commit(&l["commit"], &Value::from(commit))
    };
    if log.iter().any(|l| voided(&l)) {
        return Err(format!("tier review: batch {batch}'s fix-up {commit} was voided - a cut dropped it from the batch, so its check answers nothing (468 T85); the findings it would answer stay with their changes: make tier-review DO=state BATCH={batch}\n"));
    }
    let State::Red(open) = state(&log, batch) else {
        return Err(format!("tier review: batch {batch} has no finding open\n"));
    };
    let checked = check(reply, &open, commit)?;
    let fixup = [Change {
        commit: commit.to_owned(),
        feature: String::new(),
        tasks: Vec::new(),
    }];
    let (mut lines, ids) = filed(&log, now, batch, &fixup, &checked.found);
    let carried: Vec<&String> = ids
        .iter()
        .zip(&checked.found)
        .filter(|(_, f)| f.stops == Some(false))
        .map(|(id, _)| id)
        .chain(checked.carried.iter().map(|(id, _)| id))
        .collect();
    lines.push(json!({"utc": now, "event": "fixed", "batch": batch, "ids": checked.answered, "open": checked.open,
        "findings": ids, "carried": carried, "commit": commit, "checked": true}));
    append(common, &lines)?;
    Ok((checked, ids))
}

// Whether batch `batch`'s fix-up `commit` has had its check recorded, or was voided: nothing more is owed of it.
#[must_use]
pub fn checked(log: &[Value], batch: &str, commit: &str) -> bool {
    log.iter().any(|l| {
        l["batch"] == batch
            && l["commit"] == commit
            && (l["event"] == "fixed" || l["event"] == "voided")
    })
}

// The fix-up's `commit` VOIDED for `batch` (the module's doc): dropped from the batch, its `fixed` line answers nothing, so the
// findings it answered are red again. One line, where none voids it yet.
//
// # Errors
//
// The log that cannot be written.
pub fn void(common: &Path, now: &str, batch: &str, commit: &str) -> Result<(), String> {
    let log = read(common);
    let voided = |l: &Value| l["event"] == "voided" && l["batch"] == batch && l["commit"] == commit;
    if log.iter().any(voided) {
        return Ok(());
    }
    append(
        common,
        &[json!({"utc": now, "event": "voided", "batch": batch, "commit": commit})],
    )
}

// Batch `batch`'s finding `id` DEFERRED to the follow-up `task` filed for it (`<feature> T<n>`; the module's doc): one line, where
// none defers it yet. WHY its own line and not the `fixed` line's `carried` alone (468 T106; lane-125, 2026-12-03 07:32Z): a cut
// voided the fix-up whose check carried f180 - a before/after figure measurable only once 468 T106 ran on main, already filed as
// a task - so the void undid the carry, f180 read red again and ejected T106. The filed task answers a deferred finding, not the
// fix-up's code, so a void leaves it standing; the findings the fix-up's code answered are red again as before.
//
// # Errors
//
// The log that cannot be written.
pub fn defer(common: &Path, now: &str, batch: &str, id: &str, task: &str) -> Result<(), String> {
    let log = read(common);
    let deferred = |l: &Value| l["event"] == "deferred" && l["batch"] == batch && l["id"] == id;
    if log.iter().any(deferred) {
        return Ok(());
    }
    append(
        common,
        &[json!({"utc": now, "event": "deferred", "batch": batch, "id": id, "task": task})],
    )
}

// Each open finding of `batch` with the commit it is on and its text, for the fix-up check's bundle.
#[must_use]
pub fn open_findings(log: &[Value], batch: &str) -> Vec<(String, String, String)> {
    let State::Red(open) = state(log, batch) else {
        return Vec::new();
    };
    open.iter()
        .filter_map(|(id, _)| {
            let l = log.iter().find(|l| {
                l["event"] == "finding" && l["batch"] == batch && l["id"] == id.as_str()
            })?;
            Some((
                id.clone(),
                l["commit"].as_str().unwrap_or_default().to_owned(),
                l["text"].as_str().unwrap_or_default().to_owned(),
            ))
        })
        .collect()
}

// `batch`'s review as the log `log` reads it (the module's doc).
#[must_use]
pub fn state(log: &[Value], batch: &str) -> State {
    state_less(log, batch, &[])
}

// THE BATCH'S REVIEW AS IT STANDS (464 T138): [`state`] over the findings log of the git common directory `common`, each finding
// on a change the batch has EJECTED (an `eject` line of the lane's log naming `batch` and that change, [`ejected_from`]) answered
// by the ejection - so a review whose every finding is so answered is `Green`. WHY: the lane ejects the change a finding faults
// and runs the rest again, but the push's plan gate (`tier_review_owed_for` in the plan crate) read the findings log alone, still
// red, and refused `lane batch lane-41 (tier-review-red)` - a row naming no change, so the runner stopped (2026-11-30, attempt
// log `lane-41-2.log`). WHY this batch's ejections only: another batch's ejection of a commit says nothing of whether this batch
// still holds it. A change the batch's latest snapshot line HOLDS out of its candidate ([`held_from`]) is answered alike (468 T85):
// the runner's `spent()` reads its finding holding nothing and goes to land, while this read it red and the plan gate refused
// `lane batch lane-110 (tier-review-red)`, a row naming no change - the lane-41 stop again, for a held change (2026-12-02).
#[must_use]
pub fn standing(common: &Path, batch: &str) -> State {
    let lane = l7r_lane::lane_log::lines_of(&l7r_lane::lane_log::write::path(common));
    let mut out = ejected_from(&lane, batch);
    out.extend(held_from(&lane, batch));
    state_less(&read(common), batch, &out)
}

// The changes the lane's log `lane` says batch `batch` ejected: each `eject` line's `change` naming that batch.
#[must_use]
pub fn ejected_from(lane: &[Value], batch: &str) -> Vec<String> {
    lane.iter()
        .filter(|l| l["event"] == "eject" && l["batch"] == batch)
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect()
}

// The changes batch `batch`'s LATEST `snapshot` line of the lane's log `lane` holds out of its candidate (its `held` list; 468 T85):
// none where that line has no list. WHY the latest only: a later snapshot formed again takes back what an earlier one held.
#[must_use]
pub fn held_from(lane: &[Value], batch: &str) -> Vec<String> {
    lane.iter()
        .rev()
        .find(|l| l["event"] == "snapshot" && l["batch"] == batch)
        .and_then(|l| l["held"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str().map(str::to_owned))
        .collect()
}

// [`state`] with each finding on a commit of `ejected` answered ([`standing`]).
#[must_use]
pub fn state_less(log: &[Value], batch: &str, ejected: &[String]) -> State {
    let own: Vec<&Value> = log.iter().filter(|l| l["batch"] == batch).collect();
    if !own.iter().any(|l| l["event"] == "reviewed") {
        return State::Owed;
    }
    let answered = answered(&own);
    let out = |l: &&&Value| {
        ejected
            .iter()
            .any(|e| same_commit(&l["commit"], &Value::from(e.as_str())))
    };
    let open: Vec<(String, Class)> = own
        .iter()
        .filter(|l| l["event"] == "finding")
        .filter(|l| !out(l))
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

// The ids one batch's lines `own` settle: those its `fixed` lines answer - their `ids` and the `stops: no` findings they `carried`
// (464 T64), a voided fix-up's none - every finding deferred to a filed task ([`defer`]) or folded into a later fix-up ([`fold::fold`], 468 T152), voided or not (468 T106) - and every finding
// filed ON a voided fix-up's commit, MOOT (464 T72). WHY moot and not red: a
// cut dropped that commit from the batch, so the code a finding on it names is no longer the batch's; read red, the next fix-up was
// briefed to fix code the candidate does not hold. The findings the voided fix-up answered stay red: their changes are still there.
fn answered<'a>(own: &[&'a Value]) -> Vec<&'a str> {
    let voided: Vec<&Value> = own
        .iter()
        .filter(|l| l["event"] == "voided")
        .map(|l| &l["commit"])
        .collect();
    let gone = |l: &Value| voided.iter().any(|v| same_commit(v, &l["commit"]));
    let moot = own
        .iter()
        .filter(|l| l["event"] == "finding" && gone(l))
        .map(|l| &l["id"]);
    own.iter()
        .filter(|l| l["event"] == "fixed" && !gone(l))
        .flat_map(|l| {
            let carried = l["carried"].as_array().into_iter().flatten();
            l["ids"].as_array().into_iter().flatten().chain(carried)
        })
        .chain(moot)
        .chain(
            own.iter()
                .filter(|l| l["event"] == "deferred" || l["event"] == "folded")
                .map(|l| &l["id"]),
        )
        .chain(carrying::held(own))
        .filter_map(Value::as_str)
        .collect()
}

// Whether two commit names of the log name one commit: equal, or one the other's prefix of at least seven characters. WHY (464
// T72): a fix-up check may be recorded under the commit's short name (464 T57, `make tier-review DO=fixed COMMIT=5efd9245cc`), and
// its findings with it, while the cut's `voided` line names the forty - matched exactly, the voided fix-up's `fixed` line still
// answered its ids and its own findings stayed red.
fn same_commit(a: &Value, b: &Value) -> bool {
    match (a.as_str(), b.as_str()) {
        (Some(a), Some(b)) => {
            let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
            short == long || (short.len() >= 7 && long.starts_with(short))
        }
        _ => false,
    }
}

// A change's EARLIER REVIEW (464 T50): the latest `reviewed` line of another batch naming it, and that batch's findings on it
// still open (id and text). None open: the change is carried into a later batch's bundle as one line naming that review; some
// open: it is bundled whole with them listed, for the reviewer to carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Earlier {
    pub batch: String,
    pub open: Vec<(String, String)>,
}

// `commit`'s [`Earlier`] review in `log`, a batch other than `batch` (the one being bundled): [`earlier_by`] with the log's
// commit names matched exactly.
#[must_use]
pub fn earlier(log: &[Value], batch: &str, commit: &str) -> Option<Earlier> {
    earlier_by(log, batch, &|c| c == commit)
}

// The [`Earlier`] review in `log`, a batch other than `batch` (the one being bundled), of the change whose names in the log
// `same` says are its own; none where no other batch's `reviewed` line names it and no checked `fixed` line of a fix-up is its
// commit (464 T53: the fix-up check is its review). WHY the latest review and not any clear one: a finding a later review filed
// on a change an earlier one passed is still owed, and carrying from the earlier would drop it. WHY a predicate (464 T73): a
// re-formed batch carries a change onto a new base as a new commit, and a fix-up check is recorded under a short name, so the
// lane matches a name by its git patch-id, which this crate cannot ask; the findings on the change are matched the same way.
#[must_use]
pub fn earlier_by(log: &[Value], batch: &str, same: &dyn Fn(&str) -> bool) -> Option<Earlier> {
    let named = |v: &Value| v.as_str().is_some_and(same);
    let last = log.iter().rev().find(|l| {
        l["batch"] != batch
            && ((l["event"] == "reviewed"
                && l["changes"].as_array().is_some_and(|c| c.iter().any(named)))
                || fix_up_checked(log, l, same))
    })?;
    let at = last["batch"].as_str().unwrap_or_default();
    let own: Vec<&Value> = log.iter().filter(|l| l["batch"] == at).collect();
    let answered = answered(&own);
    let open = own
        .iter()
        .filter(|l| l["event"] == "finding" && named(&l["commit"]))
        .filter_map(|l| {
            let id = l["id"].as_str()?;
            (!answered.contains(&id)).then(|| {
                (
                    id.to_owned(),
                    l["text"].as_str().unwrap_or_default().to_owned(),
                )
            })
        })
        .collect();
    Some(Earlier {
        batch: at.to_owned(),
        open,
    })
}

// Whether `l` is a CHECKED `fixed` line of a fix-up whose commit `same` names (464 T53): the fix-up check read that commit's
// Decisions list and diff as a batch's review reads a change, so it is that commit's review; its findings on the commit are read
// as a review's are. WHY not an unchecked line (before 464 T28) or a voided one: the first had no read of the fix-up's code, and a
// voided fix-up was dropped from its batch, its check answering nothing.
fn fix_up_checked(log: &[Value], l: &Value, same: &dyn Fn(&str) -> bool) -> bool {
    l["event"] == "fixed"
        && l["checked"] == true
        && l["commit"].as_str().is_some_and(same)
        && !log.iter().any(|v| {
            v["event"] == "voided"
                && v["batch"] == l["batch"]
                && same_commit(&v["commit"], &l["commit"])
        })
}

// One class's figures: its findings, how many a dependent had to change for, how many had occurred before the fix.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Count {
    pub findings: usize,
    pub dependent: usize,
    pub occurred: usize,
}

// The process reviewer's figures (the module's doc): each class's [`Count`] over the log, every class present, and the batches
// reviewed.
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

// [`counts`] as the figures' table: a row a class, never a bare total.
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

pub mod carrying;
pub mod fold;

#[cfg(test)]
mod tests;
