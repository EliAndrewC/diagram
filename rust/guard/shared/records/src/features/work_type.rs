// THE TYPE OF A TASK, what its work is on: the eleven of `docs/process/question-lists/types.md`, read here for the reader of a task's file
// ([`super::task_file`]), `make task-add TYPE=`, a task a tool files, the landing's conversion and the move of `specs/`.
//
// WHERE ONE IS OWED ([`owed_at`]): in the features' new layout alone, by each open task's file (498 FR-002, T37). The files made before the
// move have none, and the move gives them theirs.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::lookup::{self, At};
use super::re;

// Where the types are explained.
pub const PAGE: &str = "docs/process/question-lists/types.md";

// Each type, and its signs in that page as one expression over a task's line: the paths, commands and words that show it without anyone
// judging it.
const SIGNS: [(&str, &str); 11] = [
    (
        "Hook",
        r"rust/guard/|scripts/hooks/|hooks?\b|PreToolUse|UserPromptSubmit|pool-idle Stop|make-only|shared::tree",
    ),
    (
        "Lane",
        r"rust/gate/crates/land|make (?:land|carry|file-staged)\b|builder-done|\b(?:lane|landing|hand-in|fix-up)s?\b|correctness tier",
    ),
    (
        "Task handling",
        r"rust/gate/crates/(?:task|pool|archive)|make (?:task-add|task-tag|tick|prioritize|queue-add)\b|pool-(?:run|hold)|builder-(?:queue|pool|brief|tree|next|count)|speckit|plan-done|tasks-done|run-dispatch|\brun list|\bscheduling\b|\bpool tree",
    ),
    (
        "Check",
        r"rust/gate/crates/(?:checks|rustc)|builder-checks|crate-checks|make (?:quick|static)\b|tests?::|clippy|opt-level|md-size|\bcoverage\b|\blints?\b|\bflaky\b|\bintermittent\b|\btest binar",
    ),
    (
        "Review",
        r"\.claude/(?:agents|workflows)/|rust/gate/crates/(?:reviews|arbiter|plan)|spec-(?:cycle|amend|fidelity)|escalation-check|tier-cycle|\b(?:plan|tier) review",
    ),
    (
        "Rule text",
        r"docs/(?:process|guidance|gm-rulings)|CLAUDE\.md|scripts/container/|process-format|\[kind: docs|\b[A-Z]{3,}(?:_[A-Z]+){2,}\b",
    ),
    (
        "Research",
        r"(?<![\w/])research/|rust/gate/crates/(?:research|record|pages)|quote-check|source-reader|translation-(?:check|owed)|record-owed|page session|briefs/c\d",
    ),
    (
        "Map",
        r"rust/(?:phases|mode_a)|building-programs|impl-drift|\[kind: \w+/map\]",
    ),
    (
        "Measurement",
        r"\[measure(?:ment)?\]|\[kind: measurement|rust/gate/crates/measure|task-(?:time|progress)|after-measurement|\bMEASURED\b|\bmeasure (?:where|it|how|what|the)\b",
    ),
    ("Speed-up", r"\[perf\]|\[kind: speed|min/day"),
    (
        "Move",
        r"\bsplit\b|\bmoved (?:to|into|out)\b|\brenamed?\b|\bdeleted\b|\binventory\b|\b(?:old|new) (?:layout|shape)\b",
    ),
];

static READ: LazyLock<Vec<(&'static str, Regex)>> =
    LazyLock::new(|| SIGNS.map(|(name, signs)| (name, re(signs))).to_vec());

// The types whose signs `line`, a task's box line with its tags, holds, parted by commas; "" where it holds none.
#[must_use]
pub fn of(line: &str) -> String {
    let fits = READ
        .iter()
        .filter(|(_, signs)| signs.is_match(line).unwrap_or(false));
    fits.map(|(name, _)| *name).collect::<Vec<_>>().join(", ")
}

// Every type, as a message lists them.
#[must_use]
pub fn all() -> String {
    format!(
        "one or more of {}, parted by commas ({PAGE})",
        SIGNS.map(|(name, _)| name).join(", ")
    )
}

// `given`, types parted by commas in any case, as the list has them, each once.
//
// # Errors
// None given, or a word that is no type.
pub fn named(given: &str) -> Result<String, String> {
    let words = given.split(',').map(str::trim).filter(|w| !w.is_empty());
    let mut out: Vec<&str> = Vec::new();
    for word in words {
        let found = SIGNS.iter().find(|(t, _)| t.eq_ignore_ascii_case(word));
        let Some((name, _)) = found else {
            return Err(format!("`{word}` is no type of work: {}", all()));
        };
        if !out.contains(name) {
            out.push(name);
        }
    }
    if out.is_empty() {
        return Err(format!("no `type`: {}", all()));
    }
    Ok(out.join(", "))
}

// PROCESS: TASK_IS_ITS_OWN_FILE.type_owed
// Whether the open tasks' files in the directory `dir`, from the root, or under it, owe a type: a feature's by the folder it stands in; a
// standalone one's, whose folder is the same in both layouts, by where the tree keeps its features.
//
// # Errors
// The revision that cannot be read.
pub fn owed_at(at: At, dir: &str) -> Result<bool, String> {
    if lookup::in_open_feature(dir) {
        return Ok(true);
    }
    Ok(dir.starts_with(&lookup::standalone_home().path) && lookup::is_laid(at)?)
}

#[cfg(test)]
mod tests;
