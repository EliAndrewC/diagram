// `record merge-answers <source-tree> <root>`: the check answers of another tree (`<source-tree>/.git/record-checks`) merged into
// those of `<root>`. `scripts/state-sync.sh` restores the answers it fetched this way.
//
// An answer `<root>` never had is copied. For one both have, every fingerprint either answered is kept, and the newer record's
// result.
//
// Values are compared in the order the `jq` program gives them, which ranks every type, so that a record with a malformed field
// still has a place.
//
// A record that cannot be merged is named on stderr with its reason, the rest are merged and the command exits 3, so that a caller
// may go on with what was merged and say what was not. A file that cannot be read or written exits 1.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use karo_text::pyjson;
use serde_json::{json, Map, Value};

use crate::record::owed::answers;
use crate::Reply;

// A record's `answered` list. A missing, null or false one counts as empty; anything else that is no list makes the record one
// that cannot be merged.
fn alternative_list(rec: &Map<String, Value>) -> Option<Vec<Value>> {
    match rec.get("answered") {
        None | Some(Value::Null | Value::Bool(false)) => Some(Vec::new()),
        Some(Value::Array(items)) => Some(items.clone()),
        Some(_) => None,
    }
}

// A record's `utc`, or the empty string where it is missing, null or false.
fn utc_of(rec: &Map<String, Value>) -> Value {
    match rec.get("utc") {
        None | Some(Value::Null | Value::Bool(false)) => json!(""),
        Some(other) => other.clone(),
    }
}

// Whether `a` comes after `b`: strings by text, numbers by value, everything else by its type's rank.
fn jq_greater(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(x), Value::String(y)) => x > y,
        (Value::Number(x), Value::Number(y)) => {
            x.as_f64().unwrap_or(0.0) > y.as_f64().unwrap_or(0.0)
        }
        _ => type_rank(a) > type_rank(b),
    }
}

// The rank of each type: null, false, true, number, string, array, object.
fn type_rank(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Bool(false) => 1,
        Value::Bool(true) => 2,
        Value::Number(_) => 3,
        Value::String(_) => 4,
        Value::Array(_) => 5,
        Value::Object(_) => 6,
    }
}

// The order of the values of an `answered` list, which puts equal ones side by side for the removal of duplicates.
fn jq_order(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::String(x), Value::String(y)) => x.cmp(y),
        (Value::Number(x), Value::Number(y)) => x
            .as_f64()
            .partial_cmp(&y.as_f64())
            .unwrap_or(Ordering::Equal),
        _ => type_rank(a).cmp(&type_rank(b)),
    }
}

// The merged record: `mine` with every fingerprint either answered and, where `theirs` is newer, its `fingerprint`, `result` and
// `utc`.
fn merged(mine: &Map<String, Value>, theirs: &Map<String, Value>) -> Option<Map<String, Value>> {
    let mut all = alternative_list(mine)?;
    all.extend(alternative_list(theirs)?);
    all.sort_by(jq_order);
    all.dedup_by(|a, b| jq_order(a, b) == Ordering::Equal && a == b);
    let mut out = mine.clone();
    out.insert("answered".to_owned(), Value::Array(all));
    // PROCESS: RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes
    let mut links = answers::links_kept(mine);
    links.extend(answers::links_kept(theirs));
    links.sort();
    links.dedup();
    if !links.is_empty() {
        out.insert(answers::LINKS.to_owned(), json!(links));
    }
    if jq_greater(&utc_of(theirs), &utc_of(mine)) {
        for key in ["fingerprint", "result", "utc"] {
            out.insert(
                key.to_owned(),
                theirs.get(key).cloned().unwrap_or(Value::Null),
            );
        }
    }
    Some(out)
}

fn read_map(path: &Path) -> Option<Map<String, Value>> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<Value>(&text)
        .ok()?
        .as_object()
        .cloned()
}

// The source's store files in file-name order, so that failures are always told in the same order.
fn store_files(store: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(store)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files
}

// Why a record cannot be merged, naming the tree to mend it in, or nothing where it can.
fn unmergeable(rec: Option<&Map<String, Value>>, tree: &str) -> Option<String> {
    match rec {
        None => Some(format!("it is no JSON object in {tree}")),
        Some(m) if alternative_list(m).is_none() => {
            Some(format!("its `answered` is no list in {tree}"))
        }
        Some(_) => None,
    }
}

// One source file copied or merged, and why where it could not be merged, the target then left as it was. A merged record is
// written beside the target and renamed over it, so that no reader meets half a record.
fn merge_one(source: &Path, target: &Path) -> std::io::Result<Option<String>> {
    if !target.is_file() {
        std::fs::copy(source, target)?;
        return Ok(None);
    }
    let tmp = PathBuf::from(format!("{}.tmp", target.display()));
    let (mine, theirs) = (read_map(target), read_map(source));
    let parsed = mine
        .as_ref()
        .zip(theirs.as_ref())
        .and_then(|(m, q)| merged(m, q));
    let Some(out) = parsed else {
        return Ok(unmergeable(mine.as_ref(), "the root")
            .or_else(|| unmergeable(theirs.as_ref(), "the source tree")));
    };
    let body = pyjson::dumps(&Value::Object(out), Some(2), false) + "\n";
    std::fs::write(&tmp, body)?;
    std::fs::rename(&tmp, target)?;
    Ok(None)
}

// Merge every record of the source tree's store into `root`'s.
pub(super) fn cli(args: &[String]) -> Reply {
    let (Some(source), Some(root)) = (args.first(), args.get(1)) else {
        return Reply {
            stdout: String::new(),
            stderr: "usage: karo-gate record merge-answers <source-tree> <root>\n".to_owned(),
            code: 2,
        };
    };
    let from = Path::new(source).join(".git/record-checks");
    if !from.is_dir() {
        return Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0,
        };
    }
    let to = Path::new(root).join(".git/record-checks");
    if let Err(why) = std::fs::create_dir_all(&to) {
        return Reply {
            stdout: String::new(),
            stderr: format!("merge-answers: {why}\n"),
            code: 1,
        };
    }
    let mut code = 0;
    let mut said = String::new();
    for file in store_files(&from) {
        let name = file
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        match merge_one(&file, &to.join(&name)) {
            Ok(None) => {}
            Ok(Some(why)) => {
                said += &format!(
                    "merge-answers: {name}: not merged - {why}, and the root's stands; mend or delete it there\n"
                );
                code = if code == 1 { 1 } else { 3 };
            }
            Err(e) => {
                said += &format!("merge-answers: {name}: {e}\n");
                code = 1;
            }
        }
    }
    Reply {
        stdout: String::new(),
        stderr: said,
        code,
    }
}

#[cfg(test)]
mod tests;
