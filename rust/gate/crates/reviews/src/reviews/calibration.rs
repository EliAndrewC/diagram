// `l7r-gate reviews calibration [--root CLONE] [--json]` behind `make reviewer-calibration` (479 T13; spec FR-028, SC-021; plan D22):
// each reviewer's calibration, measured the same way for every reviewer, the one ident `REVIEWER_CALIBRATION` records
// (`docs/process/REVIEWER_CALIBRATION/`). The GM, 2026-12-07 (RN-100): "we should be tuning the degree of 'adversarialness'".
//
// THE TWO MEASURES (the session's, FR-028), read for each reviewer - the `check` of the review ledger's measured table
// (`docs/records/review-ledger/`, feature 294 on; month files since 484 T04) and the reviewer a round arbiter's ruling names:
// - TOO HARSH: its findings often overturned by the round arbiter, or fixed with no visible change. A capped round's `accept`
//   (`specs/*/arbiter.jsonl`, `kind` `round`) closes the unit whether its reviewer was upheld (its last round clean, its findings
//   applied or filed) or a standing finding waived - of 8 modal accepts read in full on 2026-12-07, 7 upheld their reviewer
//   (`calibration/upheld.jsonl` holds two) and one, garden-pond's modal-form, undid an edit it had asked for, said only in its
//   prose - so since 479 T29 a round's accept names `reviewer` `upheld` or `overturned` (`make arbiter-ruled` refuses one without),
//   and the overturn share is read from that field alone over the rulings that carry it; an accept before it is counted silent,
//   never as either. Each reviewer's capped rounds are also counted by ruling (the reviewer the `unit`'s word before `|`, else the
//   `trigger`'s after `round:`).
// - TOO LENIENT: a high pass rate while problems surface later in what it passed - a task line's `[regresses: <ref>]` mark (471 T18,
//   `l7r_gate_core::regresses`) naming a change that a run it passed names.
//
// THE READERS (the builder's choices, each pinned by `calibration/tests.rs`):
// - A RUN is the census's (`census::tally`): its rows of one (date, check, subject, wall), each finding read once
//   (`census::finding_key`). A run PASSES when every row of it is class `nothing`: the verdict cell's words differ by check
//   (PASS, CLEAR, FAITHFUL, clean, `0/0/0` ...), the class column is the one every row carries, read by `census::class_of` (489 T88:
//   a CLEAR row the writer classed `judgment` before T88 is `nothing`).
// - A FIX WITH NO VISIBLE CHANGE is a `paperwork` finding (the ledger's class for a wording or record finding, against `geometric`
//   and `judgment`) whose `acted on` says it was fixed (`FIXED`'s words). The `task` crate's wording check judges a task's commits,
//   not a finding's fix, so it is not this reader. The ledger's written line `applied or filed as ...` cannot say fixed or filed:
//   such a finding is counted apart, "cannot tell", never as either.
// - A REGRESSION PASSED: a mark naming a task `<feature> T<n>` is tied to a passing run whose subject holds those words; one naming
//   a commit, to a passing run whose subject holds a word of 7 or more hex digits that is a prefix of the sha or has it as one. A
//   mark tied to no run is listed as untied, and one whose tag cannot be read as unread: the records cannot give their reviewer,
//   and nothing is guessed.
//
// WHAT IT DOES NOT READ, said in its output with its count: the rows above the measured table (no class a row, no run's cost; counted since 490 T66), the arbiter's `ask`
// rulings (they name no reviewer in a field), and the seeded-flaw test's record (T14; plan D25 keeps it out).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::regresses::{self, Target};
use l7r_records::ledger::{measured_rows, COLUMNS};
use serde_json::{json, Value};

use super::census::{class_of, finding_key, FILLED};
use super::ledger::raised;
use super::{py_path, reply};
use crate::record::args::{parse, Spec};
use crate::record::repo::universal;
use crate::Reply;

// The fewest runs a reviewer is read on; under it the reading is "too few runs".
// PROCESS: REVIEWER_CALIBRATION.min_runs
pub const MIN_RUNS: usize = 20;
// Too harsh above this share of the capped-round rulings that record it whose reviewer was `overturned` (479 T29).
// PROCESS: REVIEWER_CALIBRATION.too_harsh
pub const HARSH_OVERTURNED: f64 = 0.25;
// Too harsh above this share of its findings fixed with no visible change.
// PROCESS: REVIEWER_CALIBRATION.too_harsh
pub const HARSH_WORDING: f64 = 0.25;
// Too lenient above this pass rate, with at least `LENIENT_REGRESSIONS` regressions passed.
// PROCESS: REVIEWER_CALIBRATION.too_lenient
pub const LENIENT_PASS: f64 = 0.9;
// The regressions passed that make a high pass rate read as too lenient.
// PROCESS: REVIEWER_CALIBRATION.too_lenient
pub const LENIENT_REGRESSIONS: usize = 1;

// The words of an `acted on` that say a finding was fixed.
static FIXED: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(
        r"(?i)\b(fix|fixed|rewritten|reworded|amended|applied|relabeled|corrected|redrawn)\b",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// One reviewer's figures.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Figures {
    pub runs: usize,
    pub passes: usize,
    // Its rows of a class other than `nothing`.
    pub findings: usize,
    pub wording: usize,
    pub wording_unsure: usize,
    // Its units' capped rounds the arbiter ruled, and of them those it ruled `accept`, `continue` and `process-fault`.
    pub rounds: usize,
    pub accepts: usize,
    pub continues: usize,
    pub faults: usize,
    // Of its capped rounds' rulings, those whose `reviewer` field (479 T29) says `upheld` or `overturned`; an `accept` with neither
    // (every one before 479 T29) is counted in no overturn share.
    pub upheld: usize,
    pub overturned: usize,
    // The marks of a change it passed, each `<feature> <id> (<the change>)`.
    pub regressions: Vec<String>,
}

// What the figures read as against the lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    TooFew,
    Within,
    Harsh,
    Lenient,
    Both,
}

impl Reading {
    fn words(self) -> String {
        match self {
            Self::TooFew => format!("too few runs (under {MIN_RUNS})"),
            Self::Within => "within".to_owned(),
            Self::Harsh => "too harsh".to_owned(),
            Self::Lenient => "too lenient".to_owned(),
            Self::Both => "too harsh and too lenient".to_owned(),
        }
    }
}

#[expect(clippy::cast_precision_loss, reason = "counts of runs and findings")]
fn share(n: usize, of: usize) -> Option<f64> {
    (of > 0).then(|| n as f64 / of as f64)
}

impl Figures {
    // The reading against the lines (each a GUESS).
    // PROCESS: REVIEWER_CALIBRATION.min_runs
    // PROCESS: REVIEWER_CALIBRATION.too_harsh
    // PROCESS: REVIEWER_CALIBRATION.too_lenient
    #[must_use]
    pub fn reading(&self) -> Reading {
        if self.runs < MIN_RUNS {
            return Reading::TooFew;
        }
        let over = |s: Option<f64>, line: f64| s.is_some_and(|s| s > line);
        let harsh = over(share(self.wording, self.findings), HARSH_WORDING)
            || over(
                share(self.overturned, self.upheld + self.overturned),
                HARSH_OVERTURNED,
            );
        let lenient = over(share(self.passes, self.runs), LENIENT_PASS)
            && self.regressions.len() >= LENIENT_REGRESSIONS;
        match (harsh, lenient) {
            (true, true) => Reading::Both,
            (true, false) => Reading::Harsh,
            (false, true) => Reading::Lenient,
            (false, false) => Reading::Within,
        }
    }
}

// Every reviewer's figures and what the records could not tie.
#[derive(Debug, Default)]
pub struct Calibration {
    pub by: BTreeMap<String, Figures>,
    // The task lines carrying a regression mark.
    pub marks: usize,
    // The arbiter's `ask` rulings, not read.
    pub asks: usize,
    // The capped rounds' `accept` rulings whose `reviewer` says neither `upheld` nor `overturned` (before 479 T29).
    pub silent: usize,
    // The ledger's data rows above its measured table (490 T66), each a row no class is read from.
    pub above: usize,
    pub untied: Vec<String>,
    pub unread: Vec<String>,
}

// A row's wording-fix reading: `None` for a class other than `paperwork`, else whether its `acted on` says fixed, `Some(None)` for
// the line that cannot say.
// PROCESS: REVIEWER_CALIBRATION.too_harsh
#[must_use]
pub fn wording(class: &str, acted: &str) -> Option<Option<bool>> {
    if class != "paperwork" {
        return None;
    }
    if acted.trim_start().starts_with(FILLED) {
        return Some(None);
    }
    Some(Some(FIXED.is_match(acted).unwrap_or(false)))
}

// A run: its reviewer, its subject, and whether it passed.
type Run = (String, String, bool);

// The ledger's data rows above its measured table's heading (490 T66; every row where it has none): a table's rows less its header
// (the row a rule follows) and its rules - the count REVIEWER_CALIBRATION's `unread_said` prints beside the gap.
// PROCESS: REVIEWER_CALIBRATION.unread_said
fn above(text: &str) -> usize {
    let rule = |l: &str| l.starts_with('|') && l.chars().all(|c| "|-: ".contains(c));
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .take_while(|l| *l != l7r_records::ledger::MEASURED_HEADING)
        .collect();
    lines
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            l.starts_with("| ") && !rule(l) && !lines.get(i + 1).is_some_and(|n| rule(n))
        })
        .count()
}

// The measured table read into `by`, returning its runs.
fn ledger(text: &str, by: &mut BTreeMap<String, Figures>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut at: BTreeMap<[String; 4], usize> = BTreeMap::new();
    let mut seen = HashSet::new();
    let rows = measured_rows(text);
    for (_, cells) in &rows {
        if cells.len() != COLUMNS.len() || !seen.insert(finding_key(cells)) {
            continue;
        }
        let (check, class) = (cells[1].clone(), class_of(cells));
        let f = by.entry(check.clone()).or_default();
        let key = [
            cells[0].clone(),
            check.clone(),
            cells[2].clone(),
            cells[8].clone(),
        ];
        let n = *at.entry(key).or_insert_with(|| {
            f.runs += 1;
            runs.push((check, cells[2].clone(), true));
            runs.len() - 1
        });
        if class != "nothing" {
            f.findings += 1;
            runs[n].2 = false;
        }
        match wording(class, &cells[7]) {
            Some(Some(true)) => f.wording += 1,
            Some(None) => f.wording_unsure += 1,
            _ => {}
        }
    }
    let passed: Vec<&String> = runs.iter().filter(|r| r.2).map(|r| &r.0).collect();
    for check in passed {
        if let Some(f) = by.get_mut(check) {
            f.passes += 1;
        }
    }
    runs
}

// A round ruling's reviewer: the unit's word before `|`, else the trigger's after `round:`.
fn reviewer(v: &Value) -> Option<String> {
    let unit = v["unit"].as_str().unwrap_or_default();
    let from = if unit.is_empty() {
        v["trigger"].as_str()?.strip_prefix("round:")?
    } else {
        unit
    };
    let name = from.split('|').next().unwrap_or_default().trim();
    (!name.is_empty()).then(|| name.to_owned())
}

// One `arbiter.jsonl`'s rulings read into `c`.
// PROCESS: REVIEWER_CALIBRATION.too_harsh
// PROCESS: REVIEWER_CALIBRATION.unread_said
fn arbiter(text: &str, c: &mut Calibration) {
    for v in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        match v["kind"].as_str() {
            Some("ask") => c.asks += 1,
            Some("round") => {
                if let Some(name) = reviewer(&v) {
                    let f = c.by.entry(name).or_default();
                    f.rounds += 1;
                    match v["ruling"].as_str() {
                        Some("accept") => f.accepts += 1,
                        Some("continue") => f.continues += 1,
                        Some("process-fault") => f.faults += 1,
                        _ => {}
                    }
                    match v["reviewer"].as_str() {
                        Some("upheld") => f.upheld += 1,
                        Some("overturned") => f.overturned += 1,
                        _ if v["ruling"] == "accept" => c.silent += 1,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

// Does `subject` hold `words` with no letter or digit either side?
fn names(subject: &str, words: &str) -> bool {
    subject.match_indices(words).any(|(i, _)| {
        let before = subject[..i].chars().next_back();
        let after = subject[i + words.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

// Does `subject` name the commit `sha`?
fn names_commit(subject: &str, sha: &str) -> bool {
    subject
        .split(|c: char| !c.is_ascii_alphanumeric())
        .map(str::to_ascii_lowercase)
        .any(|w| {
            w.len() >= 7
                && w.chars().all(|c| c.is_ascii_hexdigit())
                && (w.starts_with(sha) || sha.starts_with(&w))
        })
}

// A feature directory's number, `471` of `471-y`.
fn number(feature: &str) -> &str {
    feature.split('-').next().unwrap_or_default()
}

// One task line's mark tied to the passing runs that name its change, or listed as untied or unread.
// PROCESS: REVIEWER_CALIBRATION.too_lenient
// PROCESS: REVIEWER_CALIBRATION.unread_said
fn mark(feature: &str, line: &str, runs: &[Run], c: &mut Calibration) {
    let Some(tag) = regresses::of(line) else {
        return;
    };
    c.marks += 1;
    let id = line
        .split_once("] ")
        .and_then(|(_, rest)| rest.split_whitespace().next())
        .unwrap_or_default();
    let own = format!("{} {id}", number(feature));
    let Ok(target) = tag else {
        return c.unread.push(own);
    };
    let change = match &target {
        Target::Commit(sha) => sha.clone(),
        Target::Task(f, t) => format!("{} {t}", f.as_deref().unwrap_or(number(feature))),
    };
    let label = format!("{own} ({change})");
    let tied: BTreeSet<&String> = runs
        .iter()
        .filter(|(_, subject, passed)| {
            *passed
                && match &target {
                    Target::Commit(sha) => names_commit(subject, sha),
                    Target::Task(..) => names(subject, &change),
                }
        })
        .map(|r| &r.0)
        .collect();
    if tied.is_empty() {
        return c.untied.push(label);
    }
    for check in tied {
        if let Some(f) = c.by.get_mut(check) {
            f.regressions.push(label.clone());
        }
    }
}

// The feature directories in either layout (498 T03), in name order.
fn features(root: &Path) -> Vec<PathBuf> {
    let mut out = l7r_gate_core::spec_dir::all(root);
    out.sort_by_key(|d| l7r_gate_core::spec_dir::name(d));
    out
}

// The clone at `root` read: its ledger, every feature's arbiter rulings, then every task line's regression mark.
//
// # Errors
//
// An unreadable ledger, named.
// PROCESS: REVIEWER_CALIBRATION.one_ident
pub fn read(root: &Path) -> Result<Calibration, String> {
    // the month files joined (484 T04)
    let path = root.join(l7r_records::ledger::folder::DIR);
    let text =
        l7r_records::ledger::folder::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = universal(&text);
    let mut c = Calibration {
        above: above(&text),
        ..Calibration::default()
    };
    let runs = ledger(&text, &mut c.by);
    let dirs = features(root);
    let read = |p: PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    for d in &dirs {
        arbiter(&read(d.join("arbiter.jsonl")), &mut c);
    }
    for d in &dirs {
        let feature = d
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        // the open tasks read whole, a rolled-over tasks.md's parts too (477 T330)
        let open = l7r_records::features::archive::tasks_parts::full(d);
        for text in [open, read(d.join("tasks-done.md"))] {
            for line in text.lines().filter(|l| l.starts_with("- [")) {
                mark(&feature, line, &runs, &mut c);
            }
        }
    }
    Ok(c)
}

// The reviewers by most runs first, ties by name.
fn ranked(c: &Calibration) -> Vec<(&String, &Figures)> {
    let mut rows: Vec<(&String, &Figures)> = c.by.iter().collect();
    rows.sort_by(|a, b| b.1.runs.cmp(&a.1.runs).then(a.0.cmp(b.0)));
    rows
}

// A list's lines under its head, or the head's `none`.
fn listed(out: &mut String, head: &str, lines: &[String]) {
    if lines.is_empty() {
        let _ = writeln!(out, "{head}: none");
        return;
    }
    let _ = writeln!(out, "{head}:");
    for l in lines {
        let _ = writeln!(out, "- {l}");
    }
}

// The table, the lines, and what the records cannot give.
// PROCESS: REVIEWER_CALIBRATION.unread_said
#[must_use]
pub fn report(c: &Calibration) -> String {
    let mut out = String::from("reviewer | runs | pass rate | findings | wording-only fixes | capped rounds: accept / continue / fault | overturned of those that say | regressions passed | reading\n");
    for (name, f) in ranked(c) {
        let rate = share(f.passes, f.runs).map_or_else(|| "-".to_owned(), |s| format!("{s:.3}"));
        let unsure = if f.wording_unsure > 0 {
            format!(" (+{} cannot tell)", f.wording_unsure)
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "{name} | {} | {rate} | {} | {}{unsure} | {}: {} / {} / {} | {} of {} | {} | {}",
            f.runs,
            f.findings,
            f.wording,
            f.rounds,
            f.accepts,
            f.continues,
            f.faults,
            f.overturned,
            f.upheld + f.overturned,
            f.regressions.len(),
            f.reading().words()
        );
    }
    let _ = write!(
        out,
        "\nThe lines, each a GUESS (docs/process/REVIEWER_CALIBRATION): a reviewer read at {MIN_RUNS} runs or more; too harsh above {HARSH_WORDING} of its findings wording-only fixes, or above {HARSH_OVERTURNED} of its capped-round rulings that say so overturning it; too lenient above a {LENIENT_PASS} pass rate with {LENIENT_REGRESSIONS} or more regressions passed.\n\n\
         What the records cannot give:\n\
         - an arbiter overturn of {} capped-round accept(s) whose ruling's `reviewer` says neither upheld nor overturned (every ruling before 479 T29): counted in no overturn share\n\
         - {} ledger row(s) above its measured table (feature 294 on): no class a row, so not read\n\
         - {} arbiter ask ruling(s) not read: an ask names no reviewer in a field\n\
         - a wording-only fix's `cannot tell`: a paperwork finding whose acted-on reads `{FILLED} ...`, fixed or filed\n\
         - the seeded-flaw test's record (479 T14) is not read (plan D25)\n\n\
         Regression marks read: {}\n",
        c.silent, c.above, c.asks, c.marks
    );
    let passed: Vec<String> = ranked(c)
        .into_iter()
        .filter(|(_, f)| !f.regressions.is_empty())
        .map(|(n, f)| format!("{n}: {}", f.regressions.join("; ")))
        .collect();
    for line in &passed {
        let _ = writeln!(out, "{line}");
    }
    listed(
        &mut out,
        "Marks tied to no passing run in the ledger (their reviewer not in the records)",
        &c.untied,
    );
    listed(&mut out, "Marks whose tag cannot be read", &c.unread);
    out
}

// The figures as one JSON object, the line `measurements.jsonl` records.
#[must_use]
pub fn figures(c: &Calibration) -> Value {
    let reviewers: serde_json::Map<String, Value> = c
        .by
        .iter()
        .map(|(n, f)| {
            let v = json!({"runs": f.runs, "passes": f.passes, "pass_rate": share(f.passes, f.runs), "findings": f.findings,
                "wording": f.wording, "wording_unsure": f.wording_unsure, "rounds": f.rounds, "accept": f.accepts, "continue": f.continues, "process_fault": f.faults, "upheld": f.upheld, "overturned": f.overturned,
                "regressions": f.regressions.len(), "reading": f.reading().words()});
            (n.clone(), v)
        })
        .collect();
    json!({"reviewers": reviewers, "marks": c.marks, "asks": c.asks, "silent_accepts": c.silent, "above_table": c.above, "untied": c.untied.len(), "unread": c.unread.len()})
}

// `l7r-gate reviews calibration [--root ROOT] [--json]`: the clone defaults to the gate's own tree.
#[must_use]
pub fn cli(args: &[String], tree: &Path) -> Reply {
    let p = match parse(args, &[Spec::value("--root"), Spec::flag("--json")]) {
        Ok(p) => p,
        Err(why) => {
            return reply(
                String::new(),
                format!("usage: l7r-gate reviews calibration [--root ROOT] [--json]\nl7r-gate reviews calibration: error: {why}\n"),
                2,
            )
        }
    };
    let root = if p.has("--root") {
        py_path(p.text("--root", ""))
    } else {
        tree.to_path_buf()
    };
    match read(&root) {
        Ok(c) if p.on("--json") => reply(format!("{}\n", figures(&c)), String::new(), 0),
        Ok(c) => reply(report(&c), String::new(), 0),
        Err(why) => raised(String::new(), "calibration", &why),
    }
}

#[cfg(test)]
mod tests;
