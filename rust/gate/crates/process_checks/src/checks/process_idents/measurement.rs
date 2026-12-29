// `measurement_recorded` (`docs/process/process-format.md`): a new-layout ident's value says whether a measurement stands behind it,
// and agrees with what its code and its history say. Refused:
// - a `measurement` of null while the comment above the value's `at` item, or a `history.md` bullet naming the value in backticks,
//   says it was measured: the measurement is to be recorded as a line of `measurements.jsonl` and named;
// - a `measurement` that names no line of `measurements.jsonl` holding a date and a command.
//
// Without it, a reader of `ident.json` alone takes the null to mean that a value was never measured, when it was. Where the code or
// the history cannot be read (no file, no item, an `at` with no item), the value is judged on what can be. The check reads only the
// word "measured", so a measurement told in other words passes; the `process-format` agent reports what it missed.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::format::rule;
use super::place;

// "measured", not "never measured", "not measured" or "unmeasured".
static MEASURED: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"(?i)(?<!not )(?<!never )\bmeasured\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// Each value of a new-layout ident's `ident.json` (`v`), its directory `dir`, that `moved` takes by the file it stands in, judged under `root`.
pub(super) fn check(
    root: &Path,
    ident: &str,
    dir: &Path,
    v: &Value,
    moved: &dyn Fn(&str) -> bool,
    problems: &mut Vec<String>,
) {
    let file = |value: &Value| {
        let at = value["at"].as_str().unwrap_or_default();
        at.split(':').next().is_some_and(moved)
    };
    let values = v["values"].as_array().into_iter().flatten().enumerate();
    let mut values = values.filter(|(_, value)| file(value)).peekable();
    if values.peek().is_none() {
        return;
    }
    let history = super::history::text(dir);
    let lines = std::fs::read_to_string(dir.join("measurements.jsonl")).unwrap_or_default();
    for (n, value) in values {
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

// The comment lines above the item `at` names (`<file>:<item>[#<n>]`), its attributes passed over; None where the file or item
// cannot be read.
fn comment(root: &Path, at: &str) -> Option<String> {
    let (file, item) = at.split_once(':')?;
    let item = item.split('#').next().unwrap_or(item);
    let text = std::fs::read_to_string(root.join(file)).ok()?;
    let decl = karo_text::regex::build(&format!(
        r"\b(?:const|static|fn|let)\s+{}\b|^\s*(?:export\s+)?{}\s*[:?+]?=",
        fancy_regex::escape(item),
        fancy_regex::escape(item)
    ))
    .ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let found = lines
        .iter()
        .position(|l| l.contains(item) && decl.is_match(l).unwrap_or(false))?;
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

// history.md's bullets, each joined with its continuation lines.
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
