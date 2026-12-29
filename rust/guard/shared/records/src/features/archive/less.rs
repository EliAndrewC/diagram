// AN ARCHIVE WITHOUT THE TASKS A CHANGE TICKED: what a feature's archive holds after a change, less the lines and sections of the tasks it
// put there, for a layout where a finished task keeps a file of its own. [`less`] gives each archive file that then differs from the
// change's own, and what was taken out. Nothing else the change wrote there is lost: a piece it moved into a new part goes back to the
// flat record it came from.

use std::collections::BTreeMap;

use karo_text::pyjson;
use serde_json::Value;

use super::{index, joined, pieces, strings, Read, DIR, INDEX, NOTE, PLAN_DONE, RECORDS, REVIEW};
use crate::features::task_turned::{holds, Listed};

// What [`less`] gives.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Less {
    // Each file whose text is another than the change's, feature-relative; none where the file goes.
    pub files: BTreeMap<String, Option<String>>,
    // The tasks taken out, each with its line and its section as the archive had them.
    pub tasks: Vec<Listed>,
}

// The archive as `after` reads it, less the tasks `gone`, against the one `before` reads.
#[must_use]
pub fn less(before: Read, after: Read, gone: &[String]) -> Less {
    let mut out = Less {
        files: BTreeMap::new(),
        tasks: gone
            .iter()
            .map(|id| Listed {
                id: id.clone(),
                ..Listed::default()
            })
            .collect(),
    };
    let (had, has) = (index(before), index(after));
    // the parts of `record` that the change added
    let new = |record: &str| -> Vec<String> {
        let had = strings(&had["parts"][record]);
        let has = strings(&has["parts"][record]);
        has.into_iter().filter(|p| !had.contains(p)).collect()
    };
    for record in RECORDS {
        flat(&mut out, (before, after), record, &new(record));
    }
    let reviews = new(REVIEW);
    if !reviews.is_empty() {
        out.files
            .insert(REVIEW.to_owned(), live(before, after, &reviews));
    }
    for part in RECORDS.into_iter().flat_map(new).chain(reviews) {
        out.files.insert(format!("{DIR}/{part}"), None);
        for path in [INDEX, NOTE] {
            out.files.insert(path.to_owned(), before(path));
        }
    }
    out
}

// `record`'s flat file, with the pieces of the change's `new` parts and without those of the tasks taken out, which go to `out`'s own.
fn flat(out: &mut Less, (before, after): (Read, Read), record: &str, new: &[String]) {
    let old = before(record);
    let (_, had) = pieces(record, old.as_deref().unwrap_or_default());
    let (head, has) = pieces(record, &joined(after, new, record));
    let mut kept = Vec::new();
    for piece in has {
        let (lead, _, text) = &piece;
        let taken = out
            .tasks
            .iter_mut()
            .find(|t| holds([t.id.as_str()], lead))
            .filter(|_| !had.contains(&piece));
        match taken {
            Some(task) if record == PLAN_DONE => task.section += text,
            Some(task) => task.block += text,
            None => kept.push(piece),
        }
    }
    let text = if kept == had {
        old
    } else {
        let whole = after(record).or(old).unwrap_or_default();
        // its title and the blank line after it, which no piece holds
        let title = whole.lines().next().filter(|l| l.starts_with("# "));
        let title = title.map_or(String::new(), |l| format!("{l}\n\n"));
        let body: String = kept.into_iter().map(|(.., text)| text).collect();
        Some(format!("{title}{head}{body}"))
    };
    if text != after(record) {
        out.files.insert(record.to_owned(), text);
    }
}

// The live review record with the entries of the change's `new` parts back in it: the text before where that says the same.
fn live(before: Read, after: Read, new: &[String]) -> Option<String> {
    let read = |text: Option<String>| -> Value {
        text.and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_else(|| Value::Object(serde_json::Map::new()))
    };
    let mut whole = read(after(REVIEW));
    for part in new {
        for (key, value) in read(after(&format!("{DIR}/{part}")))
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, _)| *key != "part")
        {
            match (value, &mut whole[key.as_str()]) {
                (Value::Object(cut), Value::Object(kept)) => {
                    for (k, v) in cut {
                        kept.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                }
                (Value::Array(cut), Value::Array(kept)) => kept.extend(cut.iter().cloned()),
                (cut, missing @ Value::Null) => *missing = cut.clone(),
                _ => {}
            }
        }
    }
    if whole == read(before(REVIEW)) {
        return before(REVIEW);
    }
    Some(pyjson::dumps(&whole, Some(1), false) + "\n")
}

#[cfg(test)]
mod tests;
