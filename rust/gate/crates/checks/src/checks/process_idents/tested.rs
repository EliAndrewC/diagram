//! The test-derived scenario check's bundle part (feature 483 T44; the GM 2026-12-12, 483 request.md, after the pilot's quiz of
//! 2026-12-12T14-37-41Z left four behaviors its files never stated - a `replace_all` Edit refused, a rewrap passing, a diff then an
//! apply judged by the diff's paths, the git directory not held against a subagent - each one the guard's tests assert): the
//! `process-format` bundle lists the tests of the code citing the ident, so the judged rule `tested_behaviors_stated` asks of each
//! tested behavior whether the card or why.md states it. An ident citing no code, or code with no test found, is told the rule
//! reads history.md's decided cases instead.
//!
//! The tests are found from `refs.json`'s code files (`decision_quiz`'s `citing`: its citations and its rules' files under `rust/`
//! or `scripts/`): a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/` directory, its parent's `tests/<stem>.rs`,
//! and for a guard's file (`rust/guard/src/guards/<guard>`) its suite `tests/hooks/test-<guard>.sh`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::decision_quiz::bundles::citing;

/// The most string literals listed for one test, its first in order: a table of 30 commands is a test's data, not its behaviors.
// PROCESS: GUESS
const MOST_CASES: usize = 16;
/// The fewest characters a listed literal holds (`"x"`, `"y"` are placeholders) and the most (a fixture's text is no case).
// PROCESS: GUESS
const CASE_CHARS: (usize, usize) = (4, 100);

/// The guards' own directory: a file under it has a suite under `tests/hooks/`.
const GUARDS: &str = "rust/guard/src/guards/";

/// A suite's case line: an optional environment, its check function, the quoted label and the outcome it expects.
static CASE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(
        r#"^\s*(?:[A-Z_][A-Z0-9_]*=\S+\s+)*([a-z_]+)\s+"((?:[^"\\]|\\.)*)"\s+(ok|blocked|yes|no|pass|passes|refused)\b"#,
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

/// A suite's numbered section heading.
static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r#"^\s*echo\s+"(\d+\.\s[^"]*)""#)
        .unwrap_or_else(|e| unreachable!("{e}"))
});

/// The test files of `code`, each once, in the order found.
fn test_files(root: &Path, code: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |rel: String| {
        if root.join(&rel).is_file() && !out.contains(&rel) {
            out.push(rel);
        }
    };
    for file in code {
        if let Some(guard) = file.strip_prefix(GUARDS) {
            let name = guard.split('/').next().unwrap_or_default();
            add(format!(
                "tests/hooks/test-{}.sh",
                name.trim_end_matches(".rs").replace('_', "-")
            ));
        }
        let Some(stem) = file.strip_suffix(".rs") else {
            continue;
        };
        if std::fs::read_to_string(root.join(file)).is_ok_and(|t| t.contains("#[test]")) {
            add(file.clone());
        }
        let path = Path::new(stem);
        let parent = path.parent().unwrap_or(Path::new(""));
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let module = if ["mod", "lib", "main"].contains(&name.as_ref()) {
            parent.to_path_buf()
        } else {
            path.to_path_buf()
        };
        add(module.join("tests.rs").display().to_string());
        let mut under = Vec::new();
        rs_files(&root.join(module.join("tests")), &mut under);
        for p in under {
            add(p.strip_prefix(root).unwrap_or(&p).display().to_string());
        }
        add(parent
            .join("tests")
            .join(format!("{name}.rs"))
            .display()
            .to_string());
    }
    out
}

/// Every `.rs` file under `dir`, sorted.
fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The string literals of `body` in source form, a raw string's too; a char literal's quote is no string.
fn literals(body: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        match c {
            '\'' if chars.get(i + 1) == Some(&'"') => i += 3,
            '\'' if chars.get(i + 1) == Some(&'\\') => i += 4,
            '"' => {
                // a raw string's hashes stand between its `r` and its quote
                let hashes = chars[..i].iter().rev().take_while(|c| **c == '#').count();
                let raw = i > hashes && chars[i - hashes - 1] == 'r';
                let close: String = std::iter::once('"')
                    .chain(std::iter::repeat_n('#', hashes))
                    .collect();
                let mut j = i + 1;
                let mut text = String::new();
                while j < chars.len() {
                    if !raw && chars[j] == '\\' {
                        text.extend(chars.get(j..j + 2).unwrap_or(&chars[j..]));
                        j += 2;
                        continue;
                    }
                    if chars[j..]
                        .iter()
                        .take(close.len())
                        .copied()
                        .eq(close.chars())
                    {
                        break;
                    }
                    text.push(chars[j]);
                    j += 1;
                }
                out.push(text);
                i = j + close.len();
            }
            _ => i += 1,
        }
    }
    out
}

/// Whether a test's literal `lit` reads as a case it asserts on: within [`CASE_CHARS`], holding a letter, and none of a fixture's
/// marks - a line break, a format template's `{`, a flag's leading `-`, or a path's `/` with no word beside it.
fn case(lit: &str) -> bool {
    (CASE_CHARS.0..=CASE_CHARS.1).contains(&lit.chars().count())
        && lit.chars().any(char::is_alphabetic)
        && !lit.contains("\\n")
        && !lit.contains('{')
        && !lit.starts_with('-')
        && (!lit.contains('/') || lit.contains(' '))
}

/// Each `#[test]` of a Rust file's `text`: its name, doc comment, body comments and its cases.
fn rust_tests(rel: &str, text: &str, md: &mut String) {
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        if line.trim() != "#[test]" {
            continue;
        }
        let doc: Vec<&str> = lines[..at]
            .iter()
            .rev()
            .take_while(|l| l.trim_start().starts_with("///") || l.trim_start().starts_with("#["))
            .filter_map(|l| l.trim_start().strip_prefix("///"))
            .map(str::trim)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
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
        let end = lines
            .iter()
            .skip(head + 1)
            .position(|l| *l == format!("{indent}}}"))
            .map_or(lines.len(), |n| head + 1 + n);
        let body = &lines[head + 1..end];
        let says: Vec<&str> = body
            .iter()
            .filter_map(|l| l.trim_start().strip_prefix("//"))
            .map(str::trim)
            .collect();
        let code: String = body
            .iter()
            .filter(|l| !l.trim_start().starts_with("//"))
            .flat_map(|l| [*l, "\n"])
            .collect();
        let mut cases: Vec<String> = Vec::new();
        for lit in literals(&code) {
            if case(&lit) && !cases.contains(&lit) {
                cases.push(lit);
            }
        }
        let _ = write!(md, "\n- `{name}` ({rel})");
        if !doc.is_empty() {
            let _ = write!(md, " - {}", doc.join(" "));
        }
        if !says.is_empty() {
            let _ = write!(md, "\n  - says: {}", says.join("; "));
        }
        if !cases.is_empty() {
            let more = cases.len().saturating_sub(MOST_CASES);
            let shown: Vec<String> = cases
                .iter()
                .take(MOST_CASES)
                .map(|c| format!("\"{c}\""))
                .collect();
            let _ = write!(md, "\n  - cases: {}", shown.join(", "));
            if more > 0 {
                let _ = write!(md, ", and {more} more");
            }
        }
    }
}

/// A guard suite's header, its sections and each case with the outcome it expects.
fn suite(rel: &str, text: &str, md: &mut String) {
    let header: Vec<&str> = text
        .lines()
        .skip(1)
        .map_while(|l| l.strip_prefix('#'))
        .map(str::trim)
        .collect();
    let _ = write!(md, "\n- suite `{rel}` - {}", header.join(" "));
    for line in text.lines() {
        if let Ok(Some(c)) = SECTION.captures(line) {
            let _ = write!(md, "\n  - section {}", &c[1]);
        } else if let Ok(Some(c)) = CASE.captures(line) {
            if &c[1] != "echo" {
                let _ = write!(md, "\n  - {}: {}", &c[2], &c[3]);
            }
        }
    }
}

/// The bundle's section of the tests of the code citing the ident at `dir`, or why the rule reads its decided cases instead.
pub(super) fn section(root: &Path, dir: &Path) -> String {
    let mut md = String::from("\n## The tests of the code citing it\n\n");
    let code = citing(dir);
    if code.is_empty() {
        md.push_str("No code cites this ident (refs.json names no citation and no rule's file under rust/ or scripts/): `tested_behaviors_stated` reads history.md's decided cases - its Taken bullets - instead, and says so.\n");
        return md;
    }
    let found = test_files(root, &code);
    if found.is_empty() {
        let _ = writeln!(md, "The code citing it - {} - has no test found: `tested_behaviors_stated` reads history.md's decided cases instead, says so and names that code untested.", code.join(", "));
        return md;
    }
    let _ = writeln!(
        md,
        "For `tested_behaviors_stated`. The code citing it: {}. Its tests, found from each: a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/`, its parent's `tests/<stem>.rs`, and a guard's suite `tests/hooks/test-<guard>.sh`: {}. Each Rust test: its name, file and doc comment, its body's comments (says) and the string literals it asserts on (cases, at most {MOST_CASES} of {} to {} characters); each suite: its header, its sections and each case with the outcome it expects.",
        code.join(", "),
        found.join(", "),
        CASE_CHARS.0,
        CASE_CHARS.1
    );
    for rel in &found {
        let text = std::fs::read_to_string(root.join(rel)).unwrap_or_default();
        if Path::new(rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("sh"))
        {
            suite(rel, &text, &mut md);
        } else {
            rust_tests(rel, &text, &mut md);
        }
    }
    md.push('\n');
    md
}
