// The ledger's rows judged alone and against the notes: one row an id, each with its source and its anchor, and a row kept outside the
// notes naming a file that exists.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::notes::Notes;
use super::{Tree, LEDGER, NOTES};

// One row of the ledger: its line and its fields.
pub(super) struct Row {
    pub(super) line: usize,
    pub(super) id: String,
    pub(super) v: Map<String, Value>,
}

impl Row {
    pub(super) fn text(&self, key: &str) -> &str {
        self.v.get(key).and_then(Value::as_str).unwrap_or_default()
    }
}

// The ledger's rows, each JSON object with an id of the series; a line that is neither a problem.
pub(super) fn rows(text: &str, problems: &mut Vec<String>) -> Vec<Row> {
    let mut out = Vec::new();
    for (at, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_no = at + 1;
        match serde_json::from_str::<Value>(line) {
            Ok(Value::Object(v)) => {
                let id = v.get("id").and_then(Value::as_str).unwrap_or_default();
                if super::well_formed(id) {
                    out.push(Row { line: line_no, id: id.to_owned(), v });
                } else {
                    problems.push(format!("{LEDGER}:{line_no}: a row whose id ({}) is not of the series RN-001 on - give it the next id of the series", Value::from(id)));
                }
            }
            _ => problems.push(format!("{LEDGER}:{line_no}: not one JSON object - a row is one line, {{\"id\": ..., \"source\": ..., \"anchor\": ...}}")),
        }
    }
    out
}

// Rows read by id, the first of each.
pub(super) fn by_id(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let mut out = BTreeMap::new();
    for r in rows {
        out.entry(r.id.as_str()).or_insert(r);
    }
    out
}

// Whether `ident` is of an ident's form: upper snake case, two words or more, at most 40 characters, no word all digits.
pub(in crate::checks) fn ident_form(ident: &str) -> bool {
    let words: Vec<&str> = ident.split('_').collect();
    ident.len() <= 40
        && words.len() >= 2
        && ident.starts_with(|c: char| c.is_ascii_uppercase())
        && words.iter().all(|w| {
            !w.is_empty()
                && w.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                && !w.chars().all(|c| c.is_ascii_digit())
        })
}

fn fields(row: &Row, out: &mut Vec<String>) {
    for key in ["source", "anchor"] {
        if row.text(key).trim().is_empty() {
            out.push(format!("{LEDGER}:{}: {} has no {key} - name its file (source) and its heading or first words quoted (anchor)", row.line, row.id));
        }
    }
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.every_item_ledgered
// Every row's problems, and the notes' ids against the rows.
pub(super) fn judge(rows: &[Row], notes: &Notes, tree: &Tree<'_>, out: &mut Vec<String>) {
    let index = by_id(rows);
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for row in rows {
        if let Some(first) = seen.insert(row.id.as_str(), row.line) {
            out.push(format!("{LEDGER}:{}: {} has a second row (first at line {first}) - one row an id: keep one", row.line, row.id));
        }
    }
    let written: BTreeSet<&str> = notes.ids.iter().map(|(i, _)| i.as_str()).collect();
    for (id, at) in &notes.ids {
        if index
            .get(id.as_str())
            .is_some_and(|r| r.text("source") != NOTES)
        {
            out.push(format!("{at}: {id}'s row does not name {NOTES} as its source - an id written in the notes is a row of the notes; give the other item a new id"));
        } else if !index.contains_key(id.as_str()) {
            out.push(format!("{at}: {id} has no row in {LEDGER} - append {{\"id\": \"{id}\", \"source\": \"{NOTES}\", \"anchor\": \"<its heading or first words quoted>\"}}"));
        }
    }
    for row in rows {
        fields(row, out);
        let source = row.text("source");
        if source == NOTES && !written.contains(row.id.as_str()) {
            out.push(format!("{LEDGER}:{}: {} is a row of the notes whose id is written nowhere in {NOTES} - write its id line there, or take the row out", row.line, row.id));
        } else if source != NOTES && !source.is_empty() && !(tree.exists)(source) {
            out.push(format!(
                "{LEDGER}:{}: {}'s source {source} does not exist - name the file that records it",
                row.line, row.id
            ));
        }
    }
}
