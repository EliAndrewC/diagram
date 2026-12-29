// A triage's reply: refused where a line of it cannot be read, else recorded on the index's rows.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use crate::re;
use crate::record::repo::Fail;
use crate::reply::bare;
use crate::rows::Index;

static TOUCHES: LazyLock<Regex> = LazyLock::new(|| re(r"\ATOUCHES\s+(\S.*?)\s+-\s+(.*)\z"));
// The form of a triage reply's line, as a refusal names it (the agent file's `## Your reply`).
const FORM: &str = "`TOUCHES <key> - <which block, a few words>` (plain text: no bullet, no bold, an ASCII ` - `), or the one line `NONE`";

// The key and the reason of a TOUCHES line, `None` for a line not in the form. A claim's heading may itself hold ` - `, so the key is
// the longest one of `units` that ends at a ` - `; where none is, the text before the first, which the refusal then names.
fn touches(line: &str, units: &Map<String, Value>) -> Option<(String, String)> {
    let m = TOUCHES.captures(line).ok().flatten()?;
    let said = m[0]["TOUCHES".len()..].trim_start();
    let held = said
        .match_indices(" - ")
        .map(|(i, dash)| {
            let key = said[..i].trim_end().trim_matches('`');
            (key, said[i + dash.len()..].trim_start())
        })
        .filter(|(key, _)| units.contains_key(*key))
        .last();
    let (key, why) = held.unwrap_or_else(|| {
        let first = m.get(1).map_or("", |x| x.as_str());
        (first.trim_matches('`'), m.get(2).map_or("", |x| x.as_str()))
    });
    Some((key.to_owned(), why.to_owned()))
}

// Why a triage reply is refused, or `None` for a reply every line of which reads. It FAILS CLOSED: a line not blank, not `NONE` and not
// in the form, a key not of this triage, or `NONE` beside a TOUCHES line refuses the whole reply, each line named with the form, before
// anything is recorded. Passed over instead, a `- TOUCHES` bullet, `**TOUCHES**` or a non-ASCII dash would clear the very claim it
// names as triaged, its re-check skipped for good and no one told.
#[must_use]
pub fn refused(reply: &str, units: &Map<String, Value>) -> Option<String> {
    let mut bad: Vec<String> = Vec::new();
    let (mut none, mut named) = (false, false);
    for (i, raw) in reply.split('\n').enumerate() {
        let line = karo_text::py_text::strip(raw);
        if line.is_empty() {
            continue;
        }
        if line == "NONE" {
            none = true;
            continue;
        }
        match touches(bare(raw), units) {
            None => bad.push(format!("line {}: `{line}` is not in the form", i + 1)),
            Some((key, _)) if !units.contains_key(&key) => bad.push(format!(
                "line {}: `{key}` is not a claim of this triage",
                i + 1
            )),
            Some(_) => named = true,
        }
    }
    if none && named {
        bad.push("`NONE` stands beside TOUCHES lines: say one or the other".to_owned());
    }
    (!bad.is_empty()).then(|| {
        format!(
            "claims-triaged: refused, nothing recorded - each line of the reply is {FORM} (451 T195):\n  {}\nput each line in the form and run it again",
            bad.join("\n  ")
        )
    })
}

// Records on a cleared row the build of the gate that cleared it, only where that build held uncommitted code, so that the tracked index
// moves only then. Every clear does so, the page-move clear too: a row left with the build of an earlier answer would hide that such a
// build cleared it, or say so of one that a clean build cleared.
pub fn stamp_build(row: &mut Map<String, Value>) {
    match karo_gate_core::build::current().filter(|b| !karo_gate_core::build::dirty(b).is_empty()) {
        Some(b) => row.insert("build".into(), b),
        None => row.shift_remove("build"),
    };
}

// The index with a triage reply applied: a named or forced claim owed a check, every other one cleared at what it cites as that stands:
// `fields` are the fingerprints of a claim of its kind.
pub fn record_triage(
    index: &Index,
    units: &Map<String, Value>,
    reply: &str,
    today: &str,
    forced: &[String],
    fields: &[&str],
) -> (Index, Vec<String>) {
    let mut touched: BTreeMap<String, String> = BTreeMap::new();
    for raw in reply.split('\n') {
        if let Some((key, why)) = touches(bare(raw), units) {
            touched.insert(key, why);
        }
    }
    // a key not of this triage is refused before this, by `refused`
    let mut msgs: Vec<String> = Vec::new();
    for k in forced {
        if units.contains_key(k) && !touched.contains_key(k) {
            touched.insert(
                k.clone(),
                "a removed block the history no longer shows".to_owned(),
            );
        }
    }
    let mut out = index.clone();
    let by_key: BTreeMap<&String, &Value> = units.iter().collect();
    for (key, fp) in by_key {
        let mut row = out
            .get(key)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Some(why) = touched.get(key) {
            row.insert("triage".into(), json!("touched"));
            msgs.push(format!("touched: {key} - {why}"));
        } else {
            row.insert("triaged".into(), json!(today));
            for &f in fields {
                if let Some(v) = fp.get(f) {
                    row.insert(f.into(), v.clone());
                }
            }
            stamp(&mut row, fp.get("reads").and_then(Value::as_str));
            row.shift_remove("triage");
            stamp_build(&mut row);
        }
        out.insert(key.clone(), Value::Object(row));
    }
    (out, msgs)
}

// The form a DRIFTED note names its fix in (`docs/process/feature-work/part-2.md`): the claim restated where the behavior is fine, the
// code only for a wrong outcome.
pub const FIX_FORM: &str = "`fix: claim` or `fix: code`, then `effect: <what a reader of the map would see differently, the finding contradicted, the check or tool that answers wrongly, or none>`, before the `[§...]`";

// The reply `make <cmd>` is given, a transcript's last reply; with no text, the refusal said and "" returned.
pub fn read_reply(
    root: &Path,
    path: &str,
    cmd: &str,
    nothing: &str,
    warned: &mut String,
) -> Result<String, Fail> {
    let reply = crate::record::reply::reply_of(root, path)?;
    if karo_text::py_text::strip(&reply).is_empty() {
        let _ = writeln!(
            warned,
            "{cmd}: refused - no reply text in {path}; {nothing}"
        );
    }
    Ok(reply)
}

// A row's `reads` set to a unit's (`Some`, its code recorded with it), dropped where the unit reads none; left as it is where the code was
// not (`None`).
pub fn stamp(row: &mut serde_json::Map<String, serde_json::Value>, reads: Option<&str>) {
    match reads {
        Some("") => {
            row.shift_remove("reads");
        }
        Some(r) => {
            row.insert("reads".into(), serde_json::json!(r));
        }
        None => {}
    }
}

// This module's patterns, for a command's start to compile side by side.
pub static WARM: [&LazyLock<Regex>; 1] = [&TOUCHES];

#[cfg(test)]
mod tests;
