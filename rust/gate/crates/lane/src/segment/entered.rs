// When a stage started: the earliest first entry of any change still in the stage's set. The newest snapshot's or batch's own
// time would not do: a snapshot cut again after a red, or a batch formed again on the same hand-ins, would make changes that have
// waited for hours look new. Only a change's ejection resets its entry.

use std::collections::HashMap;

use serde_json::Value;

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.since_first_entry
// The `utc` of the earliest entry of any change that `set` names. `newest_first` holds the stage's lines, `set` among them. A
// change enters at the first line that names it (`is_set`), and an ejection of it (`is_eject`) drops that entry. Where no change
// has one, `set`'s own `utc`.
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
        .or(set["utc"].as_str())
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
