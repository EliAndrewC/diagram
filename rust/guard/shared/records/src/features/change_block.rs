// THE BLOCK OF QUESTIONS ON A PROCESS CHANGE, six and a seventh where a rule is added or changed, as a transcript's reader knows it: how much of what a tool call wrote is the block's
// ([`share`]). The titles are those of the page ([`PAGE`]), and a test of the plan crate holds the two together.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked

// The page that asks them.
pub const PAGE: &str = "docs/process/tooling-checklist.md";
// Their titles, in order.
pub const TITLES: [&str; 7] = [
    "Which rule does this serve, change or add?",
    "Is this a further attempt at something tried before?",
    "Why was each earlier attempt not enough, and what in this work mends that?",
    "Which three figures will show how it went?",
    "Could the first figure look good while what was complained of goes on?",
    "Which of the figures, if missed, would mean damage that goes on?",
    "How many past cases would it have caught?",
];
// How the heading of the block goes on after the task's id.
const HEADING: &str = " Questions: Process change,";

// Is `line` the title of a question of any list, `3. **...**`?
fn titled(line: &str) -> bool {
    let number = line.trim_start().split_once(". **").map(|(n, _)| n);
    number.is_some_and(|n| n.parse::<usize>().is_ok())
}

// How much of `text` is the block's, from 0 to 1: from its heading or one of its titles to the next heading or another list's title.
#[expect(clippy::cast_precision_loss, reason = "the bytes of one tool call")]
#[must_use]
pub fn share(text: &str) -> f64 {
    let (mut inside, mut own) = (false, 0);
    for line in text.split_inclusive('\n') {
        if line.contains(HEADING) || TITLES.iter().any(|t| line.contains(t)) {
            inside = true;
        } else if line.starts_with('#') || titled(line) {
            inside = false;
        }
        own += if inside { line.len() } else { 0 };
    }
    own as f64 / text.len().max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::{share, TITLES};

    // Would catch another list's answers counted as the block's, the block's own missed where an edit holds one question and no heading,
    // and a text with none of it given a part.
    // Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
    #[test]
    fn the_block_s_part_of_a_text_ends_at_the_next_heading_or_list() {
        assert!(share("").abs() < 1e-9 && share("## T1\n1. **Another?**\n").abs() < 1e-9);
        let one = format!("2. **{}**\n   - **Answer**: none\n", TITLES[1]);
        assert!((share(&one) - 1.0).abs() < 1e-9);
        let block = format!("### T1 Questions: Process change, any work (x)\n{one}");
        for next in ["# ", "1. **"] {
            let rest = "x".repeat(block.len() - next.len());
            let text = format!("{block}{next}{rest}");
            assert!((share(&text) - 0.5).abs() < 1e-9, "{next}");
        }
    }
}
