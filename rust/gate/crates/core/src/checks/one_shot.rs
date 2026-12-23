// The one-shot observation's label and the clause it labels.

use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

use super::re;

// A one-shot observation's whole label, `observed <YYYY-MM-DD>, method: <how>` or its parts the other way round. The colon and
// a word of how are asked for, and no word may lead into `method:`, since a sentence that only uses the word ("observed
// 2026-12-01, the new method took 5 min") says nothing of how the figure was measured. The label may hold a semicolon and a
// line's wrap, never a sentence's end or the start of the next list item.
static ONE_SHOT_LABEL: LazyLock<Regex> = LazyLock::new(|| {
    let gap = r"(?:[^.!?\n]|[.!?](?!\s)|\n(?![ \t]*(?:[-*+]|\d+\.)\s))*?";
    let how = r"method:\s*[^\s.,;)]";
    let date = r"\bobserved \d{4}-\d{2}-\d{2}\b";
    re(&format!(
        r"(?i){date}(?:{gap}[^A-Za-z\s])?\s*{how}|(?<![A-Za-z]\s)\b{how}{gap}{date}"
    ))
});
// Where a figure's own sentence or clause ends: a sentence's stop, a semicolon, or the start of the next list item.
static CLAUSE_END: LazyLock<Regex> =
    LazyLock::new(|| re(r"[.!?;](?=\s)|\n(?=[ \t]*(?:[-*+]|\d+\.)\s)"));
static CODE_SPAN: LazyLock<Regex> = LazyLock::new(|| re(r"`[^`\n]*`"));

// `text` with every character of a backtick span made a backtick: a span names a figure or a label and asserts neither, while a
// label's `<how>` may be one (`method: `wc -l``), which a blank would hide.
#[must_use]
pub fn mask_spans(text: &str) -> String {
    CODE_SPAN
        .replace_all(text, |c: &Captures<'_>| "`".repeat(c[0].chars().count()))
        .into_owned()
}

// Each sentence or clause of `text` (a paragraph, its spans masked), with whether a one-shot label stands whole in it. No
// clause ends inside a label, so `(observed <date>; method: <how>)` labels the clause it closes. THE ONE READING OF THE LABEL,
// for the spec lint and the spec review's precondition.
// PROCESS: SPEC_LINTED_BEFORE_REVIEW.figure_keyed
#[must_use]
pub fn clauses(text: &str) -> Vec<(&str, bool)> {
    let spans = |p: &Regex| -> Vec<(usize, usize)> {
        let found = p.find_iter(text).map_while(Result::ok);
        found.map(|m| (m.start(), m.end())).collect()
    };
    let labels = spans(&ONE_SHOT_LABEL);
    let mut ends: Vec<usize> = spans(&CLAUSE_END).into_iter().map(|(_, e)| e).collect();
    ends.retain(|end| !labels.iter().any(|(s, e)| s < end && end < e));
    ends.push(text.len());
    let starts = std::iter::once(0).chain(ends.clone());
    let labeled = |from, to| labels.iter().any(|(s, e)| from <= *s && *e <= to);
    starts
        .zip(ends)
        .map(|(from, to)| (&text[from..to], labeled(from, to)))
        .collect()
}

#[cfg(test)]
mod tests;
