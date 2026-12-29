// A reviewer's reply that opens by saying it gives no verdict: the one reading of it, asked by every reader that looks for a verdict
// word in a reply (the event log's and the review rounds' `verdict_of`).

use std::sync::LazyLock;

use fancy_regex::Regex;

// The word a reply that gives no verdict is recorded under.
pub const NO_VERDICT: &str = "no verdict";

static NONE_GIVEN: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(
        r"(?i)^[\s*_`#>-]*(?:no verdict|not reviewed|not mine to rule|not a round for this agent|i (?:haven['\u2019]t|have not) reviewed this)\b",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// Whether a reviewer's reply opens by saying that it gives no verdict. Asked before any verdict word is looked for: such a reply
// names the words it does not give ("neither `FAITHFUL` nor `CHANGES REQUIRED`"), and read for them it would stand as a pass. Only
// its opening counts, since a reply that rules on most of its subject may say later that one part has no verdict.
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
#[must_use]
pub fn gives_no_verdict(text: &str) -> bool {
    NONE_GIVEN.is_match(text).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::gives_no_verdict;

    // The openings are those of replies kept from 2026-12-12 to 2026-12-26. A ruling that mentions a part with no verdict is one.
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    #[test]
    fn only_a_reply_that_opens_with_no_verdict_gives_none() {
        for said in [
            "**No verdict: this dispatch went to the wrong agent.** It is neither `FAITHFUL` nor `CHANGES REQUIRED`",
            "**NOT REVIEWED: there is no CLEAR or BLOCKED verdict here, and I recorded nothing.**",
            "\n**NOT MINE TO RULE: no verdict given, and no round should be counted.**",
            "**NOT A ROUND FOR THIS AGENT. I am returning this dispatch without reviewing it",
            "I haven't reviewed this, and there is no verdict.",
            "I haven\u{2019}t reviewed this.",
            "No verdict recorded. The bundle does not contain the GM's words",
        ] {
            assert!(gives_no_verdict(said), "{said}");
        }
        for said in [
            "**BLOCKED**, and recorded for S1260. The code change itself was not reviewed",
            "**16 of the 17 blocks are CLEAR and recorded.** I recorded no verdict for `## Decisions`.",
            "FAITHFUL.",
            "",
        ] {
            assert!(!gives_no_verdict(said), "{said}");
        }
    }
}
