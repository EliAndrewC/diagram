// The glossary the map's explanations and the record's pages share (`interactive/glossary.py`, feature 134; ported by feature 449 T148,
// phase 4's S5, `ask:449-phase4-slices`): the terms read from `assets/glossary.json`, and the record's copy of them, the script
// `research/assets/glossary.js` the site carries (feature 209). The page writer (`page.py`, S7) still reads the glossary through the
// Python `glossary.py`, which only reads; every write of the glossary's files is this crate's (FR-003, `ask:449-T81-slices`).
//
// The one-word-per-file source the JSON is assembled from is [`source`] (`glossary_source.py`, feature 259).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::{content, Error, Result};

pub mod source;

// One term: the variants matched in the prose, its definition, and whether its variants match only as written (`"cased": true`,
// feature 265 FR-003: `ochiba`, the fallen leaves, must not wrap Ochiba, the manor of that name).
#[derive(Debug, Clone, PartialEq)]
pub struct Term {
    pub term: String,
    pub variants: Vec<String>,
    pub definition: Value,
    pub cased: bool,
}

// `GLOSSARY` and `CASED` as the module builds them at import: each term of `glossary.json` in the file's order, its `variants` and
// `def` indexed as the Python indexes them (a missing one Python's `KeyError`).
//
// # Errors
// The file unreadable or not JSON, an entry that is not an object, or one with no `variants` or `def`.
pub fn load(tree: &Path) -> Result<Vec<Term>> {
    let data = content::content(tree, "glossary.json")?;
    let Value::Object(map) = data else {
        return Err(Error::new(
            "AttributeError",
            format!(
                "'{}' object has no attribute 'items'",
                l7r_base::blocked::type_name(&data)
            ),
        ));
    };
    map.iter()
        .map(|(term, entry)| term_of(term, entry))
        .collect()
}

fn term_of(term: &str, entry: &Value) -> Result<Term> {
    let field = |k: &str| {
        entry
            .get(k)
            .ok_or_else(|| Error::new("KeyError", format!("'{k}'")))
    };
    let variants = match field("variants")? {
        Value::Array(items) => items
            .iter()
            .map(|v| v.as_str().map(str::to_owned).ok_or_else(not_text))
            .collect::<Result<Vec<String>>>()?,
        _ => return Err(not_text()),
    };
    Ok(Term {
        term: term.to_owned(),
        variants,
        definition: field("def")?.clone(),
        cased: entry.get("cased").is_some_and(l7r_base::pyjson::truthy),
    })
}

// A variant that is not text: the record's glossary holds strings only, and a reader of one that is not would fail as the Python's
// `len()` and `lower()` do.
fn not_text() -> Error {
    Error::new("TypeError", "a glossary variant is text")
}

// The record's copy of the glossary as the script `glossary.js` (`record_glossary_js`, feature 209): each term with its variants longest
// first (a stable sort, so "head race" wins over "head" and equals keep their order), its definition, and `cased` where it is.
#[must_use]
pub fn record_glossary_js(terms: &[Term]) -> String {
    let entries: Vec<Value> = terms
        .iter()
        .map(|t| {
            let mut variants = t.variants.clone();
            variants.sort_by_key(|v| std::cmp::Reverse(v.chars().count()));
            let mut entry = Map::new();
            entry.insert("term".into(), json!(t.term));
            entry.insert("variants".into(), json!(variants));
            entry.insert("def".into(), t.definition.clone());
            if t.cased {
                entry.insert("cased".into(), Value::Bool(true));
            }
            Value::Object(entry)
        })
        .collect();
    format!(
        "// DERIVED FILE - written by `make glossary` from l7r/diagram/interactive/assets/glossary.json (features 207 and 209). Never\n\
         // edit here: add or change a term in glossary.json and run `make glossary`; the gate fails while the two differ.\n\
         window.RECORD_GLOSSARY = {};\n",
        l7r_base::pyjson::dumps(&Value::Array(entries), Some(1), false)
    )
}

// The terms no variant of which `corpus` holds as a whole word (doctrine row 45, 496 T26: a glossary term nothing uses), matched as the
// pages' tooltips match them - a `cased` term as written, any other in any case.
#[must_use]
pub fn unused(terms: &[Term], corpus: &str) -> Vec<String> {
    let held = |cased: bool, text: &str| {
        let one = |v: &String| if cased { v.clone() } else { v.to_lowercase() };
        let of = terms.iter().enumerate().filter(|(_, t)| t.cased == cased);
        found(text, of.map(|(n, t)| (n, t.variants.iter().map(one))))
    };
    let mut used = held(true, corpus);
    used.extend(held(false, &corpus.to_lowercase()));
    terms
        .iter()
        .enumerate()
        .filter(|(n, _)| !used.contains(n))
        .map(|(_, t)| t.term.clone())
        .collect()
}

// Which of `terms`, each its number and its variants, `text` holds as a whole word: no letter or digit on either side. ONE PASS OVER
// THE TEXT (511 T09): a variant's first word, wherever the variant stands whole, is a word of the text, so each word of the text is
// looked up among the first words and the variant compared there alone. WHY: a search of the whole record for each variant of 3,105
// terms took 54 CPU-seconds, on every `make quick` and every `make task-add` (2026-12-23). A variant with no letter or digit is none.
fn found<V: Iterator<Item = String>>(
    text: &str,
    terms: impl Iterator<Item = (usize, V)>,
) -> BTreeSet<usize> {
    let mut by_word: HashMap<String, Vec<(usize, usize, String)>> = HashMap::new();
    for (n, variants) in terms {
        for v in variants {
            let first = words(&v).next().map(|(at, w)| (at, w.to_owned()));
            if let Some((at, word)) = first {
                by_word.entry(word).or_default().push((n, at, v));
            }
        }
    }
    let mut out = BTreeSet::new();
    for (at, word) in words(text) {
        for (n, lead, v) in by_word.get(word).into_iter().flatten() {
            let whole = || {
                let start = at.checked_sub(*lead)?;
                let after = text.get(start..)?.strip_prefix(v.as_str())?;
                let before = text[..start].chars().next_back();
                let bare = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
                Some(bare(before) && bare(after.chars().next()))
            };
            if !out.contains(n) && whole() == Some(true) {
                out.insert(*n);
            }
        }
    }
    out
}

// Each run of letters and digits in `text`, with where it starts.
fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| (w.as_ptr() as usize - text.as_ptr() as usize, w))
}

#[cfg(test)]
mod tests;
