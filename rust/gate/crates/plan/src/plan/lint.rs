// What `make decide` and `make plan-delta` refuse before a plan section reaches its review: the faults a script can see, which would
// otherwise cost a review round.
//
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.other_holds`

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use l7r_records::features::archive::plan_parts;
use l7r_records::features::task_view;

use super::sections::re;

mod deferral;
mod perf_line;
pub(super) mod task_line;
use crate::checks::{figure_pattern, one_shot_pattern};
pub(super) use deferral::none_open;

// The red exit the hint quotes is the template's own, so that the two cannot differ.
use super::template::RED_EXIT as RED_EXIT_HINT;

static GM: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bthe GM(?:'s)?\b"));
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"[a-z0-9]+"));
static CODE_SPAN: LazyLock<Regex> = LazyLock::new(|| re(r"`[^`\n]*`"));
static ITEM4: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?ms)^4\. \*\*.*?(?=^\d+\. \*\*|^#|^<!--|\z)"));
static SPAN: LazyLock<Regex> = LazyLock::new(|| re(r"`([^`\n]*)`"));
// Dates, a range's short end too ("2026-12-10 to 12-16"), and ids. An id is read whole - a task with its feature's number ("489 T22",
// "486-T06"), a feature's name ("477-lane-builder-followups"), a run's stamp - or its digits would be left standing as a number.
static NOT_A_FIGURE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b\d{8}T\d{6}Z?\b|\b\d{3}(?:\s+|-)[ST]\d+[a-z]?\b|\b\d{3}(?:-[A-Za-z]\w*){2,}|\b\d{4}-\d\d-\d\d(?:T\d\d:\d\d(?::\d\d)?Z?|\s+(?:to|and)\s+\d\d-\d\d)?\b|\b\d\d:\d\d(?::\d\d)?Z?\b|\b(?:FR|SC)-\d+[a-z]?\b|\b[STDA]\d+[a-z]?\b|\b0\d{3}\b",
    )
});
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:round|rounds|seed|seeds|hour|amendment|item|items|change|wave|batch|step|task|feature|proposal|part|tier|version|line|group)\s+\d+(?:\s*(?:-|and|to)\s*\d+)?\b",
    )
});
// A sentence's label: `measured <YYYY-MM-DD> (<method>)`, its parts together (asked for anywhere in the sentence, "the run of
// 2026-12-01 measured 40 s (slower than before)" would pass with no method), or an `m:` key. They are two plain searches and no single
// pattern of lookaheads: greedy lookaheads anchored at the start run out of `fancy_regex`'s fixed backtracking stack on a sentence near
// a megabyte and so answer "no label" in error, while each search here is linear and keeps no stack.
static MEASURED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bmeasured\s+20\d\d-\d\d-\d\d\s*\(\s*[^\s)]"));
static M_KEY: LazyLock<Regex> = LazyLock::new(|| re(r"\bm:[\w.-]+"));

// Whether a sentence carries a measurement's label (see [`MEASURED`]); a search that errs counts as no label.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.figures_labeled`
fn has_label(sentence: &str) -> bool {
    let hit = |p: &Regex| p.is_match(sentence).unwrap_or(false);
    hit(&MEASURED) || hit(&M_KEY)
}
// THE SECTION'S OWN LABEL: a paragraph opening `**Figures.**` says once how the section's figures were got, so no sentence owes a label of its
// own. It takes a measurement's label or an observation's, never a decision's (`GUESS`), which would pass every figure and name no method.
static FIGURES: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^\*\*Figures\.\*\*[ \t]+[^\n]*(?:\n[^\n#][^\n]*)*"));
static OBSERVED_BY: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bobserved\s+20\d\d-\d\d-\d\d,\s+method:\s*[^\s<]"));
// What a refusal for a label opens with, and what `make plan-section` tells before a section is written.
pub(super) const ONCE: &str = "one line in the section labels all its figures and counts: `**Figures.** measured <YYYY-MM-DD> (<method>)`; one got another way keeps a label of its own";

// The paragraph that labels all of `section`'s figures, or None where it has none or it says no method.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.section_labeled_once`
pub(super) fn figures_line(section: &str) -> Option<&str> {
    let said = FIGURES.find(section).ok().flatten()?.as_str();
    let named = has_label(said) || OBSERVED_BY.is_match(said).unwrap_or(false);
    named.then_some(said)
}

static COMMAND_SPAN: LazyLock<Regex> = LazyLock::new(|| re(r"/|::|=|\bmake "));
static SPLIT4: LazyLock<Regex> = LazyLock::new(|| re(r"(?<=\.)\s+|\n(?=\S)"));
static LEAD4: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*4\."));
// A count spelled as a word ("moved five captions") is a figure too; it is read where a counted noun follows it (`COUNT`), as a numeral
// is. "one" is left out: it names far more often than it counts ("one label", "one landing"). Item 4's any-number rule does not take
// the words, since nearly all of those it would add name ("the three checks", "the two places").
const NUMBER_WORDS: &str = r"(?i:two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety|hundred|hundreds|thousand|thousands|dozen|dozens)";
// A number in words as it is written whole, hyphens and all ("twenty-five").
static NUMBER_IN_WORDS: LazyLock<String> = LazyLock::new(|| {
    format!("(?:(?i:one)-)?{NUMBER_WORDS}(?:-(?i:and-)?(?:(?i:one)|{NUMBER_WORDS}))*")
});
// Any number is a figure in item 4, joined to a letter or a hyphen too ("30s", "a 10-minute run", "70k"); an ordinal ("2nd") and a
// commit's hash name, and measure nothing.
static BARE_FIGURE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?<![\w-])(?!\d+(?:st|nd|rd|th)\b)(?!\d+[a-f][0-9a-f]*\b(?<=[0-9a-f]{7}))\d")
});
// A multiple is a figure with a unit, `x` ("704x its derived budget"); "100x-4,400x" is two. Written close (`704x`): a spaced `2 x 3`
// is arithmetic or a size. A rule's multiple ("past 2x", "more than 2x", "the 2x rule") states a limit, not a measurement, and is
// no figure here (see [`MULTIPLE_RULE`]); one after a bare "to" is what a thing came to, a figure ("rose to 704x").
static MULTIPLE: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\w.])\d[\d,]*(?:\.\d+)?[x×](?!\w)"));
static MULTIPLE_RULE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:over|under|at most|at least|past|beyond|exceeds?|up to|within|than)\s+\d[\d,]*(?:\.\d+)?[x×](?!\w)|\d[\d,]*(?:\.\d+)?[x×]\s+(?:rule|leeway|cap|ceiling|limit|raise)\b",
    )
});
// A rounded figure with a unit, "20-odd minutes", is a figure too, which the shared figure pattern does not see: it asks a numeral right
// before its unit.
static ODD: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?<![\w.-])\d[\d,]*-odd\s+(?:seconds?|minutes?|hours?|days?|s|ms|min|KB|MB|GB|KiB|MiB|GiB)\b",
    )
});
static FENCE: LazyLock<Regex> = LazyLock::new(|| re(r"(?ms)^```.*?^```"));
static SPLIT_UNIT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?<=[.;])\s+|\n\s*\n|\n(?=\s*(?:[-*] |\d+\. |#|\|))"));
// A decided figure's labels, a rendering decision's among them, and a source's verdict in a research-record plan.
static DECISION_LABEL: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:GUESS|CONVENTION|DEVIATION|UNRESEARCHED|ACCURATE|HISTORICALLY ACCURATE|ATTESTED|SILENT)\b|this project's arithmetic|research/questions/|\bknob\b|\bR\d+\b",
    )
});
// A rule stated as a figure, which measures nothing: the coverage floor.
static RULE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b100\s*%\s+(?:code\s+|line\s+)?coverage\b"));
static APPROACH_HEAD: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^### ([ST]\d+[a-z]?(?:,\s*[ST]\d+[a-z]?)*) Approach\b.*$"));
static HEADING_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#.*$"));
// A bundle's heading lists every task of its block, as [`APPROACH_HEAD`] reads it.
static APPROACH_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^#{2,4}\s+[ST]\d+[a-z]?(?:,\s*[ST]\d+[a-z]?)*\s+(?:Approach|part B)\b")
});
static NEXT_23: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^#{2,3} "));
static ITEM6: LazyLock<Regex> = LazyLock::new(|| re(r"(?ms)^6\.\s.*?(?=^\d+\.\s|\z)"));
static OPEN_TASK: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[ \] ([ST]\d+[a-z]?)\b"));

fn folded(text: &str) -> String {
    let lower = text.to_lowercase();
    let words: Vec<&str> = WORD
        .find_iter(&lower)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .collect();
    format!(" {} ", words.join(" "))
}

fn split_on<'t>(pattern: &Regex, text: &'t str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut at = 0;
    for gap in pattern.find_iter(text).map_while(Result::ok) {
        out.push(&text[at..gap.start()]);
        at = gap.end();
    }
    out.push(&text[at..]);
    out
}

// Where `part`, a slice of `whole`, starts in it, and where it ends with its surrounding whitespace trimmed.
fn trimmed_span(whole: &str, part: &str) -> (usize, usize) {
    let at = part.as_ptr() as usize - whole.as_ptr() as usize;
    let lead = part.len() - part.trim_start().len();
    (at + lead, at + part.trim_end().len().max(lead))
}

// A text a pattern rewrote, with the way back to the original's offsets: each check reads the rewritten text, and a finding's place is
// mapped back, so that every finding is named by its own line.
struct Rewritten {
    text: String,
    // (the end of a replacement in the new text, the end of what it replaced in the original), in order.
    marks: Vec<(usize, usize)>,
}

impl Rewritten {
    fn new(pattern: &Regex, text: &str, with: impl Fn(&Captures<'_>) -> String) -> Self {
        let (mut out, mut marks, mut last) = (String::new(), Vec::new(), 0);
        for c in pattern.captures_iter(text).map_while(Result::ok) {
            let whole = c.get(0).map_or((last, last), |g| (g.start(), g.end()));
            out.push_str(&text[last..whole.0]);
            out.push_str(&with(&c));
            marks.push((out.len(), whole.1));
            last = whole.1;
        }
        out.push_str(&text[last..]);
        Self { text: out, marks }
    }

    // The original offset of `at`, an offset of the rewritten text outside a replacement.
    fn original(&self, at: usize) -> usize {
        self.marks
            .iter()
            .rev()
            .find(|(new, _)| *new <= at)
            .map_or(at, |(new, old)| at - new + old)
    }

    // `part`'s span (see [`trimmed_span`]) in the original.
    fn span(&self, part: &str) -> (usize, usize) {
        let (a, b) = trimmed_span(&self.text, part);
        (self.original(a), self.original(b))
    }
}

// What a lint rule found: its kind, its span in the section, and the words shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Finding {
    kind: Kind,
    pub(super) start: usize,
    end: usize,
    text: String,
}

// The lint's rules, in the order they are reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    GmQuote,
    // The GM's words on the task's own line of tasks.md that request.md does not hold.
    TaskLine,
    Item4,
    UnitFigure,
    Differential,
    Count,
    RedExit,
    // A found-and-left deferral without its form.
    Deferral,
    // A deferral to a task not open when `make decide` judges it (the decision's half alone).
    DeferralClosed,
    // A fix of a class of defect with no labeled line on how every instance was found.
    ClassFix,
    // A "Performance work?" line that answers no and names a measurement.
    PerfLine,
    // A `Built here:` line naming no open task with an unfilled stub.
    BuiltHere,
    // A `Built here: T<n> - ` mid-line or indented, which no tick reads.
    BuiltHereMidLine,
}

impl Finding {
    // Whether it is a figure or a count with no label, which a small change owes none of.
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled`
    pub(super) fn label(&self) -> bool {
        matches!(self.kind, Kind::Item4 | Kind::UnitFigure | Kind::Count)
    }

    // Whether the section's `**Figures.**` line labels this finding; item 4 takes a measurement alone, there as in its own sentence.
    fn covered_by(&self, line: &str) -> bool {
        self.label() && (self.kind != Kind::Item4 || has_label(line))
    }

    // Whether `DEFER_FORM_OK` reaches this finding: the deferral's form, its task not open, and the class fix's line.
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.escape_kept`
    pub(super) fn deferral(&self) -> bool {
        matches!(
            self.kind,
            Kind::Deferral | Kind::DeferralClosed | Kind::ClassFix
        )
    }
}

// One sentence's words as a finding shows them: its whitespace collapsed, at most 160 characters.
fn shown(sentence: &str) -> String {
    sentence
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(160)
        .collect()
}

// Each double-quoted span that follows "the GM" within the same sentence, with its offset; a code span names words, it quotes no one.
// The sentence ends at `.`, `!` or `?` before a space or a line's end, or at a blank line - so a bullet list with no blank line and
// no full stop is one sentence, and a quote in a later bullet is read as the GM's (the unit the refusal states).
// A mention inside a quotation attributes nothing. The marks before it are counted from its paragraph's start and not its line's, since
// a quotation wraps over line breaks, and its closing mark on the next line would be taken for an opening one.
// A quote two mentions of him reach is one, known by its offset; the same words quoted again are another.
fn gm_quotes(section: &str) -> Vec<(usize, String)> {
    let masked = CODE_SPAN
        .replace_all(section, |c: &Captures<'_>| " ".repeat(c[0].len()))
        .into_owned();
    let bytes = masked.as_bytes();
    let mut out: Vec<(usize, String)> = Vec::new();
    for m in GM.find_iter(&masked).map_while(Result::ok) {
        let paragraph = masked[..m.start()].rfind("\n\n").map_or(0, |p| p + 2);
        if masked[paragraph..m.start()].matches('"').count() % 2 == 1 {
            continue;
        }
        let (mut i, mut quoting, mut start) = (m.end(), false, 0);
        while i < bytes.len() {
            let next = bytes.get(i + 1).copied();
            let ch = bytes[i];
            if ch == b'"' {
                if quoting && !out.iter().any(|(at, _)| *at == start) {
                    out.push((start, section[start..i].to_owned()));
                }
                start = i + 1;
                quoting = !quoting;
            } else if !quoting
                && ((ch == b'\n' && matches!(next, Some(b'\n') | None))
                    || (matches!(ch, b'.' | b'!' | b'?')
                        && matches!(next, Some(b' ' | b'\n') | None)))
            {
                break;
            }
            i += 1;
        }
    }
    out
}

// The GM quotes whose words, folded, are not a run in the request folded the same way - every length, no escape.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.gm_words_held`
fn gm_quotes_missing(section: &str, request: &str) -> Vec<(usize, String)> {
    let req = folded(request);
    gm_quotes(section)
        .into_iter()
        .filter(|(_, q)| absent(q, &req))
        .collect()
}

// Whether a quote's words are missing from the request, `req` folded: each piece between its ellipses is looked for as a run.
fn absent(quote: &str, req: &str) -> bool {
    let pieces = quote.split("...").flat_map(|p| p.split('\u{2026}'));
    !folded(quote).trim().is_empty()
        && !pieces
            .filter(|p| !folded(p).trim().is_empty())
            .all(|p| req.contains(&folded(p)))
}

// Every figure an Approach item 4 states whose own sentence carries no label: (its span, its sentence). Every item 4 of the section is
// read, since a section holding a re-answered Approach block has two.
// An item 4 is an Approach block's (part A or B) or stands under no heading; a performance checklist's item 4, whose block says it
// prompts and never gates, is not read.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.figures_labeled`
fn unlabeled_figure(section: &str) -> Vec<((usize, usize), String)> {
    ITEM4
        .find_iter(section)
        .map_while(Result::ok)
        .filter(|item| {
            HEADING_LINE
                .find_iter(&section[..item.start()])
                .map_while(Result::ok)
                .last()
                .is_none_or(|h| APPROACH_BLOCK.is_match(h.as_str()).unwrap_or(false))
        })
        .flat_map(|item| unlabeled_in_item(item.start(), item.as_str()))
        .collect()
}

// One item 4's figures with no label in their sentence, placed in the section by the item's offset `at`.
fn unlabeled_in_item(at: usize, item: &str) -> Vec<((usize, usize), String)> {
    let spaced = Rewritten::new(&SPAN, item, |c: &Captures<'_>| {
        if COMMAND_SPAN.is_match(&c[1]).unwrap_or(false) {
            " ".to_owned()
        } else {
            c[1].to_owned()
        }
    });
    let mut out = Vec::new();
    for sentence in split_on(&SPLIT4, &spaced.text) {
        let lead = LEAD4.replace(sentence, " ");
        let bare = NOT_A_FIGURE.replace_all(&lead, " ");
        let bare = NAMED.replace_all(&bare, " ");
        if BARE_FIGURE.is_match(&bare).unwrap_or(false) && !has_label(sentence) {
            let (a, b) = spaced.span(sentence);
            out.push((
                (at + a, at + b),
                sentence.trim().chars().take(160).collect(),
            ));
        }
    }
    out
}

// Every sentence anywhere in the section stating a figure with a unit and carrying no label.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.figures_labeled`
fn unlabeled_unit_figure(section: &str) -> Vec<((usize, usize), String)> {
    let text = Rewritten::new(&FENCE, section, |_| " ".to_owned());
    let mut out = Vec::new();
    for sentence in split_on(&SPLIT_UNIT, &text.text) {
        let bare = SPAN.replace_all(sentence, " ");
        let bare = NOT_A_FIGURE.replace_all(&bare, " ");
        let bare = RULE.replace_all(&bare, " ");
        let labeled = has_label(sentence)
            || [one_shot_pattern(), &*DECISION_LABEL]
                .iter()
                .any(|p| p.is_match(sentence).unwrap_or(false));
        let multiple = MULTIPLE
            .is_match(&MULTIPLE_RULE.replace_all(&bare, " "))
            .unwrap_or(false);
        let odd = ODD.is_match(&bare).unwrap_or(false);
        if (figure_pattern().is_match(&bare).unwrap_or(false) || multiple || odd) && !labeled {
            out.push((text.span(sentence), shown(sentence)));
        }
    }
    out
}

// A word that describes a count's noun: never one that ends the count's phrase, after which the noun is another's ("two in tests"), a
// unit ("12 ft test"), nor a plural, which is itself what is counted ("three queues run").
const DESCRIBING: &str = r"(?!(?i:a|about|across|after|an|and|are|as|at|before|beside|between|but|by|can|each|every|for|from|had|has|have|if|in|into|is|it|its|no|not|of|on|one|or|over|per|since|so|than|that|the|their|then|these|this|those|through|to|under|until|was|were|when|where|which|while|who|whose|will|with|without|s|ms|min|h|m|km|ft|px)(?![\w-]))(?![\w-]*[^\Wsu]s(?![\w-]))[A-Za-z][\w-]*";
// A COUNT is a figure too: "(183, 98 and 57 lines)", "1,261 cases", "70k tokens", its numeral taking a `k`, `K` or `M`. The nouns are what
// this project's plans count by measuring; the plan's own parts ("14 decisions", "two tasks", "11 recipes") name, not measure, and stay
// out. Up to two words may describe the noun ("183 changed lines", "25 failing tests"), as `DESCRIBING` reads them.
static COUNT: LazyLock<Regex> = LazyLock::new(|| {
    let words = &*NUMBER_IN_WORDS;
    re(&format!(
        r"(?:(?<![\w.-])\d[\d,]*(?:\.\d+)?[kKM]?|(?<![\w-]){words})(?:\s*|(?<!,)(?:\s+{DESCRIBING}){{1,2}}\s+)(?:captions?|lines?|cases?|files?|pages?|calls?|callers?|crates?|suites?|tests?|rows?|keys?|entries|entry|findings?|differences?|mismatches?|runs?|sites?|commits?|bytes?|KB|KiB|tokens?|questions?|sources?|modules?|functions?|mutations?|outputs?|hits?|fragments?|footnotes?|URLs?|domains?|processes|process|invocations?)(?![\w-])"
    ))
});
// A count is split into sentences only, where a unit figure is split at ";" too: on plans already reviewed, most counts the ";" split
// flagged were ones their reviews had passed, while each that the sentence split flagged was one no label reached.
static SPLIT_SENTENCE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?<=\.)\s+|\n\s*\n|\n(?=\s*(?:[-*] |\d+\. |#|\|))"));
// A rule's threshold ("no file over 1,000 lines") states a limit, not a measurement. Its numeral reads what COUNT's does, the decimal
// and the `k`/`M` suffix, or "past 300k tokens" would be a count and no threshold.
static THRESHOLD: LazyLock<Regex> = LazyLock::new(|| {
    let words = &*NUMBER_IN_WORDS;
    re(&format!(
        r"(?i)\b(?:over|under|at most|at least|past|beyond|exceeds?|up to)\s+(?:\d[\d,]*(?:\.\d+)?[km]?|{words})\s+[a-z]+"
    ))
});

// Every sentence stating a count with no label.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.figures_labeled`
fn unlabeled_count(section: &str) -> Vec<((usize, usize), String)> {
    let text = Rewritten::new(&FENCE, section, |_| " ".to_owned());
    let mut out = Vec::new();
    // split outside code spans: a method span such as `wc -l a. b` holds what reads as a sentence's end and would cut the count from its label
    for sentence in sentences_outside_spans(&SPLIT_SENTENCE, &text.text) {
        let bare = SPAN.replace_all(sentence, " ");
        let bare = NOT_A_FIGURE.replace_all(&bare, " ");
        let bare = THRESHOLD.replace_all(&bare, " ");
        let labeled = has_label(sentence)
            || [one_shot_pattern(), &*DECISION_LABEL]
                .iter()
                .any(|p| p.is_match(sentence).unwrap_or(false));
        if COUNT.is_match(&bare).unwrap_or(false) && !labeled {
            out.push((text.span(sentence), shown(sentence)));
        }
    }
    out
}

// A DIFFERENTIAL'S CASE COUNT CITES THE RUNNER'S VERIFY REPORT: the runner reruns only the sides whose key moved, and a declaration of
// what a case exercises can be too narrow, so the count a plan reports is the one `make diff-run ... VERIFY=1` wrote - every case's new
// side rerun against the kept old sides, its report's path carrying `diff-run-verify`. An incremental report's path does not, nor does a
// hand-written loop's results file, so a port whose comparison ran outside the runner cannot reach its review with that figure. The
// citation is looked for in the raw sentence, since the path stands in a code span; the count with its code spans read as words and up to
// three words before its noun ("1,261 `cmd` and `sources` cases").
static CASE_COUNT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(?<![\w.-])\d[\d,]*\s+(?:\S+\s+){0,3}?cases?\b"));
static DIFFERENTIAL: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bdifferentials?\b|\bsame\s+outputs\b"));
static VERIFY_REPORT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)diff-run-verify[^\s`)]*\.json"));

// `text`'s sentences, split where `pattern` matches outside a code span: a cited command such as `make diff-run ... VERIFY=1` holds a
// period and a space inside its span, which a plain split would take for a sentence's end, leaving the count without its citation.
fn sentences_outside_spans<'t>(pattern: &Regex, text: &'t str) -> Vec<&'t str> {
    let masked = CODE_SPAN
        .replace_all(text, |c: &Captures<'_>| "x".repeat(c[0].len()))
        .into_owned();
    let mut out = Vec::new();
    let mut at = 0;
    for gap in pattern.find_iter(&masked).map_while(Result::ok) {
        out.push(&text[at..gap.start()]);
        at = gap.end();
    }
    out.push(&text[at..]);
    out
}

// Every sentence stating a differential's case count that cites no runner verify report.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.differential_cited`
fn uncited_differential(section: &str) -> Vec<((usize, usize), String)> {
    let text = Rewritten::new(&FENCE, section, |_| " ".to_owned());
    let mut out = Vec::new();
    for sentence in sentences_outside_spans(&SPLIT_SENTENCE, &text.text) {
        let words = SPAN.replace_all(sentence, "$1");
        let words = NOT_A_FIGURE.replace_all(&words, " ");
        if CASE_COUNT.is_match(&words).unwrap_or(false)
            && DIFFERENTIAL.is_match(sentence).unwrap_or(false)
            && !VERIFY_REPORT.is_match(sentence).unwrap_or(false)
        {
            out.push((text.span(sentence), shown(sentence)));
        }
    }
    out
}

// The first task whose approach block's item 6 routes no red result through `make arbiter-ask` or `make budget-change`, or "".
#[cfg(test)]
fn missing_red_exit(section: &str) -> String {
    missing_red_exits(section)
        .into_iter()
        .next()
        .map_or_else(String::new, |(_, t)| t)
}

// Every task whose approach block's item 6 routes no red result through `make arbiter-ask` or `make budget-change`, with its block
// heading's offset. A block with no item 6 is not named: a tooling task is not asked it, and the approach gate asks it of any other.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.red_exit_routed`
fn missing_red_exits(section: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for c in APPROACH_HEAD.captures_iter(section).map_while(Result::ok) {
        let rest = &section[c.get(0).map_or(0, |g| g.end())..];
        let block = NEXT_23
            .find(rest)
            .ok()
            .flatten()
            .map_or(rest, |n| &rest[..n.start()]);
        let unrouted = ITEM6.find(block).ok().flatten().is_some_and(|m| {
            !m.as_str().contains("make arbiter-ask") && !m.as_str().contains("make budget-change")
        });
        if unrouted {
            out.push((c.get(0).map_or(0, |g| g.start()), c[1].to_owned()));
        }
    }
    out
}

// Whether some approach block of `section` routes no red result through `make arbiter-ask` or `make budget-change`: `make
// task-add`'s warning on a SECTION= file, read as `make decide` and `make plan-delta` read it.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.red_exit_routed`
#[must_use]
pub fn red_exit_unrouted(section: &str) -> bool {
    !missing_red_exits(section).is_empty()
}

// In a plan whose tasks owe approach blocks, each open task with no `### Txx Approach` block in the plan or plan-done.md; a bundle's
// block, `### T01, T02 Approach`, covers every task its heading lists. Only a task with a section of its own (a heading opening with its
// id, or a bundle's listing it) owes one here: past review-tier `builder` `make task-add` files no section, and such a task owes its
// block when its section is written, at its own `make decide` (`approach.rs`). Asked of those tasks too, every builder's
// `make plan-delta` would be refused for tasks that are none of its own.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.block_owed`
fn tasks_without_approach(spec_dir: &Path, plan: &str) -> Vec<String> {
    let done = super::once::plan_done(spec_dir);
    let joined = format!("{plan}\n{done}");
    let any = APPROACH_HEAD
        .is_match(&format!("{plan}{done}"))
        .unwrap_or(false);
    if !plan.contains("**Approach checklist**:") && !any {
        return Vec::new();
    }
    let tasks = super::once::text(&spec_dir.join("tasks.md"));
    let have: Vec<String> = APPROACH_HEAD
        .captures_iter(&joined)
        .map_while(Result::ok)
        .flat_map(|c| {
            c[1].split(',')
                .map(|t| t.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    let headed: Vec<&str> = l7r_os::plan_text::HEAD
        .captures_iter(&joined)
        .map_while(Result::ok)
        .filter_map(|c| c.get(2))
        .flat_map(|t| l7r_os::plan_text::leading_tasks(t.as_str()))
        .collect();
    // a task whose procedure replaces the plan review writes no Approach block
    let replaced = super::procedure::replacing_in(spec_dir).tasks;
    OPEN_TASK
        .captures_iter(&tasks)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .filter(|t| !have.contains(t) && headed.contains(&t.as_str()))
        .filter(|t| !replaced.contains_key(t))
        .collect()
}

// Every finding of the section, rule by rule ([`render`] puts the rules in the order they are reported). Each rule runs to the section's
// end, so that one run shows all there is to mend. A label rule's finding is dropped only where an earlier label rule found the very same
// span, since the one label clears both; a span inside a longer one stays, its own label owed.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.all_at_once`
pub(super) fn findings(spec_dir: &Path, section: &str) -> Vec<Finding> {
    let mut out = own_findings(spec_dir, section);
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.section_labeled_once`
    if let Some(line) = figures_line(section) {
        out.retain(|f| !f.covered_by(line));
    }
    out
}

// Every finding of `section` as if it had no `**Figures.**` line.
fn own_findings(spec_dir: &Path, section: &str) -> Vec<Finding> {
    // the question lists' own words are not the section's
    let section = &super::questions::unasked(section);
    let req = super::request::of(spec_dir, &[section]);
    let mut out: Vec<Finding> = gm_quotes_missing(section, &req)
        .into_iter()
        .map(|(at, q)| Finding {
            kind: Kind::GmQuote,
            start: at,
            end: at + q.len(),
            text: format!("\"{}\"", q.trim().chars().take(160).collect::<String>()),
        })
        .collect();
    let labeled = [
        (Kind::Item4, unlabeled_figure(section)),
        (Kind::UnitFigure, unlabeled_unit_figure(section)),
        (Kind::Differential, uncited_differential(section)),
        (Kind::Count, unlabeled_count(section)),
    ];
    for (kind, found) in labeled {
        for ((start, end), text) in found {
            let label_kinds = [Kind::Item4, Kind::UnitFigure, Kind::Count];
            let cleared = label_kinds.contains(&kind)
                && out
                    .iter()
                    .any(|f| label_kinds.contains(&f.kind) && (f.start, f.end) == (start, end));
            if !cleared {
                out.push(Finding {
                    kind,
                    start,
                    end,
                    text,
                });
            }
        }
    }
    let boxes = deferral::boxes(spec_dir);
    for (kind, found) in [
        (Kind::Deferral, deferral::unformed(section, &boxes)),
        (Kind::ClassFix, deferral::class_unlabeled(section)),
    ] {
        out.extend(found.into_iter().map(|((start, end), text)| Finding {
            kind,
            start,
            end,
            text,
        }));
    }
    out.extend(
        missing_red_exits(section)
            .into_iter()
            .map(|(at, task)| Finding {
                kind: Kind::RedExit,
                start: at,
                end: at,
                text: task,
            }),
    );
    out
}

// What a rule's refusal says once, above its findings: what is wrong, the fix, and the unit the rule reads with where its label
// must sit, since that unit is what surprises an author.
fn told(kind: Kind) -> String {
    match kind {
        Kind::GmQuote => "the section quotes the GM with words request.md does not hold - add the GM's words to request.md verbatim (a standalone task's: to its file, above its section), or correct the quote (feature 385 T84). The unit: a double-quoted span is read as the GM's when it follows \"the GM\" before that sentence ends - `.`, `!` or `?` then a space or a line break - or the paragraph does, at a blank line; a bullet list with no blank line between its items is one paragraph, so a bullet naming the GM with no full stop runs on into the next bullets' quotes: end that bullet with a full stop where the quote is not his".to_owned(),
        Kind::TaskLine => format!("the task's own line of tasks.md quotes the GM with words request.md does not hold - a plan review judges the section against his words in request.md and never reads tasks.md, so it comes back NOT-REVIEWABLE, a round spent (feature 451 T308): append his words verbatim to request.md under `## <YYYY-MM-DD>: <what they are about> (<feature number> T<n>)`, an ellipsis where the task line cuts them, or correct the task line. The unit: a quoted span of {} words or more, in single or double quotes, that follows \"the GM\" on the task's box line of tasks.md - a single quote opens within {} characters of \"the GM\" or of the quote before it and closes at a `'` no letter follows; each piece between its ellipses is looked for in request.md, case and punctuation aside", task_line::MIN_WORDS, task_line::REACH),
        Kind::Item4 => format!("Approach item 4 states a figure whose sentence carries no `measured <YYYY-MM-DD> (<method>)` or `m:<key>` - {ONCE} - or label it where it stands (feature 385 T86). The unit: item 4 of every Approach block (part A or B) in the section, each from its `4. **` line to the next numbered bold item or heading, cut into sentences after each `.` and whitespace (a space or a line break) and at each line that starts in column one (an unindented wrapped line starts a new sentence); the label sits in the figure's own sentence, and only those two forms count here - `observed <YYYY-MM-DD>, method: ...` and a research label, which pass elsewhere in the section, do not pass in item 4"),
        Kind::UnitFigure => format!("a figure with a unit whose sentence carries no label (a multiple, `704x`, is one: feature 449 T203) - {ONCE} - or a measurement `measured <YYYY-MM-DD> (<method>)`, `observed <YYYY-MM-DD>, method: ...` or `m:<key>`; a decided size its research label (GUESS, CONVENTION, ...), its page or its knob - label it where it stands (feature 430 D5). The unit: the clause - a sentence is cut after each `.` or `;` and whitespace (a space or a line break), even inside a code span, at a blank line, and where a bullet, a numbered item, a heading or a table row starts (a fenced block is skipped), so a label at a sentence's end does not cover a figure in a clause before its `;`: label each clause, or join them with a comma"),
        Kind::Differential => "a differential's case count that cites no verify report - run `make diff-run CASES=<cases file> VERIFY=1` (every case's new side rerun against the kept old sides) and cite the report it writes, `<cases>.diff-run/reports/diff-run-verify-<UTC>.json`, in the sentence beside its label, as in \"16 cases, 0 differing (measured 2026-11-16 (`make diff-run ... VERIFY=1`, `t161/cases.diff-run/reports/diff-run-verify-20261116T120000Z.json`))\"; a hand-written loop's or an incremental run's count does not stand (feature 449 T161). The unit: the sentence, cut after a `.` and whitespace (a space or a line break) outside a code span, at a blank line, and where a bullet, a numbered item, a heading or a table row starts".to_owned(),
        Kind::Count => format!("a count whose sentence carries no label (a numeral or a word, `183 lines` or `five captions`: feature 449 T203) - {ONCE} - or `observed <YYYY-MM-DD>, method: ...`, `measured <YYYY-MM-DD> (<method>)` or `m:<key>`; re-read it from the run's own record after the last edit (T145's forwarders were 198 and 66 lines, reported 183 and 57) and label it where it stands (feature 449 T159). The unit: the sentence, cut after a `.` and whitespace (a space or a line break) outside a code span, at a blank line, and where a bullet, a numbered item, a heading or a table row starts - not at `;`, so one label anywhere in the sentence covers it"),
        Kind::RedExit => format!("an approach block's item 6 routes no red result through `make arbiter-ask` - give it D35's red exit, as `make task-add`'s template words it (feature 430 D5): \"{RED_EXIT_HINT}\" The unit: item 6 of each `### Txx Approach` block, to the next numbered item or heading; the task of each block"),
        Kind::Deferral => "a found-and-left item defers a defect without its form - fix it in this task by default; an item fixed here says `fixed here`, one that is not a defect says `not a defect` (docs/process/feature-work/part-2.md); a deferral states `Not fixed here: <why>`, `filed as T<n>` (a box of tasks.md, `make task-add`) and `lands before T<m>` (another open task), a task of another feature written with its number (`filed as 489 T16`, a box of feature 489's tasks.md, 489 T22), as \"Not fixed here: it is in the wells stage, outside this task's files. Filed as T32; lands before T22.\" (feature 451 T17, D15). The unit: each `- ` item of the `**Found and left?**` answer, to the next item or bold line; an answer with no list is one item. Taken for a reason: `make decide ... DEFER_FORM_OK=\"<reason>\"`, recorded".to_owned(),
        Kind::DeferralClosed => "a found-and-left deferral names a task that is not open - a ticked box or an entry of tasks-done.md defers to nothing: file it as an open task (`make task-add`) and order it before an open one (feature 451 T17, D15). Judged once, at `make decide`; `make plan-delta` asks only that the ids are filed. Taken for a reason: `make decide ... DEFER_FORM_OK=\"<reason>\"`, recorded".to_owned(),
        Kind::BuiltHere => "a `Built here: T<n> - <what>` line names a task that cannot close as built inside this section (feature 451 T307 part 2): its landing ticks T<n> `built inside` this task and removes T<n>'s plan stub, so the line must name an OPEN box of tasks.md that no other builder's tree holds and whose plan section is its unfilled stub (or none) - or, decided again, a box already ticked built inside this task. The unit: each line opening `Built here: ` (or `- Built here: `, or the bold field `- **Built here**: `) followed by a task id, ` - ` and what was built".to_owned(),
        Kind::BuiltHereMidLine => "a `Built here: T<n> - <what>` stands mid-line or indented, not at a line's start, so no tick reads it (477 T466: 477 T424's section named T437 so, and T437's tick found no host and was refused for its unfilled stub) - put it on a line of its own, `Built here: T<n> - <what>` (or `- Built here: ...`, or the bold field `- **Built here**: ...`), where it is judged as one; a mention that claims nothing goes in a code span. The unit: each `Built here: T<n> - ` (or `**Built here**: T<n> - `) outside a code span whose line holds anything before it but `- `".to_owned(),
        Kind::ClassFix =>"a fix of a class of defect (every writer, every form, every file of a kind, each of the ..., all the ...) with no line on how every instance was found - add `observed <YYYY-MM-DD>, method: <how every instance was found>` (or `measured <YYYY-MM-DD> (<method>)`) to it (feature 451 T17, D15). The unit: each `**Found and left?**` item, and item 12 (`Before any fix`) of each Approach block. Taken for a reason: `make decide ... DEFER_FORM_OK=\"<reason>\"`, recorded".to_owned(),
        Kind::PerfLine => format!("the section's `**Performance work?**` line answers no and names a measurement - a task that measures where time goes IS performance work for the ordering (451 FR-013's measurement clause: a measurement task counts, the GM 2026-11-20), and a plan review blocks a round on the no (five did, 2026-11-26/27; feature 451 T410). Write: \"{}\" - and tag the task's box `[perf]`. The unit: each line that opens `**Performance work?**`, refused where its answer's first word is `no` and the line holds the word `measurement`; a task that measures nothing about where time goes says so without that word", perf_line::WRITE),
    }
}

// The findings and the section-level refusals as one report: how many, then each rule's words once and its findings beneath, each
// with the place `place` names for its offset - as `make done` reports every failure together. "" when there is nothing.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.all_at_once`
pub(super) fn render(
    found: &[Finding],
    place: &dyn Fn(usize) -> String,
    more: &[String],
) -> String {
    let total = found.len() + more.len();
    if total == 0 {
        return String::new();
    }
    let mut text = format!(
        "{total} finding{} - every one of the section's, reported together: fix them all, then run it once more",
        if total == 1 { "" } else { "s" }
    );
    let mut n = 0;
    for kind in [
        Kind::GmQuote,
        Kind::TaskLine,
        Kind::Item4,
        Kind::UnitFigure,
        Kind::Differential,
        Kind::Count,
        Kind::RedExit,
        Kind::Deferral,
        Kind::DeferralClosed,
        Kind::ClassFix,
        Kind::PerfLine,
        Kind::BuiltHere,
        Kind::BuiltHereMidLine,
    ] {
        let mut of: Vec<&Finding> = found.iter().filter(|f| f.kind == kind).collect();
        if of.is_empty() {
            continue;
        }
        of.sort_by_key(|f| f.start);
        n += 1;
        let _ = write!(text, "\n({n}) {}:", told(kind));
        for f in of {
            // a task line's fault stands in tasks.md or a part of it, and its words open with that place
            let _ = if kind == Kind::TaskLine {
                write!(text, "\n  {}", f.text)
            } else {
                write!(text, "\n  {}: {}", place(f.start), f.text)
            };
        }
    }
    for why in more {
        n += 1;
        let _ = write!(text, "\n({n}) {why}");
    }
    text
}

// The task id a block's heading opens with, or "".
fn block_task(body: &str) -> String {
    let title = body
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches('#')
        .trim();
    l7r_os::plan_text::leading_task(title)
        .unwrap_or("")
        .to_owned()
}

// The 1-based line of offset `at` in `text`.
pub(super) fn line_at(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].matches('\n').count() + 1
}

// The plan.md line of each line of `section` (0-based, in order): a section is the plan's slice from its heading, or, for a task
// with several headings of its own, those slices joined in the plan's order, so each line is found at or after the one before it.
pub(super) fn plan_lines(plan: &str, section: &str) -> Vec<usize> {
    if let Some(base) = plan.find(section) {
        let first = line_at(plan, base);
        return (0..section.split('\n').count())
            .map(|i| first + i)
            .collect();
    }
    let lines: Vec<&str> = plan.split('\n').collect();
    let mut cursor = 0;
    section
        .split('\n')
        .map(|line| {
            if let Some(j) = lines[cursor..].iter().position(|l| *l == line) {
                cursor += j + 1;
            }
            cursor.max(1)
        })
        .collect()
}

// What a review of the changed blocks `bodies` of `plan` is told of a `**Figures.**` line that labels them and stands in none of them.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.section_labeled_once`
pub(super) fn lines_elsewhere(plan: &str, bodies: &[&str]) -> String {
    let sections = super::sections::task_sections(plan);
    let tasks: std::collections::BTreeSet<String> = bodies.iter().map(|b| block_task(b)).collect();
    let lines = tasks.iter().filter_map(|task| {
        let line = figures_line(sections.get(task)?)?;
        let shown = bodies.iter().any(|b| b.contains(line));
        (!shown).then(|| format!("How {task}'s figures and counts were got, where a sentence does not say, by a line of its section outside these blocks: {line}\n\n"))
    });
    lines.collect()
}

// Every finding `make decide` makes of `section`, the plan of `tasks`: the lint's, the GM's words on each task's own line that
// request.md lacks, a "Performance work?" line answering no of a measurement, the deferrals to a task not open now, which only the
// moment of the decision can judge, and the `Built here:` lines that do not stand or that no tick reads.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.before_review`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.task_line_held`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.measurement_is_perf`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.deferral_open`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.built_here_stands`
pub(super) fn decide_findings(spec_dir: &Path, section: &str, tasks: &[String]) -> Vec<Finding> {
    let section = &super::questions::unasked(section);
    let mut out = findings(spec_dir, section);
    out.extend(
        task_line::missing(spec_dir, tasks)
            .into_iter()
            .map(|(at, task, quote)| Finding {
                kind: Kind::TaskLine,
                start: 0,
                end: 0,
                text: format!(
                    "{at}: {task}'s line: '{}'",
                    quote.trim().chars().take(160).collect::<String>()
                ),
            }),
    );
    out.extend(
        perf_line::measured_no(section)
            .into_iter()
            .map(|(start, text)| Finding {
                kind: Kind::PerfLine,
                start,
                end: start + text.len(),
                text,
            }),
    );
    let boxes = deferral::boxes(spec_dir);
    out.extend(
        deferral::closed(section, &boxes)
            .into_iter()
            .map(|((start, end), text)| Finding {
                kind: Kind::DeferralClosed,
                start,
                end,
                text,
            }),
    );
    out.extend(
        super::inside::decide_findings(spec_dir, section, tasks)
            .into_iter()
            .map(|((start, end), text)| Finding {
                kind: Kind::BuiltHere,
                start,
                end,
                text,
            }),
    );
    out.extend(
        super::inside::mid_line(section)
            .into_iter()
            .map(|((start, end), task, shown)| Finding {
                kind: Kind::BuiltHereMidLine,
                start,
                end,
                text: format!("{task} named mid-line: '{shown}'"),
            }),
    );
    out
}

// Where offset `at` of `plan`, `spec_dir`'s whole plan as read (`once::read`), stands, as a finding names it: `plan.md:<line>`, or a
// rolled-over plan's own file and line - a part's `plan/<part>.md:<line>`, or plan.md's line after the parts' list - or the task's own
// file where the section is one's (`tasks/F498.T06.md:<line>`) - never the line it has in the whole plan read with these inlined.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.all_at_once`
fn place(spec_dir: &Path, plan: &str, at: usize) -> String {
    let read = |rel: &str| l7r_base::held::read(&spec_dir.join(rel));
    let whole = plan_parts::SERIES.full_with(&read);
    let files = super::once::files(spec_dir);
    let base = task_view::apart(&whole, &files);
    let root = l7r_records::features::lookup::place_of(spec_dir).0;
    let in_file = task_view::place_in(&base, &files, at, |rel| {
        l7r_base::held::read(&root.join(rel)).unwrap_or_default()
    });
    let in_plan = task_view::place_apart(&whole, &files, at);
    match in_file.or_else(|| plan_parts::place_with(&read, in_plan)) {
        Some((file, line)) => format!("{file}:{line}"),
        None if in_plan == at => format!("plan.md:{}", line_at(plan, at)),
        None => format!("plan.md:{}", line_at(&whole, in_plan)),
    }
}

// The offset in `text` of its 1-based line `line` (its end where it has fewer).
fn line_start(text: &str, line: usize) -> usize {
    text.split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum()
}

// Why `make decide` refuses `task`'s section of `plan` (`spec_dir`'s whole plan), or "": every finding of `found` (see
// [`decide_findings`]), each placed by its plan line ([`place`]), and the approach gate's refusal, `more`, in the same report.
pub(super) fn decide_refusal(
    spec_dir: &Path,
    plan: &str,
    section: &str,
    found: &[Finding],
    more: Option<String>,
) -> String {
    let lines = plan_lines(plan, section);
    render(
        found,
        &|at| {
            let i = line_at(section, at) - 1;
            let line = lines.get(i).copied().unwrap_or(1);
            place(spec_dir, plan, line_start(plan, line))
        },
        &more.into_iter().collect::<Vec<_>>(),
    )
}

// Why `make decide` refuses this section, or "": every finding, each placed by its line in the section (the tests' form).
#[cfg(test)]
pub(super) fn refusal(spec_dir: &Path, section: &str) -> String {
    render(
        &findings(spec_dir, section),
        &|at| format!("line {}", line_at(section, at)),
        &[],
    )
}

// Why `make plan-delta` writes no bundle, or "" (a plan review is never dispatched on what a script can see): every finding of every
// changed block, each placed by its plan.md line, and the open tasks with no approach block, in one report. `bodies` are the blocks
// with their offsets in `plan`. A block's deferral findings are dropped where `excused` answers true for its task (the id its heading
// opens with, or ""): asked only of a block that has one, since its answer reads the guard log. The tasks whose work is a small
// change ([`super::small`]) owe no label and no approach block, and an open task is asked its approach block only where `decides`
// answers true for it.
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.before_review`
// PROCESS: `PLAN_LINTED_BEFORE_REVIEW.escape_kept`
pub(super) fn plan_refusal(
    spec_dir: &Path,
    plan: &str,
    bodies: &[(String, usize)],
    excused: &dyn Fn(&str) -> bool,
    decides: &dyn Fn(&str) -> bool,
) -> String {
    let small = super::small::tasks(&l7r_records::features::lookup::place_of(spec_dir).0, plan);
    let sections = super::sections::task_sections(plan);
    let mut found = Vec::new();
    for (body, offset) in bodies {
        let mut own = findings(spec_dir, body);
        if own.iter().any(Finding::deferral) && excused(&block_task(body)) {
            own.retain(|f| !f.deferral());
        }
        // a changed block need not hold its section's line
        // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.section_labeled_once`
        let whole = sections.get(&block_task(body));
        if let Some(line) = whole.and_then(|s| figures_line(s)) {
            own.retain(|f| !f.covered_by(line));
        }
        // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled`
        if small.contains(&block_task(body)) {
            own.retain(|f| !f.label());
        }
        found.extend(own.into_iter().map(|mut f| {
            f.start += offset;
            f
        }));
    }
    let mut missing = tasks_without_approach(spec_dir, plan);
    missing.retain(|t| decides(t) && !small.contains(t));
    let more: Vec<String> = if missing.is_empty() {
        Vec::new()
    } else {
        vec![format!("open tasks with no `### Txx Approach (checklist part A)` block in the plan - write one for each, `make task-add`'s template has the form (feature 430 D5):\n  {}", missing.join(", "))]
    };
    render(&found, &|at| place(spec_dir, plan, at), &more)
}

#[cfg(test)]
mod tests;
