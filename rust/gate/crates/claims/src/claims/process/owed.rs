// What makes a process claim owed, by the rule of the research claims (`make claims-owed`): it is new; its unit's code moved; a triage
// named it; or what it cites moved since its last verdict. That last is a full check where its idents or an `ident.json` changed, or
// where the store no longer holds every decision block it was judged at; else it is a TRIAGE of the decision's changed blocks.
// Two parts of the research rule are left out: its code triage (a unit's diff hunks for the triage agent), since only a changed decision
// goes to triage here and a changed citer gets a full check; and its second look at rows cleared by a gate built with uncommitted code,
// since no landing waits on a process claim.

use serde_json::{Map, Value};

use super::found::Claim;
use crate::claims::index::{field, is, Index};

// Why a claim is owed only a triage.
pub const TRIAGE: &str = "triage";

// Why `c`, whose last row is `was`, is owed, or `None` where it is not; `store` the decision blocks' kept texts.
pub fn why(c: &Claim, was: Option<&Value>, store: &Map<String, Value>) -> Option<&'static str> {
    let Some(was) = was.filter(|w| w.is_object()) else {
        return Some("new");
    };
    if !is(was, "code", &c.code) {
        return Some("code changed");
    }
    if is(was, "triage", "touched") {
        return Some("triage touched");
    }
    if is(was, "research", &c.research) {
        return None;
    }
    let old = was.get("pages").and_then(Value::as_object);
    let full = old.is_none_or(|old| {
        old.len() != c.pages.len()
            || c.pages.iter().any(|(ident, now)| {
                old.get(ident).is_none_or(|then| {
                    field(then, "ident") != field(now, "ident")
                        || then["blocks"].as_array().is_none_or(|b| {
                            b.iter()
                                .any(|d| d.as_str().is_none_or(|d| !store.contains_key(d)))
                        })
                })
            })
    });
    Some(if full { "decision changed" } else { TRIAGE })
}

// (key, why) for every claim of `claims` owed, in key order.
pub fn owed(claims: &[Claim], index: &Index, store: &Map<String, Value>) -> Vec<(String, String)> {
    claims
        .iter()
        .filter_map(|c| why(c, index.get(&c.key), store).map(|w| (c.key.clone(), w.to_owned())))
        .collect()
}
