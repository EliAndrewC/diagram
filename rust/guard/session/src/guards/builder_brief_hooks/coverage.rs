// PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
// A NOTE THAT ASKS A BUILDER FOR COVERAGE (477 T71): on 2026-12-07 the session's notes under four 479 closing halves' blocks (T09,
// T15, T10, T13) asked their builders to "prove 100% coverage", each from its compacted summary, and one builder spent its run on
// it - against the GM's ruling of 2026-11-26 that a builder runs no coverage (`scripts/container/builder/common.md`, TWO TIERS;
// `docs/process/process-decisions.md`, "REVERSED the same night"). The landing tier measures it. 477 T678 had `make
// builder-checks` cover a builder's own crates from 2026-12-17; 489 T69 turned that off by default again (the GM 2026-12-18).
//
// Read: only the session's notes - every line outside the block, above its marker and after its `REPORT to` line, the block's last
// (477 T75: T71 read only the lines after REPORT, so an ask above the marker reached its builder). The block itself names coverage
// and `make crate-checks` in its CHECKS line and is never refused; with no REPORT line under the marker the block runs to the end.
//
// Asked: a sentence of the notes (split at a line, `. ` and `; `) naming `make crate-checks`, `make coverage`, `llvm-cov` or
// `coverage`, with an ask - one of `ASK`'s verbs, or the sentence opening with the command - and no negation (`no`, `not`,
// `never`, `don't`, `without`, `skip`). A sentence only naming coverage ("the CHECKS line names `make crate-checks`") passes, and
// so does an ask in words outside `ASK` (a GUESS of the forms a note takes; the four of 2026-12-07 were "prove 100% coverage").
// 477 T94: `coverage` inside a hyphenated or underscored name (`check-process-coverage`) is no coverage, the `cover-run` and
// `cover-build` steps are; and a sentence is judged only up to where it turns to telling a refusal (`refuses`, `asks the
// builder to`), so a note telling what this guard refuses passes while "prove 100% coverage: the gate refuses less" is held.
// 477 T97: the third-person form cuts only a sentence that names a refusal too; alone ("The GM asks the builder to run
// coverage") it is a genuine ask, judged whole.
// 477 T116: and only where the third-person ask is a relative clause telling of a note (`a note that asks the builder to`,
// `a note asking its builder to`), so "The GM asks the builder to run coverage, or the gate refuses it" is held in either order.
// 477 T107: a clause the sentence opens after its refusal (`, so`, `, then`, ` - then`, `: therefore` ...) is judged too, so
// "The batch gate refuses anything under 100%, so prove 100% coverage." is held as it was before T94 (a GUESS of the forms a
// later clause takes); an ask that is the refusal's own object ("refuses a note that asks ... coverage") still passes.
// 477 T131: a colon or a spaced dash alone opens that clause too, and so does a bare `and` where no told ask to a builder stands
// before it ("The gate refuses anything under 100%: prove 100% coverage."); a bare comma still opens none, and a told ask in the
// later clause ("refuses one form: a note that asks the builder to run coverage") is cut as in the refusal's own object.
//
// Not held: a batch gate's coverage repair - its block's `REPAIR` line names a coverage red, or its CHECKS line opens with
// `make crate-checks` (a fix-up's, which runs coverage). The escape: a notes line `COVERAGE_ASK_OK: <reason of two words or more>`
// (or `="..."`), recorded.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::re;
use l7r_base::escape::enough;
use l7r_lane::builder_brief::MARKER;

// A sentence that names a coverage run: the word `coverage` alone, never inside a hyphenated or underscored name
// (`check-process-coverage`, 477 T94), or a coverage step's name.
static TERM: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bmake[ \t]+(?:crate-checks|coverage)\b|\bllvm-cov\b|\bcover-(?:run|build)\b|(?<![\w-])coverage(?![\w-])",
    )
});
// A refusal named (477 T94): where a sentence turns to telling what the guard refuses.
static REFUSAL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\brefus\w*"));
// A new clause opened after a refusal named (477 T107): a comma, colon or spaced dash, then `so`, `then`, `therefore`, `hence` or
// `thus` (`and` before it allowed); or (477 T131) a colon or a spaced dash alone, never a bare comma - the GUESS of how a note
// goes on from a told refusal to an ask of its own.
static CLAUSE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:,|:|[ \t]-)[ \t]*(?:and[ \t]+)?(?:so|then|therefore|hence|thus)\b|:(?:[ \t]|$)|[ \t]-[ \t]",
    )
});
// A bare `and` opening a new clause after a refusal named (477 T131), taken only where no told ask to a builder (`THIRD`) stands
// before it, so "refuses a note that asks the builder to check and prove coverage" stays one told ask (a GUESS).
static AND: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)[ \t]and[ \t]"));
// A note's ask to a builder told in the third person ("a note ... that asks the builder to run coverage", 477 T94): a cut only in a
// sentence that also names a refusal (477 T97), so "The GM asks the builder to run coverage" is still an ask; and only where the
// ask is a relative clause telling of a note - `that`, `which` or `who` before `asks` or `asked`, or `asking` alone (477 T116) - so
// "The GM asks the builder to run coverage, or the gate refuses it" is an ask of its own (a GUESS of the forms a told note takes).
static THIRD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)(?:\b(?:that|which|who)[ \t]+ask(?:s|ed)|\basking)[ \t]+(?:the|a|an|its|their)[ \t]+builders?\b",
    )
});
// An ask's verb.
static ASK: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:run|rerun|prove|show|reach|confirm|verify|measure|ensure|check|keep)\b")
});
// A sentence opening with the command, an imperative.
static OPENS: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^[\s\-*`(]*(?:then[ \t]+)?`?make[ \t]+(?:crate-checks|coverage)\b"));
// A sentence that says no.
static NOT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:no|not|never|don't|dont|without|skip|nor)\b"));
// The escape on a line of its own, its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*COVERAGE_ASK_OK[ \t]*[=:][ \t]*(.*)$"));
// A coverage repair's block line: its REPAIR line naming a coverage red, or a CHECKS line running `make crate-checks`.
static REPAIRS: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^[ \t]*(?:REPAIR[ \t][^\n]*cover|CHECKS:[ \t]*`make[ \t]+crate-checks\b)")
});

// What the notes under `text`'s block say of coverage.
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

// The block's lines (the marker to its REPORT line, or to the end where there is none) and the notes - every line outside it,
// above the marker and after the REPORT line; neither where there is no marker.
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

// Does `sentence` ask for a coverage run? Where it names a refusal (`REFUSAL`), only its words before that or before a
// third-person ask to a builder (`THIRD`), whichever comes first, are read, and then the clause it opens after the refusal
// (`CLAUSE`, 477 T107; or `AND`, 477 T131), judged the same way but cut at a told ask to a builder even with no refusal of its
// own; with no refusal named, all of it.
fn asks(sentence: &str) -> bool {
    reads(sentence, false)
}

fn find(re: &Regex, text: &str) -> Option<(usize, usize)> {
    re.find(text).ok().flatten().map(|m| (m.start(), m.end()))
}

// `asks` on `sentence`, `after` a refusal named in the sentence before it (477 T131).
fn reads(sentence: &str, after: bool) -> bool {
    let third = find(&THIRD, sentence).map(|(third, _)| third);
    let Some((refusal, told)) = find(&REFUSAL, sentence) else {
        let cut = third.filter(|_| after).unwrap_or(sentence.len());
        return judged(&sentence[..cut]);
    };
    judged(&sentence[..third.map_or(refusal, |third| third.min(refusal))])
        || opens(&sentence[told..]).is_some_and(|next| reads(&sentence[told + next..], true))
}

// Where the clause after a refusal begins in `rest`: its first `CLAUSE`, or an earlier `AND` with no told ask before it.
fn opens(rest: &str) -> Option<usize> {
    let clause = find(&CLAUSE, rest);
    let and = find(&AND, rest).filter(|&(start, _)| find(&THIRD, &rest[..start]).is_none());
    [clause, and]
        .into_iter()
        .flatten()
        .min()
        .map(|(_, end)| end)
}

// Does `words` name a coverage run with an ask and no negation?
fn judged(words: &str) -> bool {
    hit(&TERM, words) && (hit(&ASK, words) || hit(&OPENS, words)) && !hit(&NOT, words)
}

// The notes under `text`'s block judged for a coverage ask.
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
