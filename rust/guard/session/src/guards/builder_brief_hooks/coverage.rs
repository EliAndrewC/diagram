// PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
// A note that asks a builder for a coverage run. A builder runs none, since the landing tier measures coverage
// (`docs/instructions/builder/common.md`, TWO TIERS), and one that is asked to prove it spends its run on that.
//
// What is read: the coordinating session's notes, which are every line outside the block, above its marker or after its last line, the
// `REPORT to` one. The block itself names coverage and `make crate-checks` in its CHECKS line and is never refused. With no `REPORT to`
// line under the marker, the block runs to the end.
//
// What counts as asking is a sentence that names coverage or a command that measures it (`TERM`), holds one of `ASK`'s verbs or opens
// with the command (`OPENS`), once the words a negation governs are taken out (`coverage/negation.rs`). The notes are split into
// sentences at each line, `. ` and `; `. A sentence that only names coverage passes, and so does an ask in words outside `ASK`, whose
// verbs are a GUESS at the forms a note takes.
//
// A note may also tell what a guard refuses, which is no ask, so a sentence that names a refusal is read in parts:
// - Its words before the refusal are judged, but only up to a told ask, one that describes a note (`THIRD`: "a note that asks the
//   builder to run coverage"). "Prove 100% coverage: the gate refuses less" is held.
// - What the refusal refuses is not judged: "refuses a note that asks the builder to run coverage" passes.
// - A clause that opens after the refusal (`CLAUSE`, `AND`) is judged in the same way: "The gate refuses anything under 100%, so prove
//   100% coverage" is held. A told ask in that clause is cut off too.
// In a sentence that names no refusal a told ask is judged whole, as a genuine one.
//
// Not held: notes around the block of a batch gate's coverage repair, whose `REPAIR` line names a coverage red, or around one whose
// CHECKS line opens with `make crate-checks`, as a fix-up's does. The escape is a notes line
// `COVERAGE_ASK_OK: <reason of two words or more>` (or `="..."`), recorded.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{made, re};
use l7r_base::escape::enough;
use l7r_lane_facts::{builder_brief::Marker, builder_brief::MARKER};

mod negation;

// The opt-in that has `make builder-checks` measure coverage, by its name alone or set to 1. Any other value leaves coverage off
// (`scripts/make/builder-checks.mk`), so it names no run.
const OPT_IN: &str = r#"\bBUILDER_COVER\b(?:="?1\b"?|(?!=))"#;
// What names a coverage run: `make crate-checks`, `make coverage`, `llvm-cov`, a coverage step's name, the opt-in (`OPT_IN`), or the word
// `coverage` alone.
// Inside a hyphenated or underscored name, as in `check-process-coverage`, the word is no coverage run.
static TERM: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\bmake[ \t]+(?:crate-checks|coverage)\b|\bllvm-cov\b|\bcover-(?:run|build)\b|{OPT_IN}|(?<![\w-])coverage(?![\w-])"
    ))
});
// A refusal named, where a sentence turns to telling what is refused.
static REFUSAL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\brefus\w*"));
// What opens a new clause after a refusal: a comma, a colon or a spaced dash with `so`, `then`, `therefore`, `hence` or `thus` after it
// (`and` allowed between); or, alone, a spaced dash or a colon before a space or the line's end. A bare comma opens none. This is a GUESS
// at how a note goes on from a told refusal to an ask of its own.
static CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:,|:|[ \t]-)[ \t]*(?:and[ \t]+)?(?:so|then|therefore|hence|thus)\b|:(?:[ \t]|$)|[ \t]-[ \t]",
    )
});
// A bare `and`, which opens a new clause after a refusal only where no told ask (`THIRD`) stands before it: "refuses a note that asks
// the builder to check and prove coverage" is one told ask. A GUESS too.
static AND: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)[ \t]and[ \t]"));
// A told ask is an ask to a builder in a relative clause that describes a note, with `that`, `which` or `who` before `asks` or `asked`,
// or with `asking` alone. "The session asks the builder to run coverage, or the gate refuses it" has none of these and is an ask of its
// own. The forms are a GUESS at how a note is told of.
static THIRD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:\b(?:that|which|who)[ \t]+ask(?:s|ed)|\basking)[ \t]+(?:the|a|an|its|their)[ \t]+builders?\b",
    )
});
// The verbs that make a sentence an ask.
static ASK: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:run|rerun|prove|show|reach|confirm|verify|measure|ensure|check|keep)\b")
});
// A sentence opening with the command, an imperative.
static OPENS: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)^[\s\-*`(]*(?:then[ \t]+)?`?make[ \t]+(?:(?:crate-checks|coverage)\b|builder-checks\b.*{OPT_IN})"
    ))
});
// The escape on a line of its own, its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*COVERAGE_ASK_OK[ \t]*[=:][ \t]*(.*)$"));
// The line of a block that may run coverage: a REPAIR line naming a coverage red, or a CHECKS line that opens with `make crate-checks`.
static REPAIRS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^[ \t]*(?:REPAIR[ \t][^\n]*cover|CHECKS:[ \t]*`make[ \t]+crate-checks\b)")
});

// What the notes around `text`'s block say of coverage.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Asked {
    // No ask, or a coverage repair's block.
    No,
    // An ask let through on its escape, with its reason.
    Escaped(String),
    // The line that asks.
    Line(String),
}

fn hit(re: &Regex, text: &str) -> bool {
    re.is_match(text).unwrap_or(false)
}

// The block's lines, from the marker to its `REPORT to` line or to the end where there is none, and the notes, every line outside them;
// both empty where there is no marker.
fn split(text: &str) -> (Vec<&str>, Vec<&str>) {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|l| l.trim_start().starts_with(&format!("{MARKER} ")))
    else {
        return (Vec::new(), Vec::new());
    };
    let end = lines[start..]
        .iter()
        .position(|l| l.trim_start().starts_with("REPORT to "))
        .map_or(lines.len(), |end| start + end + 1);
    let mut notes = lines[..start].to_vec();
    notes.extend_from_slice(&lines[end..]);
    (lines[start..end].to_vec(), notes)
}

// Whether `sentence` asks for a coverage run, read in parts where it names a refusal, as the opening comment says.
fn asks(sentence: &str) -> bool {
    reads(sentence, false)
}

fn find(re: &Regex, text: &str) -> Option<(usize, usize)> {
    re.find(text).ok().flatten().map(|m| (m.start(), m.end()))
}

// `asks` for a sentence, or, where `after` is set, for the clause that follows a refusal. A told ask is cut from such a clause even
// where it names no refusal of its own.
fn reads(sentence: &str, after: bool) -> bool {
    let third = find(&THIRD, sentence).map(|(third, _)| third);
    let Some((refusal, told)) = find(&REFUSAL, sentence) else {
        let cut = third.filter(|_| after).unwrap_or(sentence.len());
        return judged(&sentence[..cut]);
    };
    judged(&sentence[..third.map_or(refusal, |third| third.min(refusal))])
        || opens(&sentence[told..]).is_some_and(|next| reads(&sentence[told + next..], true))
}

// Where the clause after a refusal begins in `rest`: after its first `CLAUSE`, or after an earlier `AND` with no told ask before it.
fn opens(rest: &str) -> Option<usize> {
    let clause = find(&CLAUSE, rest);
    let and = find(&AND, rest).filter(|&(start, _)| find(&THIRD, &rest[..start]).is_none());
    [clause, and]
        .into_iter()
        .flatten()
        .min()
        .map(|(_, end)| end)
}

// Whether `words` names a coverage run with an ask that no negation governs.
fn judged(words: &str) -> bool {
    hit(&TERM, words) && negation::asks(words)
}

// The verdict on the notes around `text`'s block.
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

// The refusal of `line`, a note that asks the builder of `m`'s task for a coverage run.
pub(super) fn told(m: &Marker, line: &str) -> String {
    format!(
        "BLOCKED (builder-brief): a note under {} {}'s block asks its builder for a coverage run:\n  {line}\nA builder runs no coverage; the landing tier measures it and its failures go to the batch's fix-up.\n\nDrop the line from the notes. Batch-gate coverage repair: {} REPAIR=r<n> (as make builder-next prints it).\nAsked all the same? A notes line: COVERAGE_ASK_OK: <reason: 2+ words, 8+ characters>",
        m.feature,
        m.task,
        made(&m.task, &m.feature, "fix")
    )
}
