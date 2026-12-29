// A review's refusal written out, `NOT FAITHFUL`, told apart from its pass: the one reading of the negation, asked by every reader of a
// verdict that looks for the word FAITHFUL (the arbiter's `spec_verdict`, the builder queue's `held_back`, the review rounds'
// `verdict_of`). A reviewer bolds the NOT, the word or both, so between the two stands whitespace, markup (`*`, `_`, `` ` ``) or a quote
// mark, in any order. Nothing else does: in `not amended; FAITHFUL` the NOT is another word's.

use std::sync::LazyLock;

use fancy_regex::Regex;

static REFUSED: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r#"(?i)NOT[\s*_`"']+FAITHFUL"#).unwrap_or_else(|e| unreachable!("{e}"))
});

// Whether `text` says NOT FAITHFUL, however the two words are marked up.
// PROCESS: SPEC_VERDICT_READ_ONCE.line_names_review
#[must_use]
pub fn says_not_faithful(text: &str) -> bool {
    REFUSED.is_match(text).unwrap_or(false)
}

// `text` with each NOT FAITHFUL cut to its NOT, so that a search for FAITHFUL finds passes alone.
#[must_use]
pub fn without_refusals(text: &str) -> String {
    REFUSED.replace_all(text, "NOT").into_owned()
}

#[cfg(test)]
mod tests {
    use super::{says_not_faithful, without_refusals};

    // A form of markup left out would let a refused spec read as passed.
    // Asserts SPEC_VERDICT_READ_ONCE.line_names_review.
    #[test]
    fn a_refusal_is_seen_through_its_markup_and_a_pass_is_none() {
        for refused in [
            "round 2: NOT FAITHFUL",
            "round 2: NOT **FAITHFUL**",
            "round 2: **NOT** FAITHFUL",
            "round 2: **NOT** **FAITHFUL**",
            "round 2: **NOT**  *FAITHFUL*",
            "round 2: __NOT__ FAITHFUL",
            "round 2: _NOT_ `FAITHFUL`",
            "round 2: not \"FAITHFUL\"",
        ] {
            assert!(says_not_faithful(refused), "{refused}");
            assert!(!without_refusals(refused).contains("FAITHFUL"), "{refused}");
        }
        for passed in [
            "round 2: **FAITHFUL**",
            "round 2: the text did not move, FAITHFUL",
            "round 2: **NOT** amended; FAITHFUL",
        ] {
            assert!(!says_not_faithful(passed), "{passed}");
            assert_eq!(without_refusals(passed), passed);
        }
    }
}
