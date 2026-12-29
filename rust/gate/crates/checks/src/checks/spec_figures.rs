// spec-lint's check 5: a measured figure is derived, not typed. A figure with a unit carries `m:<key>` in its paragraph, the key is in
// the feature's `measurements.json`, and the recorded value appears in that paragraph as a number. It reads the spec's operative
// sections, those of the parts in its `spec/` folder too, its Review history and all of `research.md`, because stale figures have stood
// in each.
//
// What passes without a key: a figure in a backtick span, which is named and not asserted; a one-shot observation that gives its date
// and method, since no command can produce it again; and, in the Review history, a round's own run. In `measurements.json`, only a
// timing, a percentage or a ratio may say `varies`, and it must name its sample.
//
// What counts as a figure is the one pattern [`FIGURE`]. Checks 1 and 5 and the spec reviewer's precondition all read it, so that they
// cannot drift apart. The check spares no spec for its age, because the case that prompted the rule was an old one.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_records::features::archive::spec_parts;
use serde_json::Value;

use super::spec_lint::defining_lines;
use super::{blank_matches, clauses, mask_spans, py_repr};
pub(super) use super::{figure_source, FIGURE};

const TIMING_UNITS: [&str; 6] = ["ms", "s", "min", "h", "%", "x"];
const OPERATIVE: [&str; 4] = [
    "summary",
    "functional requirements",
    "success criteria",
    "decisions recorded",
];
// The shapes of check 5's own messages, so that the lint's self-test and the tests of checks 1 to 4 can set them aside by what they
// say.
const CHECK5_MARKS: [&str; 6] = [
    "carries no `m:<key>`",
    "is not in measurements.json",
    "which this paragraph does not state",
    "(FR-011b)",
    "(FR-011e)",
    "not valid JSON",
];

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static KEY: LazyLock<Regex> = LazyLock::new(|| re(r"\bm:([a-z0-9][a-z0-9-]*)"));
static TOKEN: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w\p{N}.])\d[\d,]*(?:\.\d+)?"));
static ROUND_LABEL: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:round \d+|this round)'s own run\b"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^(#{2,})\s+(.*?)\s*$"));
static BLOCK_BREAK: LazyLock<Regex> = LazyLock::new(|| re(r"\n\s*\n"));
static HEAD_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{1,6}\s.*$"));

pub(super) fn is_check5(message: &str) -> bool {
    CHECK5_MARKS.iter().any(|m| message.contains(m))
}

// Every number a recorded value holds: the value itself, or each number nested in a table of them.
fn recorded_numbers(value: &Value) -> Vec<f64> {
    match value {
        Value::Number(n) => n.as_f64().into_iter().collect(),
        Value::String(s) => s.replace(',', "").trim().parse().into_iter().collect(),
        Value::Object(map) => map.values().flat_map(recorded_numbers).collect(),
        Value::Array(rows) => rows.iter().flat_map(recorded_numbers).collect(),
        _ => Vec::new(),
    }
}

// Whether some number in the paragraph equals a recorded value, exactly or once that value is rounded to the places the paragraph
// writes.
fn appears(value: &Value, paragraph: &str) -> bool {
    let numbers = recorded_numbers(value);
    TOKEN.find_iter(paragraph).map_while(Result::ok).any(|raw| {
        let token = raw.as_str().replace(',', "");
        let places = token.split_once('.').map_or(0, |(_, d)| d.len());
        let wanted: f64 = token.parse().unwrap_or(f64::NAN);
        numbers
            .iter()
            .any(|n| format!("{n:.places$}").parse() == Ok(wanted))
    })
}

// (file, first line, paragraph, section kind) of every paragraph this check reads.
fn paragraphs_in_scope(spec_dir: &Path) -> Vec<(PathBuf, usize, String, &'static str)> {
    let mut out = Vec::new();
    let mut files: Vec<(PathBuf, bool)> = spec_parts::files(spec_dir)
        .into_iter()
        .map(|f| (f, false))
        .collect();
    files.push((spec_dir.join("research.md"), true));
    for (at, (path, whole_file)) in files.into_iter().enumerate() {
        let Some(text) = karo_base::held::read(&path) else {
            continue;
        };
        // a part's own headings need not name an operative section, so what defines a requirement in it is read as one
        let defining = if at > 0 && !whole_file {
            defining_lines(&text)
        } else {
            Vec::new()
        };
        let mut blocks: Vec<&str> = Vec::new();
        let mut at = 0;
        for gap in BLOCK_BREAK.find_iter(&text).map_while(Result::ok) {
            blocks.extend([&text[at..gap.start()], gap.as_str()]);
            at = gap.end();
        }
        blocks.push(&text[at..]);
        let (mut line, mut top, mut sub) = (1, String::new(), String::new());
        for block in blocks {
            if let Ok(Some(head)) = HEADING.captures(block) {
                let title = head[2].to_lowercase();
                if head[1].len() <= 2 {
                    top = title;
                    sub.clear();
                } else {
                    sub = title;
                }
            }
            let mut kind = section_kind(whole_file, &top, &sub);
            if kind.is_empty() && defining.iter().any(|lines| lines.contains(&line)) {
                kind = "operative";
            }
            if !kind.is_empty() && !block.trim().is_empty() {
                out.push((path.clone(), line, block.to_owned(), kind));
            }
            line += block.matches('\n').count();
        }
    }
    out
}

fn section_kind(whole_file: bool, top: &str, sub: &str) -> &'static str {
    let operative = |name: &str| OPERATIVE.iter().any(|o| name.starts_with(o));
    if whole_file {
        "research"
    } else if top.starts_with("review history") {
        "review"
    } else if operative(top) || operative(sub) || (top == "requirements" && sub.is_empty()) {
        "operative"
    } else {
        ""
    }
}

fn check_paragraphs(spec_dir: &Path, recorded: &Value) -> Vec<String> {
    let mut bad = Vec::new();
    for (path, line, para, kind) in paragraphs_in_scope(spec_dir) {
        let path = path.display();
        let visible = blank_matches(&HEAD_LINE, &mask_spans(&para));
        let Some(first) = unlabeled_figure(&visible, kind == "review") else {
            continue;
        };
        let keys: Vec<String> = KEY
            .captures_iter(&para)
            .map_while(Result::ok)
            .map(|c| key_of(&c))
            .collect();
        if keys.is_empty() {
            let round = if kind == "review" {
                " or as a round's own run"
            } else {
                ""
            };
            bad.push(format!("{path}:{line}: the figure {} carries no `m:<key>` - record it with the harness that measured it, or label it as a one-shot observation, `observed <YYYY-MM-DD>, method: <how it was measured>` in the same sentence or clause, e.g. `(observed 2026-11-27, method: a stopwatch)`{round}", py_repr(&Value::from(first.trim()))));
            continue;
        }
        for key in keys {
            match recorded.get(&key) {
                None => bad.push(format!(
                    "{path}:{line}: `m:{key}` is not in measurements.json"
                )),
                Some(entry) => {
                    let value = entry.get("value").unwrap_or(&Value::Null);
                    if !appears(value, &visible) {
                        bad.push(format!("{path}:{line}: `m:{key}` records {}, which this paragraph does not state", py_repr(value)));
                    }
                }
            }
        }
    }
    bad
}

// The first figure of a paragraph whose own sentence or clause carries no label: a one-shot observation's `observed <date>, method:
// <how>`, or in the Review history a round's own run. A label covers its own clause alone, because a whole list is one paragraph and
// one item's label says nothing of another item's figure.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.figure_keyed
fn unlabeled_figure(visible: &str, review: bool) -> Option<&str> {
    clauses(visible).into_iter().find_map(|(clause, one_shot)| {
        let figure = FIGURE.find(clause).ok().flatten()?;
        let round = review && ROUND_LABEL.is_match(clause).unwrap_or(false);
        (!one_shot && !round).then(|| figure.as_str())
    })
}

fn key_of(c: &Captures<'_>) -> String {
    c[1].to_owned()
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null | Value::Bool(false)) => false,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(o)) => !o.is_empty(),
        Some(Value::Bool(true)) => true,
    }
}

// The faults of the measurements file itself: `varies` on an entry whose unit counts things, which would repeat exactly, and an entry
// that varies but names no sample.
fn check_entries(spec_dir: &Path, recorded: &Value) -> Vec<String> {
    let where_ = spec_dir.join("measurements.json");
    let where_ = where_.display();
    let mut rows: Vec<(&String, &Value)> = recorded.as_object().into_iter().flatten().collect();
    rows.sort_by_key(|(k, _)| *k);
    let mut bad = Vec::new();
    for (key, entry) in rows.into_iter().filter(|(_, e)| truthy(e.get("varies"))) {
        let unit = entry.get("unit").unwrap_or(&Value::Null);
        if !TIMING_UNITS.iter().any(|u| unit == *u) {
            bad.push(format!("{where_}: `{key}` carries `varies` but its unit {} counts things - a count repeats exactly or the thing counted changed (FR-011b)", py_repr(unit)));
        }
        if !truthy(entry.get("quantity")) {
            bad.push(format!("{where_}: `{key}` is a timing with no `quantity` naming the sample it measured (FR-011e)"));
        }
    }
    bad
}

// PROCESS: SPEC_LINTED_BEFORE_REVIEW.figure_keyed
pub(super) fn check_measured_figures(spec_dir: &Path) -> Vec<String> {
    let path = spec_dir.join("measurements.json");
    let recorded = match karo_base::held::read(&path) {
        None => Value::Object(serde_json::Map::new()),
        Some(text) => match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(e) => return vec![format!("{}: not valid JSON ({e})", path.display())],
        },
    };
    let mut bad = check_paragraphs(spec_dir, &recorded);
    bad.extend(check_entries(spec_dir, &recorded));
    bad
}

#[cfg(test)]
mod tests;
