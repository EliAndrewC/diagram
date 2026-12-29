// The one writer of the filter's three lists: `research/not-kept.jsonl`, the kept list and the import check. They have one writer so
// that every line is added the same way: under the sources ledger's lock, so that two agents never interleave half lines, and only
// once its URL has passed the blocked list. The attempts log has a writer of its own, `karo_maps_record::attempts`.

use std::io::Write as _;
use std::path::Path;

use karo_maps_record::consulted::{self, norm};
use karo_text::pyjson::{dumps, py_str, truthy, value_repr};
use serde_json::{json, Map, Value};

use crate::set::work;
use crate::{
    base, lines_keep, os_error, read_text, record_dir, today, Error, Result, ACCESS, KEPT,
    NOT_KEPT, REASONS,
};

// One line of the not-kept list: `raw` is the URL as it was read, and `url` its normalized form.
//
// # Errors
// No reason, or a reason or an access state that [`REASONS`] or [`ACCESS`] lacks (`ValueError`).
pub fn line(url: &str, reasons: &[String], basis: &str, note: &str, access: &str) -> Result<Value> {
    if reasons.is_empty() || reasons.iter().any(|r| !REASONS.contains(&r.as_str())) {
        return Err(Error::new(
            "ValueError",
            format!(
                "{url}: reasons {} - each one of {}, at least one",
                value_repr(&json!(reasons)),
                REASONS.join(", ")
            ),
        ));
    }
    if !access.is_empty() && !ACCESS.contains(&access) {
        return Err(Error::new(
            "ValueError",
            format!(
                "{url}: access {} is not one of {}",
                value_repr(&json!(access)),
                ACCESS.join(", ")
            ),
        ));
    }
    let mut x = Map::new();
    x.insert("url".into(), json!(norm(url)));
    x.insert("raw".into(), json!(url));
    x.insert("reasons".into(), json!(reasons));
    x.insert("note".into(), json!(note));
    x.insert("basis".into(), json!(basis));
    x.insert("date".into(), json!(today()));
    x.insert("feature".into(), json!("312"));
    if !access.is_empty() {
        x.insert("access".into(), json!(access));
    }
    Ok(Value::Object(x))
}

// The URL as it was read, or its normalized form where the line does not have that.
fn url_of(x: &Value) -> Result<String> {
    match x.get("raw").filter(|v| truthy(v)) {
        Some(v) => Ok(py_str(v)),
        None => x
            .get("url")
            .map(py_str)
            .ok_or_else(|| Error::new("KeyError", "'url'")),
    }
}

// PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_never_stored
// Appends to one of the filter's lists, `rel` under the record's base. Where one URL is blocked, none of the lines is written.
//
// # Errors
// A blocked URL, a line with no URL, the attempts log given as `rel`, the lock or the write.
pub fn write(root: &Path, lines: &[Value], rel: &str) -> Result<()> {
    if rel == karo_maps_record::attempts::LOG {
        return Err(Error::new(
            "ValueError",
            "the attempts log is written by `add` (karo-gate record attempts add), its one writer",
        ));
    }
    if lines.is_empty() {
        return Ok(());
    }
    for x in lines {
        consulted::check(&url_of(x)?, "the attempts log", &record_dir(root))?;
    }
    // a list kept in a feature's directory is found where that directory now stands
    let path = karo_gate_core::spec_dir::resolve(&base(root), rel);
    let up = path.parent().unwrap_or(&path);
    crate::mkdir(up)?;
    let _lock = consulted::locked(&consulted::home(root), 30.0)?;
    let text: String = lines.iter().map(|x| dumps(x, None, false) + "\n").collect();
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| os_error(&e, &path))
}

// Adds lines to the not-kept list. A page that was archived though no key cites it also loses its manifest row; its copy stays in
// the archive's history.
//
// # Errors
// As [`write`]; a row that will not read or go.
pub fn not_kept(root: &Path, lines: &[Value]) -> Result<()> {
    write(root, lines, NOT_KEPT)?;
    for x in lines {
        let row = l7r_gate_archive::manifest::row_path(root, &crate::lists::field(x, "raw")?);
        if row.is_file()
            && !l7r_gate_archive::manifest::load_row(&row)?
                .get("keys")
                .is_some_and(truthy)
        {
            crate::remove_file(&row)?;
        }
    }
    Ok(())
}

// Adds pages to the kept list.
//
// # Errors
// As [`write`].
pub fn kept(root: &Path, urls: &[String], basis: &str) -> Result<()> {
    let lines: Vec<Value> = urls
        .iter()
        .map(|u| json!({"url": norm(u), "raw": u, "basis": basis, "date": today(), "feature": "312"}))
        .collect();
    write(root, &lines, KEPT)
}

// A field of a list's line, as text.
//
// # Errors
// The line is no mapping, or lacks the field.
pub fn field(x: &Value, k: &str) -> Result<String> {
    l7r_gate_archive::ops::field(x, k)
}

// A list's lines, of any JSON type; one that does not parse is passed over.
//
// # Errors
// A file that is not UTF-8.
pub fn read(root: &Path, rel: &str) -> Result<Vec<Value>> {
    let rel = karo_gate_core::spec_dir::found(&base(root), rel);
    Ok(karo_maps_record::attempts::read(root, &rel)?)
}

// Moves a page from the kept list to the not-kept list, where it turns out to be a duplicate or to have been kept in error. An
// entry written for it stays; it is `merge` that retires one. The new line is written before the page leaves the kept list, so a
// line that is refused, for its reasons or its URL, leaves the page where it was, never on neither list.
//
// # Errors
// A page not on the kept list (`ValueError`), the lock, the write, the line.
pub fn unkeep(root: &Path, raw: &str, reasons: &[String], basis: &str, note: &str) -> Result<()> {
    let path = karo_gate_core::spec_dir::resolve(&base(root), KEPT);
    let q = dumps(&json!(raw), None, false);
    if !read_text(&path)?.contains(&q) {
        return Err(Error::new(
            "ValueError",
            format!("{raw} is not on the kept list"),
        ));
    }
    write(root, &[line(raw, reasons, basis, note, "")?], NOT_KEPT)?;
    let _lock = consulted::locked(&consulted::home(root), 30.0)?;
    let text = read_text(&path)?;
    let kept: String = lines_keep(&text)
        .into_iter()
        .filter(|s| !s.contains(&q))
        .collect();
    crate::write_text(&path, &kept)
}

// Takes every kept and not-kept line of a work off the lists, and says whether there was one. Both
// lists are read before either is written, so a line that does not read leaves both as they were.
//
// # Errors
// The lock, a line that is not JSON or has no URL, the write.
pub fn drop_verdicts(root: &Path, raw: &str) -> Result<bool> {
    let n = work(&norm(raw));
    let mut hit = false;
    let mut left = Vec::new();
    let _lock = consulted::locked(&consulted::home(root), 30.0)?;
    for rel in [KEPT, NOT_KEPT] {
        let path = karo_gate_core::spec_dir::resolve(&base(root), rel);
        let text = if path.is_file() {
            read_text(&path)?
        } else {
            String::new()
        };
        let all = lines_keep(&text);
        let mut keep = String::new();
        for s in &all {
            if crate::strip(s).is_empty() || work(&field(&crate::loads(s)?, "url")?) != n {
                keep.push_str(s);
            } else {
                hit = true;
            }
        }
        left.push((path, keep));
    }
    for (path, keep) in &left {
        crate::write_text(path, keep)?;
    }
    Ok(hit)
}

// The normalized URLs of a list's lines.
//
// # Errors
// A line with no URL.
pub fn urls_of(lines: &[Value]) -> Result<std::collections::HashSet<String>> {
    lines.iter().map(|x| field(x, "url")).collect()
}

// A field of a line that may not be a mapping.
//
// # Errors
// The line is no mapping (`AttributeError`).
pub fn get<'v>(x: &'v Value, k: &str) -> Result<Option<&'v Value>> {
    match x {
        Value::Object(m) => Ok(m.get(k)),
        other => Err(Error::new(
            "AttributeError",
            format!(
                "'{}' object has no attribute 'get'",
                karo_maps_record::blocked::type_name(other)
            ),
        )),
    }
}

#[cfg(test)]
mod tests;
