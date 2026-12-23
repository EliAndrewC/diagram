// The round arbiter's rulings a plan review's blocks cite, each one's ruling, why, what and tooling fix: the bundle's `rulings.md`.
//
// A plan block decides under a ruling it names (`ask:449-engine-order`), and the reviewer reads the bundle and nothing in the repository,
// so without the ruling's own record the block could not be reviewed. Each cited ruling's record - when it was ruled, its ruling, why, what
// and tooling fix, verbatim - rides in it.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{Map, Value};

use super::super::sections::re;

// The fields a ruling's record carries into the bundle, in this order: when it was ruled, the ruling, its why, its what and its tooling
// fix. The question asked and the rest stay in the log: `asked` alone can take over a third of a record's bytes. The tooling fix rides
// because a block that makes a tool a ruling ordered decides under that field, and a reviewer without it would rule the tool unordered. The
// `fix` field, the tooling fix's state (`open`), stays in the log.
const FIELDS: [&str; 5] = ["utc", "ruling", "why", "what", "tooling_fix"];

// A ruling's key as the plans cite it - `ask:` and its name (`ask:449-engine-order`, `ask:set-down-449-efficiency-round-2`), a trailing
// `'s` or punctuation left out - or a sibling cited in short form after one, as `-room-layout` and `-room-scope` after
// `ask:449-T182-room-sizes`. The short form is a backticked `-name` that replaces as many of the last full key's trailing segments as it
// has. Read as full keys alone, the siblings' rulings would be missing from the bundle, and a review could block on what one of them
// settled.
static ASK_OR_SIBLING: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?<![\w:-])(ask:[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?)|`-([A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)`",
    )
});

// The sibling a short form names: the last full key with its trailing segments, as many as the short form has, replaced by it; none
// when the short form has as many segments as the key's name or more.
fn sibling(full: &str, short: &str) -> Option<String> {
    let n = short.split('-').count();
    let parts: Vec<&str> = full.split('-').collect();
    (parts.len() > n).then(|| format!("{}-{short}", parts[..parts.len() - n].join("-")))
}

// Each `ask:` key the blocks cite, in their order, each once - a sibling in short form written out whole.
pub(super) fn cited(bodies: &[&str]) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for body in bodies {
        let mut last: Option<String> = None;
        for c in ASK_OR_SIBLING.captures_iter(body).map_while(Result::ok) {
            let key = if let Some(full) = c.get(1) {
                last = Some(full.as_str().to_owned());
                full.as_str().to_owned()
            } else if let Some(k) = last
                .as_deref()
                .zip(c.get(2))
                .and_then(|(f, short)| sibling(f, short.as_str()))
            {
                k
            } else {
                continue;
            };
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    }
    keys
}

// Every record of a ruling log, the lines that are not JSON objects left out.
fn records(path: &Path) -> Vec<Map<String, Value>> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Map<String, Value>>(l).ok())
        .collect()
}

// One record as Markdown: each of [`FIELDS`] it holds, verbatim - a string as written, anything else as its JSON, an empty one left out.
fn shown(m: &Map<String, Value>, file: &str) -> String {
    let fields: String = FIELDS
        .iter()
        .filter_map(|n| {
            let v = m.get(*n)?;
            let text = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
            (!text.is_empty()).then(|| format!("- **{n}**: {text}\n"))
        })
        .collect();
    format!("Recorded in `{file}`:\n\n{fields}")
}

// `rulings.md`: for each `ask:` key the blocks cite, every record of it - from the reviewed feature's own `arbiter.jsonl`, else from
// whichever other feature's log holds it - or a line saying no log does, so the reviewer can tell "not recorded" from "not cited".
pub(super) fn rulings(spec_dir: &Path, bodies: &[&str]) -> String {
    let keys = cited(bodies);
    let head = "# The round arbiter's rulings the blocks cite, their ruling, why, what and tooling fix from `arbiter.jsonl`, verbatim\n\n";
    if keys.is_empty() {
        return format!("{head}(none - the blocks cite no `ask:` ruling)\n");
    }
    // The tree the feature stands in, in either specs layout.
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    let name = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
    let own = spec_dir.join("arbiter.jsonl");
    let mut logs: Vec<(String, Vec<Map<String, Value>>)> = vec![(name(&own), records(&own))];
    let hits = |logs: &[(String, Vec<Map<String, Value>>)],
                key: &str|
     -> Option<(String, Vec<Map<String, Value>>)> {
        logs.iter().find_map(|(n, rows)| {
            let got: Vec<Map<String, Value>> = rows
                .iter()
                .filter(|r| r.get("trigger").and_then(Value::as_str) == Some(key))
                .cloned()
                .collect();
            (!got.is_empty()).then(|| (n.clone(), got))
        })
    };
    // The other features' logs, large together, are read only when the feature's own holds no record of a cited key.
    if keys.iter().any(|k| hits(&logs, k).is_none()) {
        let mut others: Vec<_> = l7r_records::features::feature_dirs(&root.join("specs"))
            .into_iter()
            .map(|d| d.join("arbiter.jsonl"))
            .filter(|p| *p != own && p.is_file())
            .collect();
        others.sort();
        logs.extend(others.iter().map(|p| (name(p), records(p))));
    }
    let mut out = head.to_owned();
    for key in &keys {
        let _ = write!(out, "## {key}\n\n");
        match hits(&logs, key) {
            Some((file, rows)) => {
                for row in &rows {
                    out.push_str(&shown(row, &file));
                    out.push('\n');
                }
            }
            None => {
                let _ = write!(
                    out,
                    "(no record - no feature's `arbiter.jsonl` holds a ruling whose trigger is `{key}`)\n\n"
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
