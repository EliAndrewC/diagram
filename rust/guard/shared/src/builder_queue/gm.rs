// A `waits=GM` HOLDS ONLY WHILE AN OPEN GM QUESTION NAMES IT (468 T90). Found 2026-12-03: 468 T87 sat held ~4 h (2026-12-02T22:18Z
// to 12-03T02:10Z) on a `waits=GM` the coordinator wrote for a lane condition, no GM question open; the GM asked why. An open
// question is what `make gm-review` lists open: a `question` row of a feature's `gm-review.jsonl` whose status is `owed` or `kept`
// (the set-down hook's reading, `set_down_hooks/builders.rs`). The line names it `waits=GM:<feature>#<row>` (the row as `make
// gm-question` prints it, from 0, an unparsed line no row); a bare `waits=GM` is held by an open question of its own feature whose
// text names one of its tasks. With none, the word holds NOTHING - the entry is READY and flagged ([`flag`]), so `make
// builder-next` and the pool-idle Stop guard hand it out - and `make queue-add` refuses it. A lane condition is no GM wait: it
// waits on the lane batch or repair whose landing ends it (`waits=lane:<batch|repair>`, 468 T94; named in both messages, 468 T102).
// GUARD_EDIT_OK: feature 468 T90 - a GM wait held only by an open GM question

use std::path::Path;

use serde_json::Value;

use std::collections::{BTreeMap, BTreeSet};

use super::{Entry, Facts};

// A GM wait's word: `GM`, or `GM:<feature>#<row>`. `GUARD_EDIT_OK`: feature 468 T90 - the word's reader and writer here
pub(super) fn is_word(w: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let id = |id: &str| {
        id.split_once('#')
            .is_some_and(|(f, r)| digits(f) && digits(r))
    };
    w == "GM" || w.strip_prefix("GM:").is_some_and(id)
}

// A line's GM wait from its `waits=` words: whether it has one, and the question id it names ("" for none).
pub(super) fn of(waits: &[String]) -> (bool, String) {
    let gm = waits.iter().find(|t| is_word(t));
    let id = gm.and_then(|t| t.strip_prefix("GM:")).unwrap_or_default();
    (gm.is_some(), id.to_owned())
}

// The entry's GM wait as its line writes it, none without one.
pub(super) fn word(e: &Entry) -> Option<String> {
    let id = if e.gm_row.is_empty() {
        String::new()
    } else {
        format!(":{}", e.gm_row)
    };
    e.gm.then(|| format!("GM{id}"))
}

// The rows of the feature keyed `key` in `clone`, each line that parses (`make gm-review`'s numbering); none where it has none.
fn rows(clone: &Path, key: &str) -> Vec<Value> {
    let dirs =
        std::fs::read_dir(clone.join("specs")).map(|d| d.filter_map(Result::ok).map(|e| e.path()));
    let file = dirs
        .into_iter()
        .flatten()
        .filter(|d| super::key_of(d) == key)
        .map(|d| d.join("gm-review.jsonl"))
        .find(|f| f.is_file());
    let text = file
        .and_then(|f| std::fs::read_to_string(f).ok())
        .unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// AN OPEN GM QUESTION, the one reading both holds use (this module's GM waits and `set_down_hooks/builders.rs`' `asks_the_gm`): a
// `question` row `owed` or `kept` the GM has not reviewed. WHY (477 T507): `make gm-reviewed` records his words and a `reviewed`
// date but leaves the row's status `kept`, so on 2026-12-13 his answers in 477's rows 5-6 still held T500, T456, T458, T470,
// T490, T492 and T498 from `make builder-next`; `make gm-review` counts a row as waiting on him only while it has no `reviewed`
// (`gm_review.rs`), and so does this.
// GUARD_EDIT_OK: feature 477 T507 - a reviewed question holds nothing
#[must_use]
pub fn open(r: &Value) -> bool {
    r["kind"] == "question"
        && matches!(r["status"].as_str(), Some("owed" | "kept"))
        && r["reviewed"].as_str().is_none_or(str::is_empty)
}

// Whether `text` names `id` as a whole word (`T3`, not `T30`).
fn names(text: &str, id: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    text.match_indices(id).any(|(i, _)| {
        !word(text[..i].chars().next_back()) && !word(text[i + id.len()..].chars().next())
    })
}

// The open question that holds entry `e` of the feature keyed `key`, as `<feature>#<row>`; none for an entry with no GM wait, or
// one no open question holds.
#[must_use]
pub fn asked(clone: &Path, key: &str, e: &Entry) -> Option<String> {
    if !e.gm {
        return None;
    }
    if let Some((f, row)) = e.gm_row.split_once('#') {
        let rs = rows(clone, f);
        let at = row.parse::<usize>().ok()?;
        if rs.is_empty() {
            return moved_row(clone, f, at);
        }
        return rs.get(at).filter(|r| open(r)).map(|_| e.gm_row.clone());
    }
    let named = |r: &Value| {
        e.tasks
            .iter()
            .any(|t| names(r["question"].as_str().unwrap_or(""), t))
    };
    let i = rows(clone, key).iter().position(|r| open(r) && named(r))?;
    Some(format!("{key}#{i}"))
}

// GUARD_EDIT_OK: feature 489 T27 - a new operation: a wait on a closed feature's question read by the copy the move made of it
// A WAIT ON A MOVED QUESTION (489 T27, plan D7, D10 (b)): `GM:<feature>#<row>` whose feature has no rows here - its directory
// removed once closed - is held by the open copy `make task-move` made of that row in a successor (`moved_from` naming the old
// feature and row), named by the copy's own `<feature>#<row>`; none where no copy is open.
fn moved_row(clone: &Path, feature: &str, at: usize) -> Option<String> {
    let dirs = std::fs::read_dir(clone.join("specs")).ok()?;
    let mut found: Vec<(String, usize)> = Vec::new();
    for d in dirs.filter_map(Result::ok).map(|e| e.path()) {
        let key = super::key_of(&d);
        for (i, r) in rows(clone, &key).iter().enumerate() {
            let from = &r["moved_from"];
            let old = from["feature"].as_str().unwrap_or_default();
            let named = old.split('-').next() == Some(feature);
            if named && from["row"].as_u64() == u64::try_from(at).ok() && open(r) {
                found.push((key.clone(), i));
            }
        }
    }
    found.sort();
    found.first().map(|(k, i)| format!("{k}#{i}"))
}

// [`asked`] for each GM wait of `entries`, by its line: what [`super::board`] fills [`Facts::gm_asked`] with.
#[must_use]
pub fn all(clone: &Path, key: &str, entries: &[Entry]) -> BTreeMap<usize, Option<String>> {
    let gm = entries.iter().filter(|e| e.gm);
    gm.map(|e| (e.line, asked(clone, key, e))).collect()
}

// What entry `e`'s GM wait holds it on: its question, named; nothing where [`Facts::gm_asked`] finds none; "the GM" where it was
// not asked (facts made by hand).
#[must_use]
pub fn waits(e: &Entry, f: &Facts) -> Option<String> {
    match f.gm_asked.get(&e.line).filter(|_| e.gm) {
        _ if !e.gm => None,
        None => Some("the GM".to_owned()),
        Some(Some(id)) => Some(format!("the GM (question {id})")),
        Some(None) => None,
    }
}

// THE STOP BLOCK'S FLAG for entry `i` of `b` ([`super::Idle::flag`]): the block says a flag IN PLACE of the command, since the
// mechanism flag (451 T481) names the commands to run; a GM wait's flag alone refuses no brief, so `command` is put above it - and
// a lane wait's (468 T94), which refuses none either.
// `GUARD_EDIT_OK`: feature 468 T90 - the command kept where only the GM flag stands
#[must_use]
pub fn at_stop(b: &super::Board, i: usize, known: &BTreeSet<String>, command: &str) -> String {
    let flagged = super::flagged(b, i, known, "  ");
    let e = &b.entries[i];
    let own = flag(e, b.facts.gm_asked.get(&e.line) == Some(&None), "  ")
        + &super::lane::flag(e, &b.facts, "  ");
    if !own.is_empty() && flagged == own {
        format!("  {command}\n{own}")
    } else {
        flagged
    }
}

// The flag on an entry whose GM wait no open question holds (`unasked`), `pad` before it; nothing otherwise.
#[must_use]
pub fn flag(e: &Entry, unasked: bool, pad: &str) -> String {
    if !e.gm || !unasked {
        return String::new();
    }
    format!("{pad}FLAG: {} waits=GM but no open GM question names it. Ask one (make gm-question F=<feature> Q=<question> SOURCE=<source>, which prints its row) and write waits=GM:<feature>#<row>, or drop the word; a task wait is waits=T<n>; a lane wait is waits=lane:lane-<n> or waits=lane:r<n>\n", e.name())
}
