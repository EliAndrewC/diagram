// A STAGE'S START (501 T27; the GM 2026-12-21: "once one or more commits begins promoting, then that time is the time that gets
// recorded basically until those commits ... actually land on develop ... if commits are ejected and then begin promoting later,
// that's fine. They don't have to use the earlier time"): `promoting since` and `validating since` are the earliest first entry of
// any change still in the stage's set, never the newest snapshot's or batch's own time - a re-snapshot after a red, or a batch
// formed again on the same hand-ins, keeps it; a change's entry is reset by its ejection alone. WHY: at 16:57Z 2026-12-21 the line
// read `79 promoting since 11:57` (ET), check-3485's own time, though most of the 79 had been promoting since check-3483 at 14:00Z,
// through two red snapshots.

use std::collections::HashMap;

use serde_json::Value;

// The `utc` of the earliest entry standing of any change of `set` (its `changes`), from the stage's lines `newest_first`, `set`
// among them: each change's entry the `utc` of the first line `is_set` names it in, dropped by an ejection of it (`is_eject`, its
// `change`) after; `set`'s own `utc` where none of its changes has one.
pub(super) fn since<'a>(
    newest_first: &'a [Value],
    set: &'a Value,
    is_set: impl Fn(&Value) -> bool,
    is_eject: impl Fn(&Value) -> bool,
) -> Option<&'a str> {
    let mut entry: HashMap<&str, &str> = HashMap::new();
    for x in newest_first.iter().rev() {
        if is_eject(x) {
            if let Some(c) = x["change"].as_str() {
                entry.remove(c);
            }
        } else if is_set(x) {
            let Some(utc) = x["utc"].as_str() else {
                continue;
            };
            for c in changes(x) {
                entry.entry(c).or_insert(utc);
            }
        }
    }
    changes(set)
        .filter_map(|c| entry.get(c).copied())
        .min()
        .or_else(|| set["utc"].as_str())
}

// A set line's changes, by their commits.
fn changes(v: &Value) -> impl Iterator<Item = &str> {
    v["changes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

#[cfg(test)]
mod tests;
