// THE TYPE OF A TASK, what its work is on: the twelve of `docs/process/question-lists/types.md`, read here for the reader of a task's file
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
// judging it. What a line only names is no sign (S1586): a process decision, a path in a crate the guards and the gate share, a suite's own
// file or a village lane in a task of the maps. Each sign was held against the types that S1578 gave the open tasks by reading.
// `rust/mode_a` is the old name of `rust/building_maps` (503 T62): the lines read here were written over months, and those filed before the
// rename keep it.
//
// A common word ("lane", "deleted") counts in the line's first 200 characters alone, where the work is named: past them such words were
// wrong more often than right.
const SIGNS: [(&str, &str); 12] = [
    (
        "Hook",
        r"rust/guard/(?:\w+/)*src/guards/|(?<!tests/)(?<!scripts/)(?<!l7r-)hooks?\b(?!-test)|PreToolUse|UserPromptSubmit|pool-idle Stop|make-only|shared::tree",
    ),
    (
        "Lane",
        r"rust/gate/crates/land|make (?:land|carry|file-staged)\b|builder-done|correctness tier|(?s:\A.{0,200}\b(?:landing|hand-in|fix-up)s?\b)|(?s:\A(?!.*(?:/map\]|l7r/diagram/|rust/(?:phases|building_maps|mode_a|parked)|\bordinary lane|\b(?:brook|cart|farm|farmhouse|grove|hamlet|homestead|marsh|steading|village)s?\b)).{0,200}\blanes?\b)",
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
        r"\.claude/(?:agents|workflows)/|rust/gate/crates/(?:review|arbiter|plan)|spec-(?:cycle|amend|fidelity)|escalation-check|tier-cycle|\b(?:plan|tier) review",
    ),
    (
        "Rule text",
        r"docs/process/(?![A-Z]|audits/)|docs/(?:guidance|gm-rulings)|CLAUDE\.md|scripts/container/|process-format|\[kind: docs|(?s:\A(?!.*(?:\b(?:research|search)[ -]pass|\bsearch(?:es)? the (?:web|internet)\b)).*(?:(?<![\w/])research/(?:questions|sources)/|briefs/c\d))",
    ),
    (
        "Research",
        r"\b(?:research|search)[ -]pass|\bsearch(?:es)? the (?:web|internet)\b",
    ),
    (
        "Map",
        r"rust/(?:phases|building_maps|mode_a)|building-programs|impl-drift|\[kind: \w+/map\]",
    ),
    (
        "Measurement",
        r"\[measure(?:ment)?\]|\[kind: measurement|rust/gate/crates/measure|task-(?:time|progress)|after-measurement|\bMEASURED\b|\bmeasure (?:where|it|how|what|the)\b",
    ),
    ("Speed-up", r"\[perf\]|\[kind: speed|min/day"),
    // a figure alone ("past 300,000 tokens") is mostly a limit's
    (
        "Token-efficiency",
        r"\btoken[ -]efficien|\b(?:fewer|less|weighted) tokens\b|\d(?:k| ?M)(?: weighted)? tokens\b|\btokens a (?:builder|day|landing|turn|wake)\b|\bprompt[ -]cache\b",
    ),
    (
        "Move",
        r"\b(?:old|new) (?:layout|shape)\b|(?s:\A.{0,200}(?<!not )\b(?:split|moved (?:to|into|out)|renamed?|deleted|inventory)\b)",
    ),
];

static READ: LazyLock<Vec<(&'static str, Regex)>> =
    LazyLock::new(|| SIGNS.map(|(name, signs)| (name, re(signs))).to_vec());

// How the title of a finding that a tier review's carry files opens: words of the lane and of the review, whatever the finding is on.
static CARRIED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"the tier review of batch [^:]+: (?:finding|the fix-up \S+ own finding) \S+ \([^)]*\) - ")
});

// The types whose signs `line`, a task's box line with its tags, holds, parted by commas; "" where it holds none. A carried finding is
// read without the opening of its title, and with it where nothing else shows a type, so that the carry is never refused for want of one.
#[must_use]
pub fn of(line: &str) -> String {
    let own = shown(&CARRIED.replace(line, ""));
    if own.is_empty() {
        shown(line)
    } else {
        own
    }
}

fn shown(line: &str) -> String {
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
