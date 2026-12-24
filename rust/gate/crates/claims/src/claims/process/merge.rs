// The process claims' two files merged key by key from the three sides of a merge, as the carry's rules ask
// (`rust/gate/crates/land_carry/src/carry/claims_rows.rs`): the index ([`super::INDEX`]) by [`index`], and the decision blocks its rows
// were judged at ([`super::BLOCKS`]) by [`blocks`], after it. Two close-outs in flight add rows at neighboring keys, where git's text
// merge stops though no row is in question. Each file is written by its own writer's text, so that nothing reads the merge as stale.

use serde_json::{Map, Value};

use super::super::index::{index_text, is, map_of, store_text, Index};
use super::cited;

// The index merged from its three sides' texts. A row only one side added, changed or removed is that side's, and one both changed alike
// is taken. Of a row both changed differently, the side that leaves its claim owed wins ([`owing`]): a check run once too often costs a
// little, and one lost is not seen.
//
// # Errors
//
// A side that is no JSON object, or the keys of the rows both sides changed where neither side leaves the claim owed.
pub fn index(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let (base, ours, theirs) = (map_of(base)?, map_of(ours)?, map_of(theirs)?);
    let mut out = Index::new();
    let mut stuck: Vec<&str> = Vec::new();
    for key in ours
        .keys()
        .chain(theirs.keys().filter(|k| !ours.contains_key(*k)))
    {
        let (was, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        let row = if o == t || t == was {
            o
        } else if o == was {
            t
        } else if let Some(row) = owing(o, t) {
            row
        } else {
            stuck.push(key);
            continue;
        };
        if let Some(row) = row {
            out.insert(key.clone(), row.clone());
        }
    }
    if stuck.is_empty() {
        return Ok(index_text(&out));
    }
    Err(format!(
        "both sides changed a claim's row, and neither leaves it owed a check: {}",
        stuck.join(", ")
    ))
}

// Of a row's two sides, the one that leaves its claim owed (`super::owed::why`): the removal, since a claim that stands with no row is
// new, else the row a triage marked touched; `None` where neither does.
fn owing<'a>(ours: Option<&'a Value>, theirs: Option<&'a Value>) -> Option<Option<&'a Value>> {
    let (Some(o), Some(t)) = (ours, theirs) else {
        return Some(None);
    };
    [o, t]
        .into_iter()
        .find(|row| is(row, "triage", "touched"))
        .map(Some)
}

// The blocks file for `index`, the merged index's text, out of the `sides` that hold it: each block a row cites, and no other, as the
// writer leaves the file. A block is keyed by its text's digest, so the sides are joined and never set against each other. A block that
// no side holds is left out, and its row reads as owed a full check.
//
// # Errors
//
// A text that is no JSON object, or a digest two sides hold with different texts.
pub fn blocks(index: &str, sides: &[String]) -> Result<String, String> {
    let index = map_of(index)?;
    let mut out: Map<String, Value> = Map::new();
    for side in sides {
        for (digest, text) in map_of(side)? {
            if out.get(&digest).is_some_and(|held| *held != text) {
                return Err(format!("two texts under one digest: {digest}"));
            }
            out.insert(digest, text);
        }
    }
    let named = cited(&index);
    out.retain(|digest, _| named.contains(digest.as_str()));
    Ok(store_text(&out))
}

#[cfg(test)]
mod tests;
