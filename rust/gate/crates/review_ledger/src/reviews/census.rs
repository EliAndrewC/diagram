// `karo-gate reviews census [--root CLONE]`, behind `make review-census`: is each review check pulling its weight? One line for each
// check: its runs, its NOT-REVIEWABLE runs, its findings by class, the faults its author had missed, its wall time, and its tokens (of
// the measured table's rows alone, since the older data holds none).
//
// The measured table's rows carry their class and cost in the row. The older rows of the ledger carry neither, so they were classified
// once and what they come to is kept as data in `.tooling/logs/review-ledger-r0.json`.
//
// Where a file cannot be read or decoded, the r0 data is not JSON or not a list of objects, a figure in it is no number, or a measured
// row's wall cell is empty, the command prints a `Traceback` line and exits 1 with nothing on stdout (`ledger::raised`).

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::ledger::{cell, clean, measured_rows, COLUMNS};
use karo_text::py_text::{py_float_of, split};
use karo_text::pyjson::py_str;
use serde_json::Value;

use super::ledger::raised;
use super::{py_path, reply};
use crate::record::args::{parse, Spec};
use crate::record::repo::universal;
use crate::Reply;

// The finding classes, in the report's column order.
pub const CLASSES: [&str; 4] = ["geometric", "judgment", "paperwork", "nothing"];
// The thousands of input tokens a tokens cell opens with, in the decimal digits of any script.
static TOK: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"^(\d+)k in").unwrap_or_else(|e| unreachable!("{e}"))
});
// One decimal digit of any script (Unicode `Nd`).
static ND: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"^\d$").unwrap_or_else(|e| unreachable!("{e}")));

fn is_nd(c: char) -> bool {
    ND.is_match(c.encode_utf8(&mut [0; 4])).unwrap_or(false)
}

// A decimal digit's value: Unicode keeps each script's `Nd` digits as runs of ten from 0, so it is the distance from the run's start.
fn digit_value(c: char) -> Option<u32> {
    if !is_nd(c) {
        return None;
    }
    let mut start = u32::from(c);
    while char::from_u32(start - 1).is_some_and(is_nd) {
        start -= 1;
    }
    Some((u32::from(c) - start) % 10)
}

// The number a word of decimal digits writes, in any script, or None where a character is no decimal digit. A superscript is none, and
// no committed row holds one: the ledger's lint refuses such a wall cell.
fn decimal(word: &str) -> Option<f64> {
    let ascii: Option<String> = word
        .chars()
        .map(|c| digit_value(c).and_then(|d| char::from_digit(d, 10)))
        .collect();
    ascii?.parse().ok()
}

// One check's totals, by name: `runs`, `not_reviewable`, a class, `author_missed`, `wall_s`, `tokens_k`.
pub type Totals = HashMap<&'static str, f64>;

// The checks in the order they were first met, each with its totals.
#[derive(Default)]
pub struct Tally {
    order: Vec<(String, Totals)>,
    at: HashMap<String, usize>,
}

impl Tally {
    fn of(&mut self, check: String) -> &mut Totals {
        let n = *self.at.entry(check.clone()).or_insert_with(|| {
            self.order.push((check, Totals::new()));
            self.order.len() - 1
        });
        &mut self.order[n].1
    }
}

fn add(t: &mut Totals, key: &'static str, by: f64) {
    *t.entry(key).or_insert(0.0) += by;
}

// Whether the value counts as nothing given: absent, null, false, zero or empty.
fn falsy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::Bool(b)) => !b,
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        Some(Value::String(s)) => s.is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        Some(Value::Object(m)) => m.is_empty(),
    }
}

// The value as a number, or 0 where it counts as nothing given.
fn float_or_zero(v: Option<&Value>) -> Result<f64, String> {
    match v {
        Some(v) if !falsy(Some(v)) => py_float_of(v),
        _ => Ok(0.0),
    }
}

// The r0 data's rows. An empty object or string holds none; any other value that is no list of objects is an error.
fn r0_rows(r0: &Value) -> Result<Vec<&serde_json::Map<String, Value>>, String> {
    let items: Vec<&Value> = match r0 {
        Value::Array(a) => a.iter().collect(),
        Value::Object(m) if m.is_empty() => Vec::new(),
        Value::String(s) if s.is_empty() => Vec::new(),
        Value::Object(_) | Value::String(_) => {
            return Err("AttributeError: 'str' object has no attribute 'get'".to_owned())
        }
        _ => return Err("TypeError: the r0 data is not iterable".to_owned()),
    };
    items
        .into_iter()
        .map(|row| {
            row.as_object()
                .ok_or_else(|| "AttributeError: a row has no attribute 'get'".to_owned())
        })
        .collect()
}

// The finding a row records, the key a reader counts a row by: every cell but `acted on`. The ledger is written from every worktree, so
// two writers can each write a row of one pass and the merge keeps both; counted by its row, such a finding would count twice. A second
// finding of one pass has another finding cell and so stays a row of its own. Of the repeats, the first row read stands.
#[must_use]
pub fn finding_key(cells: &[String]) -> Vec<&str> {
    let acted = COLUMNS.iter().position(|c| *c == "acted on");
    cells
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != acted)
        .map(|(_, c)| c.trim())
        .collect()
}

// How a row filled in from its agent's own reply opens its `acted on` cell (`ledger_passes/rows.rs`'s `filled_row`).
pub const FILLED: &str = "applied or filed as";

// A row's class as its readers count it: the cell's, but `nothing` for a row filled in from its reply ([`FILLED`]) whose verdict is
// clean. Old rows of that kind say `judgment` there, and would count a clean pass as a finding acted on. A row written by hand keeps
// its class, since it records a finding on a CLEAR pass on purpose.
#[must_use]
pub fn class_of(cells: &[String]) -> &str {
    if cell(cells, "acted on").starts_with(FILLED) && clean(cell(cells, "verdict")) {
        "nothing"
    } else {
        cell(cells, "class")
    }
}

// The older rows' data, then the measured table's rows. A measured row is one finding; its run is counted once per (date, check,
// subject, wall).
//
// # Errors
//
// The r0 data is no list of objects, a figure in it is no number, or a measured row's wall cell is empty.
pub fn tally(r0: &Value, ledger_text: &str) -> Result<Tally, String> {
    let mut out = Tally::default();
    for row in r0_rows(r0)? {
        let t = out.of(py_str(row.get("agent").unwrap_or(&Value::Null)));
        add(t, "runs", float_or_zero(row.get("runs"))?);
        add(
            t,
            "not_reviewable",
            float_or_zero(row.get("not_reviewable_runs"))?,
        );
        let findings = row.get("findings");
        let classes = match findings {
            Some(Value::Object(m)) => Some(m),
            f if falsy(f) => None,
            _ => return Err("AttributeError: findings has no attribute 'get'".to_owned()),
        };
        for c in CLASSES {
            add(t, c, float_or_zero(classes.and_then(|m| m.get(c)))?);
        }
        add(
            t,
            "author_missed",
            float_or_zero(row.get("author_missed_fixed"))?,
        );
        add(t, "wall_s", 60.0 * float_or_zero(row.get("wall_min"))?);
    }
    let mut seen: HashSet<[String; 4]> = HashSet::new();
    let rows = measured_rows(ledger_text);
    let mut findings = HashSet::new();
    for (_n, cells) in &rows {
        if cells.len() != COLUMNS.len() || !findings.insert(finding_key(cells)) {
            continue;
        }
        // the cells in `COLUMNS`' order: date, check, subject, verdict, finding, class, author missed?, acted on, wall, tokens
        let t = out.of(cells[1].clone());
        if let Some(class) = CLASSES.iter().find(|c| **c == class_of(cells)) {
            add(t, class, 1.0);
        }
        add(t, "author_missed", f64::from(u8::from(cells[6] == "yes")));
        let run = [
            cells[0].clone(),
            cells[1].clone(),
            cells[2].clone(),
            cells[8].clone(),
        ];
        if seen.insert(run) {
            add(t, "runs", 1.0);
            add(
                t,
                "not_reviewable",
                f64::from(u8::from(cells[3].to_uppercase() == "NOT-REVIEWABLE")),
            );
            let Some(wall) = split(&cells[8]).first().copied() else {
                return Err("IndexError: list index out of range".to_owned());
            };
            add(t, "wall_s", decimal(wall).unwrap_or(0.0));
            let tok = TOK
                .captures(&cells[9])
                .ok()
                .flatten()
                .and_then(|c| c.get(1).and_then(|m| decimal(m.as_str())));
            add(t, "tokens_k", tok.unwrap_or(0.0));
        }
    }
    Ok(out)
}

// `x` with that many decimals; a NaN prints as `nan`.
fn fixed(x: f64, places: usize) -> String {
    if x.is_nan() {
        "nan".to_owned()
    } else {
        format!("{x:.places$}")
    }
}

// The table, the checks by most runs first, ties in the order they were met.
#[must_use]
pub fn report(totals: &Tally) -> String {
    let mut rows: Vec<&(String, Totals)> = totals.order.iter().collect();
    let get = |t: &Totals, k: &str| t.get(k).copied().unwrap_or(0.0);
    rows.sort_by(|a, b| {
        (-get(&a.1, "runs"))
            .partial_cmp(&-get(&b.1, "runs"))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut out = "check | runs | not-reviewable | geometric | judgment | paperwork | nothing | author missed | wall (min) | tokens (M)".to_owned();
    for (check, t) in rows {
        let classes: Vec<String> = CLASSES.iter().map(|c| fixed(get(t, c), 0)).collect();
        let _ = write!(
            out,
            "\n{check} | {} | {} | {} | {} | {} | {}",
            fixed(get(t, "runs"), 0),
            fixed(get(t, "not_reviewable"), 0),
            classes.join(" | "),
            fixed(get(t, "author_missed"), 0),
            fixed(get(t, "wall_s") / 60.0, 0),
            fixed(get(t, "tokens_k") / 1000.0, 1),
        );
    }
    out
}

// The census of the clone at `root`: its r0 data (none where there is no such file), then its ledger.
//
// # Errors
//
// A file unreadable or undecodable, r0 data that is not JSON, and what `tally` refuses.
pub fn census(root: &Path) -> Result<String, String> {
    let r0_path = root.join(karo_text::logs_dir::LEDGER_R0);
    let r0 = if r0_path.is_file() {
        let text =
            std::fs::read_to_string(&r0_path).map_err(|e| format!("{}: {e}", r0_path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("json.decoder.JSONDecodeError: {e}"))?
    } else {
        Value::Array(Vec::new())
    };
    // the ledger is a file a month, read here as one text
    let ledger = root.join(karo_records::ledger::folder::DIR);
    let text = karo_records::ledger::folder::read(&ledger)
        .map_err(|e| format!("{}: {e}", ledger.display()))?;
    Ok(report(&tally(&r0, &universal(&text))?))
}

// The command line. The clone defaults to the gate's own tree, `tree`.
#[must_use]
pub fn cli(args: &[String], tree: &Path) -> Reply {
    let p = match parse(args, &[Spec::value("--root")]) {
        Ok(p) => p,
        Err(why) => {
            return reply(
                String::new(),
                format!("usage: karo-gate reviews census [--root ROOT]\nkaro-gate reviews census: error: {why}\n"),
                2,
            )
        }
    };
    let root: PathBuf = if p.has("--root") {
        py_path(p.text("--root", ""))
    } else {
        tree.to_path_buf()
    };
    match census(&root) {
        Ok(table) => reply(table + "\n", String::new(), 0),
        Err(why) => raised(String::new(), "census", &why),
    }
}

#[cfg(test)]
mod tests;
