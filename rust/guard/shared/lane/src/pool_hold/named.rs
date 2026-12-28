// A task the GM named a priority in words, marked with those words: `make prioritize T= F= NAMED="<the GM's words>"`. The mark moves
// nothing - `make prioritize` alone puts a task first - but the coordinator's watchdog says a marked task that has neither landed nor moved
// for an hour, wherever it stands on the priority list or off it. Without the mark, a task he called urgent and nobody put on the list
// would wait unseen, since a reader of the list cannot tell what is missing from it.
//
// A mark stands until its task lands, when it is read no more, or until `make prioritize T= F= CLEAR=1` takes it off. It follows a task
// that moves to another id, and goes with one whose box is nowhere any more ([`turned`]).

use std::path::Path;

use serde_json::{json, Value};

// The marks' file, in the git common directory beside the priority's.
pub const FILE: &str = "pool-named.json";

// A marked task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    // As a reader names it: `502 T44`.
    pub name: String,
    // The GM's words that call it a priority.
    pub words: String,
    pub utc: String,
}

// The marks under `common`, in the order they were made; none where no file stands or it does not parse.
#[must_use]
pub fn read(common: &Path) -> Vec<Named> {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let of = |t: &Value| {
        let field = |k: &str| t[k].as_str().map(str::to_owned);
        Some(Named {
            name: field("name")?,
            words: field("words")?,
            utc: field("utc")?,
        })
    };
    v.as_array().into_iter().flatten().filter_map(of).collect()
}

// `name` marked with `words` at `utc`, in place of an earlier mark of it.
//
// # Errors
// The file's path and the write's error, where it cannot be written.
pub fn set(common: &Path, name: &str, words: &str, utc: &str) -> Result<(), String> {
    let _lists = super::lock::taken(common)?;
    let mut all = read(common);
    all.retain(|n| n.name != name);
    all.push(Named {
        name: name.to_owned(),
        words: words.to_owned(),
        utc: utc.to_owned(),
    });
    write(common, &all)
}

// The mark of `name` taken off: whether it had one.
//
// # Errors
// The file's path and the write's error, where it cannot be written.
pub fn clear(common: &Path, name: &str) -> Result<bool, String> {
    let _lists = super::lock::taken(common)?;
    let mut all = read(common);
    let before = all.len();
    all.retain(|n| n.name != name);
    if all.len() == before {
        return Ok(false);
    }
    write(common, &all).map(|()| true)
}

// Each mark's name turned by `turn`, to another where its task moved or to none, which takes the mark off; whether any changed. A task
// marked under both names keeps its first mark.
//
// # Errors
// The file's path and the write's error, where it cannot be written.
pub fn turned(common: &Path, turn: &dyn Fn(&str) -> Option<String>) -> Result<bool, String> {
    let _lists = super::lock::taken(common)?;
    let all = read(common);
    let mut new: Vec<Named> = Vec::new();
    for mark in &all {
        let Some(name) = turn(&mark.name) else {
            continue;
        };
        if !new.iter().any(|n| n.name == name) {
            new.push(Named {
                name,
                ..mark.clone()
            });
        }
    }
    if new == all {
        return Ok(false);
    }
    write(common, &new).map(|()| true)
}

// The file written whole, through a scratch file and a rename.
fn write(common: &Path, all: &[Named]) -> Result<(), String> {
    let p = common.join(FILE);
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    let rows: Vec<Value> = all
        .iter()
        .map(|n| json!({"name": n.name, "words": n.words, "utc": n.utc}))
        .collect();
    std::fs::write(&scratch, Value::from(rows).to_string() + "\n")
        .and_then(|()| std::fs::rename(&scratch, &p))
        .map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(test)]
mod tests;
