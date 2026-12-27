// Whether the answer to the sixth question on a process change names a figure whose miss is damage that goes on. The looks at the change work
// such a miss first, and only where the figure is marked in the trigger, so the hand-in asks for the mark (`finished.rs` of the process checks).
//
// It is read as answers are written, 154 of them on 2026-12-27. `None: each is a minor miss` disclaims, as does an answer whose first figure
// is a minor miss and whose others are nowhere called ongoing damage. Any other names one, the bare `The second: ...` too: read wrongly, it
// costs its writer the word `None`, where a figure passed over would cost a slow mend of real damage. Which of the three it means is not
// read, since `the third` is the third as the fourth answer lists them, which need not be the trigger's order (S1218).

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::super::super::super::sections::re;
use super::{read, said_in, ANSWER, CHANGE, QUESTIONS};

const DAMAGE: &str = "ongoing damage";
static DISCLAIMED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)^\W*(?:none|neither|not asked)\b|\bminor\b"));
static DENIED: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)^\W*(?:none|neither)\b|\b(?:not|no|never)\s+(?:an?\s+)?ongoing damage")
});

// The sentence of `said` that names such a figure.
fn sentence(said: &str) -> Option<String> {
    let words = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let is = |test: &Regex, s: &str| test.is_match(s).unwrap_or(false);
    let mut all = words.split_inclusive(". ").map(str::trim);
    let called = |s: &&str| s.to_lowercase().contains(DAMAGE) && !is(&DENIED, s);
    let found = all.clone().find(called);
    let first = || all.next().filter(|s| !is(&DISCLAIMED, s));
    found.or_else(first).map(str::to_owned)
}

// The sentence that names a figure whose miss is ongoing damage, in the answers that `section` holds: the section's own task's, or with `whose` those
// written `, for <task>` of one built inside it. None where there is no answer or it names none.
#[must_use]
pub fn damage_named(section: &str, whose: Option<&str>) -> Option<String> {
    let blocks = read(section);
    let mut of = blocks.iter().filter(|b| b.of == CHANGE.of);
    let block = of.find(|b| b.whose == whose)?;
    let sixth = block.asked.iter().find(|q| q.n == QUESTIONS)?;
    let said = said_in(section, sixth, ANSWER).trim();
    if said.is_empty() || said.starts_with('<') {
        return None;
    }
    sentence(said)
}

#[cfg(test)]
mod tests;
