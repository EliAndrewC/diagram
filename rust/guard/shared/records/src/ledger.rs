// The review ledger's measured table and what one review run cost.
//
// WHY: a ledger of free words can answer "is the review pulling its weight" by impression alone. So a review pass is a row of the
// MEASURED table ([`MEASURED_HEADING`]), whose cells a script can total (`make review-census`): the check that ran, the finding's
// class, and the run's wall time and tokens copied from `make review-cost AGENT=<id>` ([`cost`]).
//
// WHY HERE, IN THE GUARD: the guards log every check's pass with its cost cells (`checks::passes`), refuse a commit of a short row
// (`ledger_hooks`) and read a review's rows (`escalation_hooks`), and the guard crates cannot depend on the gate's. So the one
// implementation lives here: the guards call it in process, and the gate's `karo-gate reviews ledger-lint`, `review-cost` and
// `ledger-owed` build on it.

pub mod cost;
pub mod folder;

use std::sync::LazyLock;

use fancy_regex::Regex;

use karo_text::py_text::py_lines;
use karo_text::py_text::{repr, strip};

// The measured table's heading: the rows under it, up to the next `## `, are the ones a script totals.
pub const MEASURED_HEADING: &str = "## Review checks, measured (feature 294 on)";
// The checks whose agent is deleted: the rows of their past passes stand, and no new pass is theirs.
const DELETED: [&str; 2] = ["entry-drift", "perf-audit"];
// The checks a row may name: each agent whose every return owes a row in this ledger.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.return_logged
pub const CHECKS: &[&str] = &[
    "building-review",
    "escalation-check",
    "fix-check",
    "glyph-check",
    "impl-drift",
    "intro-check",
    // a changed guard message's fidelity and brevity
    "message-check",
    "modal-depiction",
    "modal-form",
    "modal-research",
    // the plan section of one task
    "plan-review",
    // a process citation judged against its decision, impl-drift's twin, so a close-out's drift dispatch owes its row
    "process-drift",
    // a process ident of the new layout against the standards of `docs/process/process-format.md`, each finding a row
    "process-format",
    "quote-check",
    "record-format",
    "record-style",
    // a process rule judged apart from the plan's review
    "rule-check",
    "settlement-review",
    "size-audit",
    "source-applicability",
    "source-filter",
    "source-reader",
    "spec-fidelity",
    "spec-fidelity-verify",
    "translation-check",
    "work-budget",
];
// A finding's class, in the sorted order the refusal lists them.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_complete
const CLASSES: [&str; 4] = ["geometric", "judgment", "nothing", "paperwork"];
const MISSED: [&str; 3] = ["yes", "no", "-"];
// The table's columns, in order.
pub const COLUMNS: [&str; 10] = [
    "date",
    "check",
    "subject",
    "verdict",
    "finding",
    "class",
    "author missed?",
    "acted on",
    "wall",
    "tokens",
];
// A row dated from this day on must say in its `acted on` whether its finding is disposed or left for the GM (a blank or `-` is
// read as left open, not refused); the older rows were written before that was asked.
// PROCESS: GM_ESCALATIONS_FILTERED.disposed_review_passes
const RULE_FROM: &str = "2026-10-11";

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static WALL: LazyLock<Regex> = LazyLock::new(|| re(r"^\d+ s$"));
static TOKENS: LazyLock<Regex> = LazyLock::new(|| re(r"^\d+k in \(\d+k cached\) / [\d.]+k out$"));
// What a row's `acted on` says - DISPOSED (fixed, verified, accepted with a reason, filed as a row, or nothing because nothing was
// found) or OPEN (left for the GM). Only an open finding owes `escalation-check`.
static DISPOSED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(fix|fixed|rewritten|reworded|amended|applied|verified|accepted|filed|found row|redrawn|recorded|corrected|retired|moved|withdrawn|answered)\b",
    )
});
static OPEN: LazyLock<Regex> = LazyLock::new(|| re(r"\b(GM|held|escalat\w*|open|pending)\b"));
static CLEAN: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(PASS|CLEAR|FAITHFUL|IN-STEP|INTRO-OK|NO-INTRO-NEEDED|clean)\b"));

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// Whether a row's verdict says its pass found nothing. The one list of those words: a second list, in the gate's row writer, could
// lack one of them and write clean rows as findings.
#[must_use]
pub fn clean(verdict: &str) -> bool {
    hit(&CLEAN, verdict)
}

// A whole row's cell under `column`; "" for a column the table does not have.
#[must_use]
pub fn cell<'a>(cells: &'a [String], column: &str) -> &'a str {
    COLUMNS
        .iter()
        .position(|c| *c == column)
        .and_then(|i| cells.get(i))
        .map_or("", String::as_str)
}

// True when a review row's findings are all disposed, false when one is left open - for the GM, by a blank `acted on`, or by
// `nothing` beside a finding whose verdict is not clean - and none when the words say neither.
// PROCESS: GM_ESCALATIONS_FILTERED.disposed_review_passes
#[must_use]
pub fn disposed(cells: &[String]) -> Option<bool> {
    let acted = strip(cell(cells, "acted on"));
    let none = |s: &str| s.is_empty() || s == "-";
    if hit(&OPEN, acted) || none(acted) {
        return Some(none(acted) && none(cell(cells, "finding")));
    }
    if acted.to_lowercase() == "nothing" {
        return Some(none(cell(cells, "finding")) || clean(cell(cells, "verdict")));
    }
    hit(&DISPOSED, acted).then_some(true)
}

// (line number, cells) of every data row under the measured table's heading.
#[must_use]
pub fn measured_rows(text: &str) -> Vec<(usize, Vec<String>)> {
    measured_cells(text)
        .into_iter()
        .map(|(n, cells)| (n, cells.into_iter().map(str::to_owned).collect()))
        .collect()
}

// [`measured_rows`], each cell borrowed from `text`: a reader that keys every row of the ledger, several megabytes of it (a
// commit's notice, `ledger-owed --brief`), would spend about a sixth of its instructions on copying each cell and, for [`rule`],
// each line.
#[must_use]
pub fn measured_cells(text: &str) -> Vec<(usize, Vec<&str>)> {
    let lines = py_lines(text);
    let Some(start) = lines.iter().position(|l| strip(l) == MEASURED_HEADING) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate().skip(start + 1) {
        // a later month file of the folder (`folder`) opens with its own copy of the heading: the table runs on
        if line.starts_with("## ") && strip(line) != MEASURED_HEADING {
            break;
        }
        if !line.starts_with("| ") || rule(line) {
            continue;
        }
        let cells: Vec<&str> = strip(line)
            .trim_matches('|')
            .split('|')
            .map(strip)
            .collect();
        if cells[0] == "date" {
            continue;
        }
        out.push((i + 1, cells));
    }
    out
}

// A table's rule or a blank row: the line, its pipes dropped and stripped, all dashes and spaces, read without a copy of the line,
// since every row is asked. Another space than ' ' passes only at either end, where the strip drops it: one after a dash is outside
// the rule if a dash follows it.
fn rule(line: &str) -> bool {
    let (mut dashed, mut odd) = (false, false);
    for c in line.chars().filter(|c| *c != '|') {
        match c {
            '-' if odd => return false,
            '-' => dashed = true,
            ' ' => {}
            c if karo_text::py_text::is_space(c) => odd |= dashed,
            _ => return false,
        }
    }
    true
}

// Each measured row short of a cell or with a cell the table does not allow, by line.
#[must_use]
pub fn problems(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (n, cells) in measured_rows(text) {
        if cells.len() != COLUMNS.len() {
            out.push(format!(
                "line {n}: {} cells, the table has {} ({})",
                cells.len(),
                COLUMNS.len(),
                COLUMNS.join(" | ")
            ));
            continue;
        }
        let at = |c: &str| cell(&cells, c);
        if !CHECKS.contains(&at("check")) && !DELETED.contains(&at("check")) {
            out.push(format!(
                "line {n}: check {} is none of the checks this ledger logs",
                repr(at("check"))
            ));
        }
        if !CLASSES.contains(&at("class")) {
            out.push(format!(
                "line {n}: class {} - one of {}",
                repr(at("class")),
                CLASSES.join(", ")
            ));
        }
        if !MISSED.contains(&at("author missed?")) {
            out.push(format!(
                "line {n}: author missed? {} - yes, no or -",
                repr(at("author missed?"))
            ));
        }
        if at("date") >= RULE_FROM && disposed(&cells).is_none() {
            out.push(format!("line {n}: acted on {} - say fixed, verified, accepted (why), filed as a row, or left for the GM (feature 375)", repr(at("acted on"))));
        }
        if !hit(&WALL, at("wall")) || !hit(&TOKENS, at("tokens")) {
            out.push(format!(
                "line {n}: the cost cells are not `make review-cost AGENT=<id>`'s ({} | {})",
                repr(at("wall")),
                repr(at("tokens"))
            ));
        }
    }
    out
}

// Whether every row of `check` among the whole rows after the first `from` (a whole number, "" for 0, a negative one counted from
// the end) disposes of its findings, and there is at least one: the escalation guard's question of a review it armed. A `from` that
// is no whole number answers no.
// PROCESS: GM_ESCALATIONS_FILTERED.disposed_review_passes
#[must_use]
pub fn disposed_since(text: &str, check: &str, from: &str) -> bool {
    let Some(from) = (if from.is_empty() {
        Some(0)
    } else {
        cost::int_text(from)
    }) else {
        return false;
    };
    let rows = measured_rows(text);
    let len = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let skip = if from < 0 { (len + from).max(0) } else { from };
    let mine: Vec<Vec<String>> = rows
        .into_iter()
        .skip(usize::try_from(skip).unwrap_or(usize::MAX))
        .map(|(_, cells)| cells)
        .filter(|cells| cells.len() == COLUMNS.len() && cell(cells, "check") == check)
        .collect();
    !mine.is_empty() && mine.iter().all(|cells| disposed(cells) == Some(true))
}

#[cfg(test)]
mod tests;
