//! `check process-idents --view`, `make guards` (feature 481 T17; spec FR-006, SC-005; plan D20): what is enforced, printed from
//! the citations and each `ident.json` on every run, and written to no file, so there is no copy to drift.
//!
//! For each file under `CITED` that cites an ident (`cite.rs`, the checker's own reader, its roots and rules), a line with the file
//! and its idents in the order it first names them, and under each ident what its `ident.json` gives - `label`, `values`,
//! `triggers`, `enforcement`, `self_assessment` and `retired`, those it holds, a line each. A `GUESS` or `NONE` citation names no
//! decision and is left out. Every citing file is printed, not the guards alone: a list of which files are guards would be a copy
//! to drift. An ident with no directory, or an `ident.json` that does not parse, is said where it stands; refusing it is the check's.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::{cite, place, DIR};

/// What `ident.json` gives, in the order the view prints it (plan D20).
const SHOWN: [&str; 6] = [
    "label",
    "values",
    "triggers",
    "enforcement",
    "self_assessment",
    "retired",
];

/// One ident's lines under its name, read from its `ident.json` now.
fn ident(root: &Path, name: &str) -> String {
    let path = root.join(DIR).join(name).join("ident.json");
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return format!(
            "    no directory {} - check process-idents refuses the citation\n",
            place(name)
        );
    };
    let v = match serde_json::from_str::<Value>(&raw) {
        Err(e) => return format!("    its ident.json does not parse: {e}\n"),
        Ok(v) if !v.is_object() => return "    its ident.json is not a JSON object\n".to_owned(),
        Ok(v) => v,
    };
    let mut out = String::new();
    for key in SHOWN {
        match v.get(key) {
            None => {}
            Some(Value::String(s)) => {
                let _ = writeln!(out, "    {key}: {s}");
            }
            Some(other) => {
                let _ = writeln!(out, "    {key}: {other}");
            }
        }
    }
    out
}

/// The view of the tree at `root`.
#[must_use]
pub(super) fn print(root: &Path) -> String {
    let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in cite::read(root) {
        let names = files.entry(c.path).or_default();
        for name in c.names {
            if name != "GUESS" && name != "NONE" && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    files.retain(|_, names| !names.is_empty());
    let mut out = String::new();
    let mut idents = BTreeSet::new();
    for (path, names) in &files {
        let _ = writeln!(out, "{path}: {}", names.join(", "));
        for name in names {
            idents.insert(name.as_str());
            let _ = write!(out, "  {name}\n{}", ident(root, name));
        }
    }
    let _ = writeln!(
        out,
        "check-process-idents: {} file(s) cite {} ident(s), read now from their PROCESS: citations and {DIR}/<IDENT>/ident.json; nothing written",
        files.len(),
        idents.len()
    );
    out
}
