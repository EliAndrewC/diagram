// The settings files, merged by setting. A setting is a person's decision, so two that differ stop as any record does. Two that make one
// decision and differ in the words of why, in who or in the time are no conflict: the later is taken. `make tiers` can write one value
// twice, once on a tree that lacks the first commit, and the second commit then stopped every filing of that tree (S1976).

use std::collections::BTreeMap;

use karo_text::settings_file::{alone, entries, with, SWITCHES};
use serde_json::{Map, Value};

use super::by_key;

type Entry = Map<String, Value>;

// What an entry says of its making; the rest of it is the decision.
const OF_ITS_MAKING: [&str; 3] = ["why", "who", "utc"];

fn decision(entry: &Entry) -> Entry {
    let mut entry = entry.clone();
    entry.retain(|key, _| !OF_ITS_MAKING.contains(&key.as_str()));
    entry
}

fn utc(entry: &Entry) -> &str {
    entry.get("utc").and_then(Value::as_str).unwrap_or_default()
}

// The entries of `text` by name: the switches' file holds a table a setting, any other is one entry, under the name "the setting".
fn read(path: &str, text: &str) -> Result<BTreeMap<String, Entry>, String> {
    let all = entries(text)?;
    if path != SWITCHES {
        let one = (!all.is_empty()).then(|| ("the setting".to_owned(), all));
        return Ok(one.into_iter().collect());
    }
    let table = |(name, value): (String, Value)| match value {
        Value::Object(entry) => Ok((name, entry)),
        _ => Err(format!("{name} is no table")),
    };
    all.into_iter().map(table).collect()
}

fn comments(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with('#')).collect()
}

// The three sides of the settings file `path` merged, laid out as ours, or as theirs where theirs alone changed the comments.
// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key
pub(super) fn merged(path: &str, texts: [&str; 3]) -> Result<String, String> {
    let [base, mut ours, mut theirs] = [
        read(path, texts[0])?,
        read(path, texts[1])?,
        read(path, texts[2])?,
    ];
    for (name, mine) in &mut ours {
        let Some(yours) = theirs.get_mut(name) else {
            continue;
        };
        let was = base.get(name);
        if was == Some(mine) || was == Some(yours) || decision(mine) != decision(yours) {
            continue;
        }
        if utc(yours) > utc(mine) {
            mine.clone_from(yours);
        } else {
            yours.clone_from(mine);
        }
    }
    let sides = [base, ours, theirs];
    let all = by_key(&sides, String::clone)?;
    let [was, mine, yours] = texts.map(comments);
    let frame = if yours == was || yours == mine {
        texts[1]
    } else if mine == was {
        texts[2]
    } else {
        return Err("both sides changed the comments".to_owned());
    };
    if path != SWITCHES {
        return Ok(alone(frame, all.values().next()));
    }
    let held = read(path, frame)?;
    let mut out = frame.to_owned();
    for name in sides.iter().flat_map(BTreeMap::keys) {
        if held.get(name) != all.get(name) {
            out = with(&out, name, all.get(name))?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
