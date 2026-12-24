// A number with a unit of measure. For a question about size, the passage nearest by meaning is often not the one that holds a size, so
// each source also shows the passages where a measure stands nearest the question's terms.
//
// The forms of number and unit are those the archive's sources write, from `㎡` and "twenty yards square" to formal Chinese numerals with 分
// 厘 毫 步. A false hit (歩 "step", 分 "part") costs a line, a miss costs a source, so the pattern takes the doubtful ones. It is compiled
// through `research::pyre` so that `\b`, `\s` and case are read as Python reads them.

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::SNIPPET;

const WORDS: &str = "one two three four five six seven eight nine ten eleven twelve fifteen twenty thirty forty fifty sixty hundred half quarter";

static MEASURE: LazyLock<Regex> = LazyLock::new(|| {
    let words = WORDS.split(' ').collect::<Vec<_>>().join("|");
    let num = format!(
        r"(?:\d[\d,.]*|[〇一二三四五六七八九十百千万壱弐参拾廿壹贰貳叁參肆伍陆陸柒捌玖佰仟两兩]+|\b(?:{words})\b(?: an?)?)"
    );
    // one `\b` after all the units spelled in letters: each `\b` is a costly pattern of its own to compile
    let unit = concat!(
        r"(?:反|段|畝|畆|歩|步|坪|町|亩|顷|頃|坵|丘|分|厘|毫|間|尺|丈|㎡|m2|m²|平方メートル|平方米|ヘクタール|公顷|",
        r"(?:hectares?|ha|acres?|square (?:feet|foot|yards?|met(?:er|re)s?)|feet|foot|ft|yards?|mows?|mu|",
        r"tan|se|bu|tsubo|ch[oō]|ken|qing|qiu)\b)"
    );
    l7r_gate_research::pyre::py(&format!(r"(?i){num}\s*{unit}"))
});

// Characters either side of a measure in which the question's terms are counted, first close, then near. With the near count alone, the
// measures on a page tie too often, and a site's area is shown in place of the sizes of its plots.
pub const CLOSE: usize = 60;
pub const NEAR: usize = 300;

// The (start, end) of the passages around the `n` best measures that do not overlap - best by the most of `terms` within CLOSE, then
// within NEAR, then the most other measures within CLOSE (a run of sizes), the earliest on a tie.
#[must_use]
pub fn measure_passages(body: &str, terms: &[String], n: usize) -> Vec<(i64, i64)> {
    let low: Vec<char> = body.to_lowercase().chars().collect();
    let len = body.chars().count();
    let terms: Vec<Vec<char>> = terms
        .iter()
        .map(|t| t.to_lowercase().chars().collect())
        .collect();
    // each match's start in characters, the byte offsets walked once
    let mut found = Vec::new();
    let (mut byte, mut chars) = (0, 0);
    for m in MEASURE.find_iter(body).map_while(Result::ok) {
        chars += body[byte..m.start()].chars().count();
        byte = m.start();
        found.push(chars);
    }
    let count = |at: usize, span: usize| {
        // clamped to the text's ends
        let lo = at.saturating_sub(span).min(low.len());
        let window = &low[lo..(at + span).min(low.len()).max(lo)];
        terms
            .iter()
            .filter(|t| t.is_empty() || window.windows(t.len()).any(|w| w == t.as_slice()))
            .count()
    };
    let mut scored: Vec<((usize, usize, usize), i64)> = found
        .iter()
        .map(|&at| {
            let lo = found.partition_point(|&o| o + CLOSE < at);
            let hi = found.partition_point(|&o| o <= at + CLOSE);
            let neg = -i64::try_from(at).unwrap_or(0);
            ((count(at, CLOSE), count(at, NEAR), hi - lo - 1), neg)
        })
        .collect();
    scored.sort_unstable();
    let snippet = i64::try_from(SNIPPET).unwrap_or(0);
    let len = i64::try_from(len).unwrap_or(0);
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (_, neg) in scored.iter().rev() {
        let start = (-neg - snippet / 2).max(0);
        let span = (start, len.min(start + snippet));
        if !out.iter().any(|(s, e)| *s < span.1 && span.0 < *e) {
            out.push(span);
            if out.len() >= n {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
