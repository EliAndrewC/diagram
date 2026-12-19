// The checked rule `tested_behaviors_stated` (feature 483 T44's test-derived check; made a checked rule by 485 T131, the GM
// 2026-12-16 as 485 tasks.md T131 records it: the process-format bundle's tests section was 62% of a bundle, 107 KB of 173 KB
// for GUARD_MESSAGE_TERSE, for this one judged rule): each test of the code citing a new-layout ident names a rule of its card,
// as `<IDENT>.<rule>` - a Rust `#[test]` in its doc comment or a body comment, a guard suite's case in a `#` comment of its
// numbered section - or the ident's `ident.json` lists it `untested_by_design` (`{"tests": "<file>" or "<file>::<test>",
// "why": ...}`), or the baseline counts it. Else `check process-idents` refuses the test's file, naming each unstated test.
//
// THE BASELINE (`docs/settings/tested-behaviors-baseline.jsonl`): a row `{"ident", "file", "unstated": <n>}` for each file of
// tests standing unstated when the rule was made checked; it only shrinks - a file past its row is refused, and a row above what
// is found is refused until lowered or taken out.
//
// The tests are found from the code files citing the ident as the tree stands (`refs.rs`'s `Scan::code`: its citations and its
// rules' files under `rust/` or `scripts/`), never from the stored `refs.json`, which a builder's tree holds as its base had it
// until the hand-in writes it again (489 T85: 489 T60's 13 unstated tests passed `make builder-checks` on it), by `l7r_gate_core::test_files` (485 T169, shared with a conversion's queue entry): a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/` directory, its parent's `tests/<stem>.rs`,
// and for a guard's file (the guard crate's or a shared crate's `src/guards/<guard>`) its suite `tests/hooks/test-<guard>.sh`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::{comment_form, test_files};
use serde_json::Value;

use super::format::rule;
use super::place;

// The baseline of the tests standing unstated when the rule was made checked (485 T131).
pub(super) const BASELINE: &str = "docs/settings/tested-behaviors-baseline.jsonl";
// The ident.json key listing tests untested by design.
const DESIGN: &str = "untested_by_design";

// A suite's case line: an optional environment, its check function, the quoted label and the outcome it expects.
static CASE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(
        r#"^\s*(?:[A-Z_][A-Z0-9_]*=\S+\s+)*([a-z_]+)\s+"((?:[^"\\]|\\.)*)"\s+(ok|blocked|yes|no|pass|passes|refused)\b"#,
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// A suite's numbered section heading.
static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r#"^\s*echo\s+"(\d+\.\s[^"]*)""#).unwrap_or_else(|e| unreachable!("{e}"))
});

// One test of the code citing an ident: its file, its name (a suite case's label) and the words a citation of a rule is read
// from - a Rust test's doc and body comments, a suite case's section heading and that section's comments.
pub(super) struct Listed {
    pub file: String,
    pub name: String,
    pub text: String,
}

// Each `#[test]` of a Rust file's `text`: its name and its doc and body comments.
fn rust_tests(rel: &str, text: &str, out: &mut Vec<Listed>) {
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        if line.trim() != "#[test]" {
            continue;
        }
        // its doc: the comment run above it in any form (477 T576)
        let mut said: Vec<&str> = comment_form::item_doc(&lines, at)
            .into_iter()
            .map(str::trim)
            .collect();
        let Some((head, sig)) = lines
            .iter()
            .enumerate()
            .skip(at + 1)
            .find(|(_, l)| l.contains("fn "))
        else {
            continue;
        };
        let name = sig
            .split_once("fn ")
            .and_then(|(_, r)| r.split('(').next())
            .unwrap_or_default()
            .trim();
        let indent = &sig[..sig.len() - sig.trim_start().len()];
        // its body to its closing brace at its own indent, none where it closes on its signature's line, and never past the
        // next test (a body read on past a one-line test took the next test's doc as its own)
        let end = if sig.trim_end().ends_with('}') {
            head + 1
        } else {
            lines
                .iter()
                .skip(head + 1)
                .position(|l| *l == format!("{indent}}}") || l.trim() == "#[test]")
                .map_or(lines.len(), |n| head + 1 + n)
        };
        said.extend(
            lines[head + 1..end]
                .iter()
                .filter_map(|l| comment_form::text(l))
                .map(str::trim),
        );
        out.push(Listed {
            file: rel.to_owned(),
            name: name.to_owned(),
            text: said.join(" "),
        });
    }
}

// A guard suite's cases, each with its section's heading and that section's comments; the header above the first section is
// no case's.
fn suite(rel: &str, text: &str, out: &mut Vec<Listed>) {
    let mut section: Option<String> = None;
    let mut cases: Vec<String> = Vec::new();
    let close = |section: &Option<String>, cases: &mut Vec<String>, out: &mut Vec<Listed>| {
        for name in cases.drain(..) {
            out.push(Listed {
                file: rel.to_owned(),
                name,
                text: section.clone().unwrap_or_default(),
            });
        }
    };
    for line in text.lines() {
        if let Ok(Some(c)) = SECTION.captures(line) {
            close(&section, &mut cases, out);
            section = Some(c[1].to_owned());
        } else if let Ok(Some(c)) = CASE.captures(line) {
            if &c[1] != "echo" {
                cases.push(c[2].to_owned());
            }
        } else if let (Some(s), Some(said)) =
            (section.as_mut(), line.trim_start().strip_prefix('#'))
        {
            s.push(' ');
            s.push_str(said.trim());
        }
    }
    close(&section, &mut cases, out);
}

// The tests of `code`, the files citing an ident, in the order found.
pub(super) fn listed(root: &Path, code: &[String]) -> Vec<Listed> {
    let mut out = Vec::new();
    for rel in test_files::of(root, code) {
        let text = std::fs::read_to_string(root.join(&rel)).unwrap_or_default();
        if Path::new(&rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("sh"))
        {
            suite(&rel, &text, &mut out);
        } else {
            rust_tests(&rel, &text, &mut out);
        }
    }
    out
}

// The baseline's rows for `ident`: each file's admitted count.
fn baseline(root: &Path, ident: &str) -> BTreeMap<String, u64> {
    std::fs::read_to_string(root.join(BASELINE))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["ident"].as_str() == Some(ident))
        .filter_map(|v| Some((v["file"].as_str()?.to_owned(), v["unstated"].as_u64()?)))
        .collect()
}

// `tested_behaviors_stated` of the new-layout ident `name`, cited by the files `code`, its `ident.json` `v`.
pub(super) fn check(
    root: &Path,
    name: &str,
    code: &[String],
    v: &Value,
    problems: &mut Vec<String>,
) {
    let mut scratch = Vec::new();
    let rules: Vec<String> = super::rules::card(root, name, &mut scratch)
        .into_iter()
        .map(|(r, _)| format!("{name}.{r}"))
        .collect();
    let tests = listed(root, code);
    // the entries listed untested by design, each with whether it gives a why and whether it names a test found
    let json = format!("{}ident.json", place(name));
    let mut design: Vec<(String, bool, bool)> = Vec::new();
    for entry in v
        .get(DESIGN)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(tests) = entry.get("tests").and_then(Value::as_str) else {
            problems.push(format!("{json}: an {DESIGN} entry names no tests - write {{\"tests\": \"<file>\" or \"<file>::<test>\", \"why\": \"<why>\"}} {}", rule("tested_behaviors_stated")));
            continue;
        };
        let why = entry
            .get("why")
            .and_then(Value::as_str)
            .is_some_and(|w| !w.trim().is_empty());
        if !why {
            problems.push(format!("{json}: the {DESIGN} entry {tests} gives no why - say why its tests state no rule of the card (a seam, a parser's corner, plumbing) {}", rule("tested_behaviors_stated")));
        }
        design.push((tests.to_owned(), why, false));
    }
    // the unstated tests, by file
    let mut unstated: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for t in &tests {
        if super::rules::in_line(name, &t.text)
            .iter()
            .any(|r| rules.contains(r))
        {
            continue;
        }
        let whole = format!("{}::{}", t.file, t.name);
        let mut covered = false;
        for (entry, why, used) in &mut design {
            if *entry == t.file || *entry == whole {
                *used = true;
                covered |= *why;
            }
        }
        if !covered {
            unstated
                .entry(t.file.clone())
                .or_default()
                .push(t.name.clone());
        }
    }
    for (entry, _, used) in &design {
        if !used {
            problems.push(format!("{json}: the {DESIGN} entry {entry} names no test of the code citing {name} - take it out {}", rule("tested_behaviors_stated")));
        }
    }
    let admitted = baseline(root, name);
    let cite = if rules.is_empty() {
        format!(
            "its card names no rule - name the rule each states on {}CLAUDE.md",
            place(name)
        )
    } else {
        format!("cite the rule each asserts ({}) in its doc or body comment, a suite case in its section's `#` comment", rules.join(", "))
    };
    for (file, names) in &unstated {
        let count = names.len();
        let allowed = admitted.get(file).copied().unwrap_or(0);
        if count as u64 <= allowed {
            continue;
        }
        let plural = if count == 1 { "test" } else { "tests" };
        let mut said = format!(
            "{file}: {count} {plural} of the code citing {name} names no rule of its card: {} - ",
            names.join(", ")
        );
        if allowed > 0 {
            let _ = write!(said, "the baseline ({BASELINE}) admits {allowed}; ");
        }
        problems.push(format!(
            "{said}{cite}, or list it in {json}'s {DESIGN} with why {}",
            rule("tested_behaviors_stated")
        ));
    }
    for (file, allowed) in &admitted {
        let count = unstated.get(file).map_or(0, Vec::len) as u64;
        if count < *allowed {
            let fix = if count == 0 {
                "take the row out".to_owned()
            } else {
                format!("lower it to {count}")
            };
            problems.push(format!("{BASELINE}: {name}'s row for {file} admits {allowed} unstated tests, {count} are - {fix} {}", rule("tested_behaviors_stated")));
        }
    }
}
