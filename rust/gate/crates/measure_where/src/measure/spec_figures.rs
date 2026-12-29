// What the commands `measure spec <feature> <name>` share, the tools' own and a project's: where a past feature's file stands, and how the
// figures are written beside the command that takes them again. The recorded figures came from Python scripts, so the form is Python's.

use std::path::Path;

use serde_json::{Map, Value};

use super::events::{read_text, Raised};

// The file `file` of the past feature whose directory is named `name`, wherever it stands in the tree at `root`; the plain
// `specs/open/features/<name>/` path where it stands nowhere.
#[must_use]
pub fn feature_file(root: &Path, name: &str, file: &str) -> std::path::PathBuf {
    karo_records::features::spec_dir::file(root, name, file)
}

// What one measurement printed and the exit it chose, or the error it stopped on.
pub type Ran = Result<i32, Raised>;

// The command a measurement writes beside its own figures under `--record`, so that they can be taken again.
#[must_use]
pub fn command(feature: &str, name: &str, args: &str) -> String {
    format!("scripts/gates/karo-gate.sh measure spec {feature} {name}{args}")
}

// `entries` set in the figures file at `path`, which is made where there is none: indented by one and its keys sorted, so a second
// run's diff shows only the entries that changed.
//
// # Errors
// The file cannot be read or written, or holds no JSON object.
pub fn record(path: &Path, entries: Vec<(&str, Value)>) -> Result<(), Raised> {
    let mut rec = if path.exists() {
        let text = read_text(path)?;
        match serde_json::from_str::<Value>(&text).map_err(|e| format!("JSONDecodeError: {e}"))? {
            Value::Object(map) => map,
            _ => return Err("TypeError: the figures file holds no object".to_owned()),
        }
    } else {
        Map::new()
    };
    for (key, entry) in entries {
        rec.insert(key.to_owned(), entry);
    }
    let text = karo_text::pyjson::dumps(
        &karo_text::pyjson::sorted(&Value::Object(rec)),
        Some(1),
        true,
    );
    std::fs::write(path, text + "\n").map_err(|e| format!("OSError: {}: {e}", path.display()))
}

#[cfg(test)]
mod tests;
