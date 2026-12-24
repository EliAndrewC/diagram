// PROCESS: COVERAGE_FLOOR_FULL.landing_tier_only
// What a negation in a note's sentence excuses: the words it governs, and no more. "Do not run coverage" declines a run, while "Run
// coverage before you hand in, do not skip it" asks for one.
//
// How far a negation reaches is a GUESS at how a note is written:
// - It governs from itself to the end of its clause (`BREAK`), and on over each later clause that holds no ask verb of its own, or that
//   stands in a list closed by `or` ("Do not push, run coverage or touch main").
// - A clause whose subject is the coverage run, itself negated (`DECLINED`: "coverage is not yours to run"), is governed whole.
// - A second word of the kind can turn it back into an ask (`TURNED`: "do not skip coverage"), and so can a lack of coverage after an ask
//   verb (`LACK`: "ensure no coverage gap is left").

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{find, hit, re, ASK, OPENS, TERM};

// The words that turn an ask into its opposite.
static NOT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:no|not|never|don't|dont|without|skip|nor)\b"));
// What ends a clause.
static BREAK: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i),|:(?=[ \t]|$)|[ \t]-[ \t]|[()]|[ \t](?=(?:and|but|so|then)[ \t])"));
// `or` or `nor` closing a list, and not opening what happens otherwise ("or the gate goes red").
static LISTED: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bn?or\b(?![ \t]+(?:the|it|you|your|else)\b)"));
// `coverage run` and `coverage check`, where the verb is a noun.
static NOUN: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)(?:\bcoverage|\bcrate-checks`?)[ \t]+(?:run|check)\b"));
// The words straight after a coverage run's name that negate it as their subject.
static DECLINED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)^(?:[ \t]+[A-Z]+=[^\s`]+)*`?(?:[ \t]+(?:run|check|step))?[ \t]+(?:is|are|was|were|does|do|need|must|should|can|will)[ \t]+(?:not|never|no)\b",
    )
});
// A condition, whose clause declines no run.
static CONDITION: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b(?:if|when|where|until|while)\b"));
// A negation turned back by a second word before the coverage run is named. After `need`, `wait` or `hold` it is none: "no need to wait
// until coverage is green".
static TURNED: LazyLock<Regex> = LazyLock::new(|| {
    let term = TERM.as_str();
    re(&format!(
        r"(?i)^(?:no|not|never|don't|dont)\b(?:(?!{term}|\b(?:need|wait|hold)\b).)*\b(?:skip|without|until|unless|before)\b.*?(?:{term})"
    ))
});
// A lack of coverage.
static LACK: LazyLock<Regex> = LazyLock::new(|| {
    let term = TERM.as_str();
    let lack = r"\b(?:gaps?|holes?|shortfalls?|drops?|loss|missing|lacks?|lacking)\b";
    re(&format!(r"(?i)(?:{term}).*?{lack}|{lack}.*?(?:{term})"))
});

// Whether `words` ask for a coverage run once what their negations govern is taken out.
pub(super) fn asks(words: &str) -> bool {
    let mut kept = String::new();
    let (mut opened, mut governed) = (false, false);
    let mut at = 0;
    while at < words.len() {
        let end = find(&BREAK, &words[at..]).map_or(words.len(), |(_, end)| at + end);
        let clause = &words[at..end];
        // An imperative opens the sentence or the clause that ends a negation's reach, and none in between.
        let opens = (governed || !kept.contains(char::is_alphanumeric)) && hit(&OPENS, clause);
        governed = governed && (!(verb(clause) || opens) || listed(&words[at..]));
        at = end;
        if declined(clause) {
            governed = true;
            continue;
        }
        let not = find(&NOT, clause).map(|(start, _)| start);
        let (free, bound) = clause.split_at(not.unwrap_or(clause.len()));
        if hit(&TURNED, bound) || (!governed && verb(free) && hit(&LACK, bound)) {
            return true;
        }
        if !governed {
            kept.push_str(free);
            opened |= opens;
        }
        governed |= not.is_some();
    }
    hit(&TERM, &kept) && (opened || hit(&ASK, &kept))
}

// Whether `clause` holds an ask verb that is not the noun of `coverage run`.
fn verb(clause: &str) -> bool {
    hit(&ASK, &NOUN.replace_all(clause, " "))
}

// Whether `rest`, from a clause's start, is a list closed by `or` before the next negation.
fn listed(rest: &str) -> bool {
    let end = find(&NOT, rest).map_or(rest.len(), |(start, _)| start);
    hit(&LISTED, &rest[..end])
}

// Whether `clause` is about the coverage run and declines it.
fn declined(clause: &str) -> bool {
    find(&TERM, clause).is_some_and(|(start, end)| {
        let before = &clause[..start];
        hit(&DECLINED, &clause[end..]) && !hit(&ASK, before) && !hit(&CONDITION, before)
    })
}

#[cfg(test)]
mod tests;
