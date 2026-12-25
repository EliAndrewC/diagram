// THE TYPE OF A TASK BY THE SIGNS OF `docs/process/question-lists/types.md`: the paths, commands and words that show it without anyone
// judging it. A task may be of several types. One no sign fits has none, and is named to whoever runs the move.

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::re;

// Each type, and its signs as one expression over the task's line.
static SIGNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    [
        ("Hook", r"rust/guard/|scripts/hooks/|hooks?\b|PreToolUse|UserPromptSubmit|pool-idle Stop|make-only|shared::tree"),
        ("Lane", r"rust/gate/crates/land|make (?:land|carry|file-staged)\b|builder-done|\b(?:lane|landing|hand-in|fix-up)s?\b|correctness tier"),
        ("Task handling", r"rust/gate/crates/(?:task|pool|archive)|make (?:task-add|task-tag|tick|prioritize|queue-add)\b|pool-(?:run|hold)|builder-(?:queue|pool|brief|tree|next|count)|speckit|plan-done|tasks-done|run-dispatch|\brun list|\bscheduling\b|\bpool tree"),
        ("Check", r"rust/gate/crates/(?:checks|rustc)|builder-checks|crate-checks|make (?:quick|static)\b|tests?::|clippy|opt-level|md-size|\bcoverage\b|\blints?\b|\bflaky\b|\bintermittent\b|\btest binar"),
        ("Review", r"\.claude/(?:agents|workflows)/|rust/gate/crates/(?:reviews|arbiter|plan)|spec-(?:cycle|amend|fidelity)|escalation-check|tier-cycle|\b(?:plan|tier) review"),
        ("Rule text", r"docs/(?:process|guidance|gm-rulings)|CLAUDE\.md|scripts/container/|process-format|\[kind: docs|\b[A-Z]{3,}(?:_[A-Z]+){2,}\b"),
        ("Research", r"(?<![\w/])research/|rust/gate/crates/(?:research|record|pages)|quote-check|source-reader|translation-(?:check|owed)|record-owed|page session|briefs/c\d"),
        ("Map", r"rust/(?:phases|mode_a)|building-programs|impl-drift|\[kind: \w+/map\]"),
        ("Measurement", r"\[measure(?:ment)?\]|\[kind: measurement|rust/gate/crates/measure|task-(?:time|progress)|after-measurement|\bMEASURED\b|\bmeasure (?:where|it|how|what|the)\b"),
        ("Speed-up", r"\[perf\]|\[kind: speed|min/day"),
        ("Move", r"\bsplit\b|\bmoved (?:to|into|out)\b|\brenamed?\b|\bdeleted\b|\binventory\b|\b(?:old|new) (?:layout|shape)\b"),
    ]
    .into_iter()
    .map(|(name, signs)| (name, re(signs)))
    .collect()
});

// The types whose signs `line`, a task's box line with its tags, holds, parted by commas; "" where it holds none.
pub(super) fn of(line: &str) -> String {
    let fits = SIGNS
        .iter()
        .filter(|(_, signs)| signs.is_match(line).unwrap_or(false));
    fits.map(|(name, _)| *name).collect::<Vec<_>>().join(", ")
}

// The types that `text` gives by hand, a line each, `494 T12<tab>Hook, Speed-up`: each task with its types.
//
// # Errors
// Each line of another form, or naming no type of the list.
pub(super) fn given(text: &str) -> Result<Vec<(String, String)>, String> {
    let known = |t: &str| SIGNS.iter().any(|(name, _)| *name == t.trim());
    let (mut out, mut bad) = (Vec::new(), String::new());
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        match line.split_once('\t') {
            Some((task, types)) if types.split(',').all(known) => {
                out.push((task.trim().to_owned(), types.trim().to_owned()));
            }
            _ => bad += &format!("\n  not `<feature> T<n><tab><types>`: {line}"),
        }
    }
    if bad.is_empty() {
        Ok(out)
    } else {
        Err(format!("the types given do not read:{bad}"))
    }
}
