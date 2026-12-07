//! What makes a process claim owed (feature 479 T15; plan D14, `make claims-owed`'s rule reused): new; its unit's code moved; a
//! triage named it; or what it cites moved since its last verdict - in full where its idents, an `ident.json` or a `decision.md`
//! block the index's snapshot cannot show again changed, else a TRIAGE of the decision's changed blocks (`claims-triage`'s
//! question). Not reused: the research rule's code triage (`code triage`, a unit's diff hunks for the triage agent), since D14 sends
//! only a changed decision to triage and a changed citer to a full check; and the landing's mixed-build reading, since no landing
//! waits on a process claim (D14).

use serde_json::{Map, Value};

use super::found::Claim;
use crate::claims::index::{field, is, Index};

/// Why a claim is owed only a triage.
pub const TRIAGE: &str = "triage";

/// Why `c`, whose last row is `was`, is owed, or `None` where it is not; `store` the decision blocks' kept texts.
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

/// (key, why) for every claim of `claims` owed, in key order.
pub fn owed(claims: &[Claim], index: &Index, store: &Map<String, Value>) -> Vec<(String, String)> {
    claims
        .iter()
        .filter_map(|c| why(c, index.get(&c.key), store).map(|w| (c.key.clone(), w.to_owned())))
        .collect()
}
