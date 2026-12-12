//! `measurement_recorded` (483 T48; `docs/process/process-format.md`): a new-layout ident's value says whether a measurement stands
//! behind it, and agrees with what its code and its history cite. Its `measurement` is null while the comment above its `at`
//! item, or a `history.md` bullet naming it in backticks, says it was measured: refused, the measurement to be recorded as a
//! line of `measurements.jsonl` and named. A measurement that is not null names a line of `measurements.jsonl` holding a date
//! and a command: refused otherwise.
//!
//! WHY: in the pilot's third quiz (2026-12-12) `TEXTS_CAP`'s `"measurement": null`, beside the code's sizing comment ("60 texts,
//! 728 KB ... measured 2026-11-27"), made the reader without history.md answer "neither researched nor measured", confidently
//! wrong. Where the code or history cannot be read (no file, no item, an `at` with no item) the value is judged on what can be.
//! Its limit: "measured" is read as a word, so a measurement cited in other words (a `du` named with no "measured") passes; the
//! `process-format` agent reports what the check missed.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::format::rule;
use super::place;

/// "measured", not "never measured", "not measured" or "unmeasured".
static MEASURED: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"(?i)(?<!not )(?<!never )\bmeasured\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

/// Each value of a new-layout ident's `ident.json` (`v`), its directory `dir`, judged under `root`.
pub(super) fn check(root: &Path, ident: &str, dir: &Path, v: &Value, problems: &mut Vec<String>) {
    let history = std::fs::read_to_string(dir.join("history.md")).unwrap_or_default();
    let lines = std::fs::read_to_string(dir.join("measurements.jsonl")).unwrap_or_default();
    for (n, value) in v["values"].as_array().into_iter().flatten().enumerate() {
        let Some(name) = value["name"].as_str() else {
            continue;
        };
        let at = format!("{}ident.json: value {} ({name})", place(ident), n + 1);
        match &value["measurement"] {
            Value::Null => {
                let code = value["at"].as_str().and_then(|a| comment(root, a));
                let says = if code
                    .as_deref()
                    .is_some_and(|c| MEASURED.is_match(c).unwrap_or(false))
                {
                    value["at"]
                        .as_str()
                        .and_then(|a| a.split_once(':'))
                        .map(|(file, item)| {
                            format!(
                                "{file}'s comment at {}",
                                item.split('#').next().unwrap_or(item)
                            )
                        })
                } else if bullets(&history).iter().any(|b| {
                    b.contains(&format!("`{name}`")) && MEASURED.is_match(b).unwrap_or(false)
                }) {
                    Some(format!("history.md's bullet naming `{name}`"))
                } else {
                    None
                };
                if let Some(says) = says {
                    problems.push(format!("{at} has measurement null, but {says} says it was measured - record that measurement as a line of measurements.jsonl ({{\"date\": \"YYYY-MM-DD\", \"command\": \"<what was run>\", ...}}) and set measurement to its line number, from 1 {}", rule("measurement_recorded")));
                }
            }
            m => {
                let row = m
                    .as_u64()
                    .filter(|k| *k > 0)
                    .and_then(|k| lines.lines().nth(usize::try_from(k - 1).ok()?));
                let held = row
                    .and_then(|r| serde_json::from_str::<Value>(r).ok())
                    .is_some_and(|r| r["date"].is_string() && r["command"].is_string());
                if !held {
                    problems.push(format!("{at} has measurement {m}, which names no line of measurements.jsonl holding a date and a command - its line number there, from 1, or null where none was taken {}", rule("measurement_recorded")));
                }
            }
        }
    }
}

/// The comment lines above the item `at` names (`<file>:<item>[#<n>]`), its attributes passed over; None where the file or item
/// cannot be read.
fn comment(root: &Path, at: &str) -> Option<String> {
    let (file, item) = at.split_once(':')?;
    let item = item.split('#').next().unwrap_or(item);
    let text = std::fs::read_to_string(root.join(file)).ok()?;
    let decl = l7r_shared::regex::build(&format!(
        r"\b(?:const|static|fn|let)\s+{}\b|^\s*(?:export\s+)?{}\s*[:?+]?=",
        fancy_regex::escape(item),
        fancy_regex::escape(item)
    ))
    .ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let found = lines
        .iter()
        .position(|l| decl.is_match(l).unwrap_or(false))?;
    let above = lines[..found]
        .iter()
        .rev()
        .map(|l| l.trim_start())
        .take_while(|l| l.starts_with("//") || l.starts_with('#'));
    Some(
        above
            .filter(|l| !l.starts_with("#["))
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

/// history.md's bullets, each joined with its continuation lines.
fn bullets(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("- ") || out.is_empty() {
            out.push(line.to_owned());
        } else if let Some(last) = out.last_mut() {
            last.push(' ');
            last.push_str(line.trim());
        }
    }
    out
}
