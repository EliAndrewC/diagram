//! A NOTE THAT ASKS A BUILDER FOR COVERAGE (477 T71): on 2026-12-07 the session's notes under four 479 closing halves' blocks (T09,
//! T15, T10, T13) asked their builders to "prove 100% coverage", each from its compacted summary, and one builder spent its run on
//! it - against the GM's ruling of 2026-11-26 that a builder runs no coverage (`scripts/container/builder/common.md`, TWO TIERS;
//! `docs/process-decisions.md`, "REVERSED the same night"). The landing tier measures it.
//!
//! Read: only the session's notes - the text after the block's `REPORT to` line, the block's last. The block itself names coverage
//! and `make crate-checks` in its CHECKS line and is never refused; text above the marker, and a prompt with no REPORT line under
//! it, is not read (the coordinator's ruling for T71: the notes after REPORT alone).
//!
//! Asked: a sentence of the notes (split at a line, `. ` and `; `) naming `make crate-checks`, `make coverage`, `llvm-cov` or
//! `coverage`, with an ask - one of `ASK`'s verbs, or the sentence opening with the command - and no negation (`no`, `not`,
//! `never`, `don't`, `without`, `skip`). A sentence only naming coverage ("the CHECKS line names `make crate-checks`") passes, and
//! so does an ask in words outside `ASK` (a GUESS of the forms a note takes; the four of 2026-12-07 were "prove 100% coverage").
//!
//! Not held: a batch gate's coverage repair - its block's `REPAIR` line names a coverage red, or its CHECKS line opens with
//! `make crate-checks` (a fix-up's, which runs coverage). The escape: a notes line `COVERAGE_ASK_OK: <reason of two words or more>`
//! (or `="..."`), recorded.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::re;
use crate::shared::builder_brief::MARKER;
use crate::shared::escape::enough;

/// A sentence that names a coverage run.
static TERM: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bmake[ \t]+(?:crate-checks|coverage)\b|\bllvm-cov\b|\bcoverage\b"));
/// An ask's verb.
static ASK: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:run|rerun|prove|show|reach|confirm|verify|measure|ensure|check|keep)\b")
});
/// A sentence opening with the command, an imperative.
static OPENS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^[\s\-*`(]*(?:then[ \t]+)?`?make[ \t]+(?:crate-checks|coverage)\b"));
/// A sentence that says no.
static NOT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:no|not|never|don't|dont|without|skip|nor)\b"));
/// The escape on a line of its own, its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*COVERAGE_ASK_OK[ \t]*[=:][ \t]*(.*)$"));
/// A coverage repair's block line: its REPAIR line naming a coverage red, or a CHECKS line running `make crate-checks`.
static REPAIRS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^[ \t]*(?:REPAIR[ \t][^\n]*cover|CHECKS:[ \t]*`make[ \t]+crate-checks\b)")
});

/// What the notes under `text`'s block say of coverage.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Asked {
    /// No ask, or a coverage repair's block.
    No,
    /// An ask let through on its escape, with its reason.
    Escaped(String),
    /// The line that asks.
    Line(String),
}

fn hit(re: &Regex, text: &str) -> bool {
    re.is_match(text).unwrap_or(false)
}

/// The block's lines (the marker to its REPORT line) and the notes after it; no notes where there is no REPORT line under a marker.
fn split(text: &str) -> (Vec<&str>, Vec<&str>) {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|l| l.trim_start().starts_with(&format!("{MARKER} ")))
    else {
        return (Vec::new(), Vec::new());
    };
    let Some(end) = lines[start..]
        .iter()
        .position(|l| l.trim_start().starts_with("REPORT to "))
    else {
        return (Vec::new(), Vec::new());
    };
    let report = start + end;
    (lines[start..report].to_vec(), lines[report + 1..].to_vec())
}

/// Does `sentence` ask for a coverage run?
fn asks(sentence: &str) -> bool {
    hit(&TERM, sentence) && (hit(&ASK, sentence) || hit(&OPENS, sentence)) && !hit(&NOT, sentence)
}

/// The notes under `text`'s block judged for a coverage ask.
pub(super) fn asked(text: &str) -> Asked {
    let (block, notes) = split(text);
    if block.iter().any(|l| hit(&REPAIRS, l)) {
        return Asked::No;
    }
    let Some(line) = notes
        .iter()
        .find(|l| l.split("; ").flat_map(|part| part.split(". ")).any(asks))
    else {
        return Asked::No;
    };
    let joined = notes.join("\n");
    let why = ESCAPE
        .captures(&joined)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|g| {
            g.as_str()
                .trim()
                .trim_matches(['"', '\''])
                .trim()
                .to_owned()
        });
    match why {
        Some(why) if enough(&why) && !why.starts_with('<') => Asked::Escaped(why),
        _ => Asked::Line(line.trim().chars().take(120).collect()),
    }
}
