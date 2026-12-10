//! A decision's named rules (feature 483 T11; spec US6 scenarios 5 to 7, FR-022, SC-014; plan D11): a new-layout ident's
//! CLAUDE.md names each rule on a list line `` - `<name>`: ``, the name lowercase letters, digits and underscores opening with a
//! letter, unique within its decision and not across decisions; no item is lettered. Outside the decision's own files a rule is
//! `<IDENT>.<rule>`, a `PROCESS:` line's among them; inside them it is bare.
//!
//! Refused: a rule name not of the form, a name twice, a list line opening `- (<one letter>)`; a `<IDENT>.<rule>` anywhere in the
//! tree (`git grep -w`, tracked or untracked-not-ignored, as `refs.rs`'s `named_by`) naming no rule of the ident; and one inside the
//! ident's own directory, `refs.json` aside (it lists them in full). A bare name is not checked: it cannot be told from any other
//! word in backticks. A reference ending in a file's extension (`<IDENT>.json`) is a file's name, not read, and no rule takes such a name
//! (`EXTENSIONS`, the plan review's aside). An old-layout ident's lettered items pass and its name is not scanned until the rollout (FR-001).

use std::path::Path;
use std::process::Command;

use super::{place, refs::FILE};

/// A rule's name (spec US6 scenario 5).
fn form(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The file extensions the tree's files carry, so `<IDENT>.json` is a file's name and never a rule (483 T11's plan review): no
/// rule takes one of these names, and a reference ending in one is not read. The list is the tree's kinds of file as of 2026-12-10.
// PROCESS: GUESS
const EXTENSIONS: [&str; 16] = [
    "csv", "html", "json", "jsonl", "log", "md", "png", "py", "rs", "sh", "svg", "toml", "tsv",
    "txt", "yaml", "yml",
];

/// The rules `name`'s CLAUDE.md names, each with its line, its card's problems pushed.
fn card(root: &Path, name: &str, problems: &mut Vec<String>) -> Vec<(String, usize)> {
    let at = format!("{}CLAUDE.md", place(name));
    let text = std::fs::read_to_string(root.join(&at)).unwrap_or_default();
    let mut rules: Vec<(String, usize)> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        let Some(item) = line.trim_start().strip_prefix("- ") else {
            continue;
        };
        let lettered = item.strip_prefix('(').and_then(|r| r.split_once(')'));
        if let Some((letter, _)) =
            lettered.filter(|(l, _)| l.len() == 1 && l.chars().all(|c| c.is_ascii_alphabetic()))
        {
            problems.push(format!("{at}:{n}: a lettered item, ({letter}) - name it as a rule, - `<name>`: ..., lowercase letters, digits and underscores, cited {name}.<name> outside its directory (483 plan D11)"));
            continue;
        }
        let Some((rule, _)) = item.strip_prefix('`').and_then(|r| r.split_once("`:")) else {
            continue;
        };
        if !form(rule) {
            problems.push(format!("{at}:{n}: the rule name `{rule}` is not a rule's form - lowercase letters, digits and underscores, opening with a letter (483 plan D11)"));
        } else if EXTENSIONS.contains(&rule) {
            problems.push(format!("{at}:{n}: the rule name `{rule}` is a file's extension, so {name}.{rule} would read as a file's name - rename it (483 plan D11)"));
        } else if let Some((_, first)) = rules.iter().find(|(r, _)| r == rule) {
            problems.push(format!("{at}:{n}: the rule `{rule}` is named twice, first at line {first} - a rule's name is unique within its decision; rename one (483 plan D11)"));
        } else {
            rules.push((rule.to_owned(), n));
        }
    }
    rules
}

/// One `<IDENT>.<rule>` written in the tree: its file, its line and the rule as written.
pub(super) struct Reference {
    pub file: String,
    pub line: String,
    pub rule: String,
}

/// Every `name.<rule>` in the tree at `root`, tracked or untracked-not-ignored, its own directory's among them.
pub(super) fn references(root: &Path, name: &str) -> Vec<Reference> {
    let pattern = format!("{name}\\.[a-z][a-z0-9_]*");
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "grep",
            "-I",
            "-n",
            "-o",
            "-w",
            "-z",
            "--untracked",
            "-E",
            "-e",
            &pattern,
            "--",
            ".",
        ])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let mut all: Vec<Reference> = out
        .lines()
        .filter_map(|l| {
            let mut parts = l.splitn(3, '\0');
            Some(Reference {
                file: parts.next()?.to_owned(),
                line: parts.next()?.to_owned(),
                rule: parts.next()?.to_owned(),
            })
        })
        .collect();
    // a file's name, `<IDENT>.json`, is no rule
    all.retain(|r| {
        !r.rule
            .split_once('.')
            .is_some_and(|(_, ext)| EXTENSIONS.contains(&ext))
    });
    all.sort_by(|a, b| (&a.file, &a.rule).cmp(&(&b.file, &b.rule)));
    all
}

/// A new-layout ident's rules: its card's names, and each reference to it against them and against its own directory.
pub(super) fn check(root: &Path, name: &str, problems: &mut Vec<String>) {
    let rules = card(root, name, problems);
    let own = place(name);
    let mut known: Vec<&str> = rules.iter().map(|(r, _)| r.as_str()).collect();
    known.sort_unstable();
    for r in references(root, name) {
        if r.file == format!("{own}{FILE}") {
            continue;
        }
        let bare = r.rule.split_once('.').map_or("", |(_, b)| b);
        if !known.contains(&bare) {
            let its = if known.is_empty() {
                "it names none".to_owned()
            } else {
                format!("its rules are {}", known.join(", "))
            };
            problems.push(format!("{}:{} names {}, no rule of {name} - {its} ({own}CLAUDE.md); name one of them, or add the rule to its card (483 plan D11)", r.file, r.line, r.rule));
        } else if r.file.starts_with(&own) {
            problems.push(format!("{}:{} names {} in its own decision's files - write it bare there, `{bare}`; the full form is for files outside {own} (483 plan D11)", r.file, r.line, r.rule));
        }
    }
}
