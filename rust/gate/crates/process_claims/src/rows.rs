// The rows of a claims index and the store beside it: read, asked a field of, and written.

use std::path::Path;

use karo_text::pyjson::{dumps, sorted};
use serde_json::{Map, Value};

use crate::record::repo::{fail, Fail};

// The index's rows, in the order they were read or written.
pub type Index = Map<String, Value>;
// The texts or the blocks beside an index, each by its digest.
pub type Store = Map<String, Value>;

// Does a JSON value hold anything: not null, false, zero or empty?
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
    }
}

// Is the field `key` of `row` the text `text`?
pub fn is(row: &Value, key: &str, text: &str) -> bool {
    row.get(key).and_then(Value::as_str) == Some(text)
}

// The field `key` of `row` as text, empty where it is absent or no string.
pub fn field<'a>(row: &'a Value, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

// A JSON file's object, or an empty one where there is no file.
pub fn load_map(path: &Path) -> Result<Map<String, Value>, Fail> {
    if !path.is_file() {
        return Ok(Map::new());
    }
    let text = std::fs::read_to_string(path).map_err(fail)?;
    map_of(&text).map_err(|e| format!("{}: {e}", path.display()))
}

// A JSON text's object.
pub fn map_of(text: &str) -> Result<Map<String, Value>, Fail> {
    match serde_json::from_str::<Value>(text)
        .map_err(|e| format!("json.decoder.JSONDecodeError: {e}"))?
    {
        Value::Object(m) => Ok(m),
        other => Err(format!("not an object: {other}")),
    }
}

// Writes `text` to `path`, making its directory first: git keeps no empty directory, so a fresh tree has none until a record is written.
pub fn write(path: &Path, text: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    std::fs::write(path, text).map_err(fail)
}

// Appends `line` to `path`, making its directory first as [`write`] does.
pub fn append(path: &Path, line: &str) -> Result<(), Fail> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(fail)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(fail)?;
    std::io::Write::write_all(&mut f, line.as_bytes()).map_err(fail)
}

// The index's text: JSON, its keys sorted and characters outside ASCII kept as themselves.
pub fn index_text(rows: &Index) -> String {
    dumps(&sorted(&Value::Object(rows.clone())), Some(1), false) + "\n"
}

// Writes the index as [`index_text`] gives it.
pub fn save_index(path: &Path, rows: &Index) -> Result<(), Fail> {
    write(path, &index_text(rows))
}

// The snapshots' text: JSON, as [`index_text`] gives the index. A curly quotation mark is kept as itself so that the house-style check sees the
// words inside it as a quotation; escaped as `\u201c`, it would leave a quoted British spelling looking like ours.
pub fn store_text(store: &Store) -> String {
    dumps(&sorted(&Value::Object(store.clone())), Some(0), false) + "\n"
}

// Writes the snapshots as [`store_text`] gives them.
pub fn save_store(path: &Path, store: &Store) -> Result<(), Fail> {
    write(path, &store_text(store))
}

#[cfg(test)]
mod tests;
