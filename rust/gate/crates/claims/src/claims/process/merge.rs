// The process claims' two files merged key by key from the three sides of a merge, as the carry's rules ask
// (`rust/gate/crates/land_carry/src/carry/claims_rows.rs`): the index ([`super::INDEX`]) by [`index`], and the decision blocks its rows
// were judged at ([`super::BLOCKS`]) by [`blocks`], after it. The research claims' index is merged by [`index`] too. A store of either
// that is merged alone, with no merged index to read, is both sides' entries ([`stores`]). Two close-outs in flight add rows at neighboring keys, where git's text
// merge stops though no row is in question. Each file is written by its own writer's text, so that nothing reads the merge as stale.

use std::cmp::Ordering;

use serde_json::{Map, Value};

use super::super::index::{field, index_text, is, map_of, store_text, Index};
use super::cited;

// The index merged from its three sides' texts. A row only one side added, changed or removed is that side's, and one both changed alike
// is taken. Of a row both changed differently, the side that leaves its claim owed wins ([`owing`]): a check run once too often costs a
// little, and one lost is not seen. Where neither does, the later check wins ([`later`]).
//
// # Errors
//
// A side that is no JSON object, or the keys of the rows both sides checked on one day with different verdicts.
pub fn index(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    let (base, ours, theirs) = (map_of(base)?, map_of(ours)?, map_of(theirs)?);
    let mut out = Index::new();
    let mut stuck: Vec<&str> = Vec::new();
    let mut put = |key: &String, row: Option<Value>| {
        if let Some(row) = row {
            out.insert(key.clone(), row);
        }
    };
    for key in ours
        .keys()
        .chain(theirs.keys().filter(|k| !ours.contains_key(*k)))
    {
        let (was, o, t) = (base.get(key), ours.get(key), theirs.get(key));
        if o == t || t == was {
            put(key, o.cloned());
        } else if o == was {
            put(key, t.cloned());
        } else {
            match owing(o, t) {
                Ok(row) => put(key, row.cloned()),
                Err((o, t)) => match later(o, t) {
                    Some(row) => put(key, Some(row)),
                    None => stuck.push(key),
                },
            }
        }
    }
    if stuck.is_empty() {
        return Ok(index_text(&out));
    }
    Err(format!(
        "both sides checked a claim on one day, with different verdicts: {}",
        stuck.join(", ")
    ))
}

// Of a row's two sides, the one that leaves its claim owed (`super::owed::why`): the removal, since a claim that stands with no row is
// new, else the row a triage marked touched; where neither does, the two rows, to be weighed by [`later`].
fn owing<'a>(
    ours: Option<&'a Value>,
    theirs: Option<&'a Value>,
) -> Result<Option<&'a Value>, (&'a Value, &'a Value)> {
    let (Some(o), Some(t)) = (ours, theirs) else {
        return Ok(None);
    };
    [o, t]
        .into_iter()
        .find(|row| is(row, "triage", "touched"))
        .map(Some)
        .ok_or((o, t))
}

// The day a row was last answered: the latest of its check's (`checked` in the process index, `date` in the research one) and its
// triage's; "" where it names none.
fn day(row: &Value) -> &str {
    ["checked", "date", "triaged"]
        .into_iter()
        .map(|key| field(row, key))
        .max()
        .unwrap_or_default()
}

// Of two rows that each answer the claim, the later answer; of one day's two, ours, with the blocks both were judged at where both
// judged one code ([`joined`]). `None` where one day gave two verdicts, since nothing says which stands. No check is lost by the choice:
// a row holds the fingerprints of the code and the research it was judged at, so a claim that the merge moved past them reads as owed.
fn later(ours: &Value, theirs: &Value) -> Option<Value> {
    match day(ours).cmp(day(theirs)) {
        Ordering::Greater => Some(ours.clone()),
        Ordering::Less => Some(theirs.clone()),
        Ordering::Equal if ours.get("verdict") != theirs.get("verdict") => None,
        Ordering::Equal if ours.get("code") != theirs.get("code") => Some(ours.clone()),
        Ordering::Equal => Some(joined(ours, theirs)),
    }
}

// `ours` with the blocks `theirs` was judged at added after its own, for each decision that both hold under one `ident` digest. A page
// of the research index names a snapshot and lists no blocks, so its row is ours as it stands.
fn joined(ours: &Value, theirs: &Value) -> Value {
    let mut row = ours.clone();
    let pages = row.get_mut("pages").and_then(Value::as_object_mut);
    for (name, page) in pages.into_iter().flatten() {
        let other = &theirs["pages"][name.as_str()];
        if page.get("ident") != other.get("ident") {
            continue;
        }
        let more = other["blocks"].as_array().cloned().unwrap_or_default();
        if let Some(own) = page.get_mut("blocks").and_then(Value::as_array_mut) {
            for block in more {
                if !own.contains(&block) {
                    own.push(block);
                }
            }
        }
    }
    row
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
    let mut out = union(sides)?;
    let named = cited(&index);
    out.retain(|digest, _| named.contains(digest.as_str()));
    Ok(store_text(&out))
}

// A store of either index merged alone: every entry of either side, also one that no row cites, which the file's next writer drops.
//
// # Errors
//
// As [`blocks`].
pub fn stores(sides: &[String]) -> Result<String, String> {
    Ok(store_text(&union(sides)?))
}

// The entries of every one of `sides`, each keyed by a digest and so alike wherever it stands.
fn union(sides: &[String]) -> Result<Map<String, Value>, String> {
    let mut out: Map<String, Value> = Map::new();
    for side in sides {
        for (digest, text) in map_of(side)? {
            if out.get(&digest).is_some_and(|held| *held != text) {
                return Err(format!("two texts under one digest: {digest}"));
            }
            out.insert(digest, text);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
