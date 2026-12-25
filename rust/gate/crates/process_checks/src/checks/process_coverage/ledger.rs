// The ledger's rows judged alone and against the notes: one row an id, each a valid status with its fields, a row kept outside the
// notes naming a file that exists, each ident in a `COVERED` row's `by` of an ident's form, and a split's rows: `split_into` and
// `split_from` naming each other, a child's anchor standing in its passage's words, and a `split_ruling` that holds.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::notes::{flat, Notes};
use super::{Tree, LEDGER, NOTES, RULINGS};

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

    pub(super) fn status(&self) -> &str {
        self.text("status")
    }

    pub(super) fn list(&self, key: &str) -> Vec<&str> {
        self.v
            .get(key)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    }

    pub(super) fn returns(&self) -> usize {
        self.v
            .get("returns")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    }

    // Whether some `returns` entry gives a reason.
    pub(super) fn returned_with_reason(&self) -> bool {
        self.v
            .get("returns")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|e| has_text(e, "reason")))
    }
}

fn has_text(v: &Value, key: &str) -> bool {
    v.get(key)
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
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
            _ => problems.push(format!("{LEDGER}:{line_no}: not one JSON object - a row is one line, {{\"id\": ..., \"source\": ..., \"anchor\": ..., \"status\": ..., \"returns\": []}}")),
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

// The rulings file's lines by their `id`; an absent file has none.
pub(super) fn rulings(text: Option<&str>) -> BTreeMap<String, Value> {
    text.unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| Some((v.get("id")?.as_str()?.to_owned(), v)))
        .collect()
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_lost_with_reason
// Why `parent`'s `split_ruling` does not hold, where it names one: the ruling must exist, rule this passage `PARTIAL`, and hold
// each child's anchor among its `concerns`.
pub(super) fn ruling_fault(
    parent: &Row,
    rows: &BTreeMap<&str, &Row>,
    rulings: &BTreeMap<String, Value>,
) -> Option<String> {
    let named = parent.text("split_ruling");
    let Some(r) = rulings.get(named) else {
        return Some(format!(
            "its split_ruling {} names no line of {RULINGS}",
            Value::from(named)
        ));
    };
    if r.get("item").and_then(Value::as_str) != Some(parent.id.as_str())
        || r.get("ruling").and_then(Value::as_str) != Some("PARTIAL")
    {
        return Some(format!(
            "its split_ruling {named} is not a PARTIAL ruling of {}",
            parent.id
        ));
    }
    let concerns: BTreeSet<String> = r
        .get("concerns")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(flat).collect())
        .unwrap_or_default();
    let missing: Vec<&str> = parent
        .list("split_into")
        .into_iter()
        .filter(|c| {
            rows.get(c)
                .is_some_and(|row| !concerns.contains(&flat(row.text("anchor"))))
        })
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "its split_ruling {named} holds no concern quoting the anchor of {}",
            missing.join(", ")
        )
    })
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
    let at = format!("{LEDGER}:{}: {}", row.line, row.id);
    for key in ["source", "anchor"] {
        if !has_text(&Value::Object(row.v.clone()), key) {
            out.push(format!("{at} has no {key} - name its file (source) and its heading or first words quoted (anchor)"));
        }
    }
    match row.status() {
        "UNCOVERED" => {}
        "COVERED" => {
            let by = row.v.get("by").and_then(Value::as_array);
            if by.is_none_or(Vec::is_empty) {
                out.push(format!("{at} is COVERED with no by - name the idents that cover it, \"by\": [\"<IDENT>\"]"));
            }
            for ident in by.into_iter().flatten() {
                if !ident.as_str().is_some_and(ident_form) {
                    out.push(format!("{at} is COVERED by {ident}, not an ident's form - upper snake case, two words or more, at most 40 characters, no word all digits (plan D8)"));
                }
            }
            if !matches!(row.text("extent"), "partly" | "fully") {
                out.push(format!(
                    "{at} is COVERED with no extent - \"extent\": \"partly\" or \"fully\""
                ));
            }
        }
        "DECLINED" => {
            if !has_text(&Value::Object(row.v.clone()), "reason") {
                out.push(format!(
                    "{at} is DECLINED with no reason - \"reason\": \"<why it is declined>\""
                ));
            }
        }
        other => out.push(format!(
            "{at}'s status {} is not UNCOVERED, COVERED or DECLINED - set one",
            Value::from(other)
        )),
    }
    match row.v.get("returns") {
        None => {}
        Some(Value::Array(entries)) => {
            for (n, e) in entries.iter().enumerate() {
                if !has_text(e, "reason") || !has_text(e, "date") {
                    out.push(format!("{at}'s return {} has no date or no reason - each return is {{\"date\": \"YYYY-MM-DD\", \"reason\": \"<why it went back to UNCOVERED>\"}}", n + 1));
                }
            }
        }
        Some(_) => out.push(format!(
            "{at}'s returns is not a list - \"returns\": [] or a list of {{\"date\", \"reason\"}}"
        )),
    }
}

// The words a split child's anchor must stand in: a notes item's words, a split child's its passage's, else its source file's.
fn words_of(
    id: &str,
    rows: &BTreeMap<&str, &Row>,
    notes: &Notes,
    tree: &Tree<'_>,
    depth: usize,
) -> Option<String> {
    if let Some(w) = notes.words.get(id) {
        return Some(w.clone());
    }
    let row = rows.get(id)?;
    match row.v.get("split_from").and_then(Value::as_str) {
        Some(parent) if depth < 8 => words_of(parent, rows, notes, tree, depth + 1),
        _ => (tree.read)(row.text("source")).map(|t| flat(&t)),
    }
}

fn splits(
    row: &Row,
    rows: &BTreeMap<&str, &Row>,
    notes: &Notes,
    tree: &Tree<'_>,
    rulings: &BTreeMap<String, Value>,
    out: &mut Vec<String>,
) {
    let at = format!("{LEDGER}:{}: {}", row.line, row.id);
    if row.v.contains_key("split_into") {
        let children = row.list("split_into");
        if children.len() < 2 {
            out.push(format!("{at}'s split_into names {} row(s) - a split names two children or more, each a row with split_from {}", children.len(), row.id));
        }
        for c in &children {
            match rows.get(c) {
                None => out.push(format!("{at}'s split_into names {c}, which has no row - append its row, with split_from {}", row.id)),
                Some(child) if child.text("split_from") != row.id => out.push(format!("{at}'s split_into names {c}, whose split_from does not name it back - set {c}'s split_from to {}", row.id)),
                Some(_) => {}
            }
        }
        if row.v.contains_key("split_ruling") {
            if let Some(why) = ruling_fault(row, rows, rulings) {
                out.push(format!("{at}: {why} - name the {RULINGS} line that rules {} PARTIAL with each child's anchor among its concerns, quoted whole", row.id));
            }
        }
    }
    if let Some(parent) = row.v.get("split_from").and_then(Value::as_str) {
        let Some(p) = rows.get(parent) else {
            out.push(format!("{at}'s split_from names {parent}, which has no row - name the passage it is split from"));
            return;
        };
        if !p.list("split_into").contains(&row.id.as_str()) {
            out.push(format!("{at}'s split_from names {parent}, whose split_into does not list it - add {} to {parent}'s split_into", row.id));
        }
        if row.text("source") != p.text("source") {
            out.push(format!("{at}'s source is not its passage {parent}'s - a split child keeps its passage's source"));
        }
        let anchor = flat(row.text("anchor"));
        if !words_of(parent, rows, notes, tree, 0).is_some_and(|w| w.contains(&anchor)) {
            out.push(format!("{at}'s anchor does not stand in the words of {parent} (its block and the session's text with it) - quote the words of its concern from that passage"));
        }
    }
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.every_item_ledgered
// Every row's problems, and the notes' ids against the rows.
pub(super) fn judge(
    rows: &[Row],
    notes: &Notes,
    tree: &Tree<'_>,
    rulings: &BTreeMap<String, Value>,
    out: &mut Vec<String>,
) {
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
            out.push(format!("{at}: {id} has no row in {LEDGER} - append {{\"id\": \"{id}\", \"source\": \"{NOTES}\", \"anchor\": \"<its heading or first words quoted>\", \"status\": \"UNCOVERED\", \"returns\": []}}"));
        }
    }
    for row in rows {
        fields(row, out);
        let source = row.text("source");
        let child = row.v.contains_key("split_from");
        if source == NOTES && !child && !written.contains(row.id.as_str()) {
            out.push(format!("{LEDGER}:{}: {} is a row of the notes whose id is written nowhere in {NOTES} - write its id line there, or take the row out", row.line, row.id));
        } else if source != NOTES && !source.is_empty() && !(tree.exists)(source) {
            out.push(format!(
                "{LEDGER}:{}: {}'s source {source} does not exist - name the file that records it",
                row.line, row.id
            ));
        }
        splits(row, &index, notes, tree, rulings, out);
    }
}
