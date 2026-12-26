// The answers an unticked research box of a `research: physical` task may carry, read here by the tick and by the scan of the whole tree
// (`checks`' `documents/research_boxes.rs`), so that both take the same words.
//
// - `deferred: UNRESEARCHED` ([`DEFERRED_ANSWER`]) answers every box on its line: the GM had put research off.
// - `none owed: <why>` ([`NONE_OWED`]) answers its own box alone, one of [`CHECKS`]: the work gave that check nothing to read. The box is
//   written `- [ ] source-reader confirmed  none owed: no note was added or changed`.
//
// The box stays unticked, since a tick would say that the check ran. A check that was owed and did not run is not answered so: it is run.

use l7r_base::escape::enough;

use crate::switches::DEFERRED_ANSWER;

// What opens the reason a check of the record was owed nothing.
pub const NONE_OWED: &str = "none owed:";
// The boxes it may answer. The search pass and the recording are the task's own work, so nothing answers them but doing them.
pub const CHECKS: [&str; 3] = [
    "source-reader confirmed",
    "quote-check confirmed",
    "source-applicability confirmed",
];
const OPEN: &str = "- [ ]";
const TICKED: &str = "- [x]";

// `line` cut before each of its boxes: what stands before the first, then each box with the words after it.
fn parts(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, _) in line.match_indices("- [") {
        if line[at..].starts_with(OPEN) || line[at..].starts_with(TICKED) {
            out.push(&line[from..at]);
            from = at;
        }
    }
    out.push(&line[from..]);
    out
}

// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.box_none_owed
// The check whose open box `part` is, answered `none owed: <why>` with a reason; None for any other text.
fn none_owed(part: &str) -> Option<&'static str> {
    let said = part.strip_prefix(OPEN)?.trim_start();
    CHECKS.into_iter().find(|check| {
        said.strip_prefix(check)
            .and_then(|rest| rest.trim_start().strip_prefix(NONE_OWED))
            .is_some_and(|why| enough(why.trim()))
    })
}

// Whether `line` answers the open box named `name`, by either answer.
#[must_use]
pub fn answers(line: &str, name: &str) -> bool {
    let deferred = line.contains(DEFERRED_ANSWER) && line.contains(&format!("{OPEN} {name}"));
    deferred || parts(line).into_iter().any(|p| none_owed(p) == Some(name))
}

// Whether `line` holds an answer of either kind.
#[must_use]
pub fn holds_answer(line: &str) -> bool {
    line.contains(DEFERRED_ANSWER) || parts(line).into_iter().any(|p| none_owed(p).is_some())
}

// Whether `line` holds an open box that no answer stands for.
#[must_use]
pub fn unanswered(line: &str) -> bool {
    ticked(line) != line
}

// `line` with its open boxes ticked, but for the answered ones.
#[must_use]
pub fn ticked(line: &str) -> String {
    if line.contains(DEFERRED_ANSWER) {
        return line.to_owned();
    }
    let tick = |part: &str| match none_owed(part) {
        Some(_) => part.to_owned(),
        None => part.replacen(OPEN, TICKED, 1),
    };
    parts(line).into_iter().map(tick).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIXED: &str = "  - [ ] research pass  - [ ] source-reader confirmed  none owed: no note was added or changed  - [x] quote-check confirmed\n";

    // Asserts RECORD_CHECKS_OWED_BY_WORDS.box_none_owed.
    // Catches the answer read for the boxes beside it, or its own box ticked.
    #[test]
    fn none_owed_answers_its_own_box_alone() {
        assert!(answers(MIXED, "source-reader confirmed"));
        assert!(!answers(MIXED, "research pass"));
        assert!(!answers(MIXED, "quote-check confirmed"));
        assert!(holds_answer(MIXED) && unanswered(MIXED));
        let done = MIXED.replace("[ ] research", "[x] research");
        assert_eq!(ticked(MIXED), done);
        assert!(!unanswered(&done));
    }

    // Asserts RECORD_CHECKS_OWED_BY_WORDS.box_none_owed.
    // Catches an answer with no reason, one for a box that is the task's own work, or other words taken for the form.
    #[test]
    fn a_bare_answer_and_one_for_the_task_s_own_work_are_none() {
        for line in [
            "  - [ ] source-reader confirmed  none owed:",
            "  - [ ] source-reader confirmed  none owed: nothing",
            "  - [ ] source-reader confirmed (no unit was owed)",
            "  - [ ] research pass  none owed: the record already answers it",
            "  - [ ] recorded and cited  none owed: the record already answers it",
            "  - [ ] source-reader  none owed: no note was added or changed",
        ] {
            assert!(!holds_answer(line) && unanswered(line), "{line}");
        }
    }

    // Catches the deferral's answer read for one box of its line and not for all of them.
    #[test]
    fn a_deferral_answers_every_open_box_of_its_line() {
        let line =
            "  - [ ] research pass  - [ ] source-reader confirmed  deferred: UNRESEARCHED (a ford)";
        assert!(answers(line, "research pass") && answers(line, "source-reader confirmed"));
        assert!(!answers(line, "recorded and cited"));
        assert!(holds_answer(line) && !unanswered(line));
        assert_eq!(ticked(line), line);
    }

    // Catches a cut at a bracket that opens no box.
    #[test]
    fn a_line_is_cut_at_its_boxes_alone() {
        assert_eq!(
            parts("  - [ ] a - [b] c  - [x] d"),
            ["  ", "- [ ] a - [b] c  ", "- [x] d"]
        );
    }
}
