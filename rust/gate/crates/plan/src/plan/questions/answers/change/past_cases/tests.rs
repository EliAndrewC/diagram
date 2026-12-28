use std::path::Path;

use super::{past, refused, said_of, Past};

// Would catch counts misread, one with a thousands comma cut short at it, or impossible ones taken, an answer with neither counts nor `none on record` passed, or
// one with nothing to look up.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted.
#[test]
fn an_answer_gives_counts_or_says_that_none_is_on_record() {
    let counted = Past::Counted("caught 14 of 20, stopped 1 of 30".to_owned());
    for said in [
        "caught 14 of 20, stopped 1 of 30, by `make x`",
        "It would have Caught 14 of the 20 in `x.jsonl`,\nand stopped 1 of 30 sound ones.",
    ] {
        assert_eq!(past(Some(said)), counted, "{said}");
    }
    // `stopped 0 of 2,017` was read as 0 of 2 (S2353)
    let long = "caught 1,193 of 2,193, stopped 0 of the 1,002,017, by `make x`";
    let whole = "caught 1193 of 2193, stopped 0 of 1002017".to_owned();
    assert_eq!(past(Some(long)), Past::Counted(whole));
    let none = "`none on record`: `git log` and docs/process/audits";
    assert_eq!(past(Some(none)), Past::NoneOnRecord);
    let open = "not settled: the logs before 2026-12-20 are gone";
    assert_eq!(past(Some(open)), Past::Neither(None));
    for (said, why) in [
        (None, "7 not in the list: "),
        (Some("<x>"), "7 not answered: "),
        (
            Some("none on record"),
            "7 names nothing that can be looked up: ",
        ),
        (Some("most of them, by `make x`"), "7 gives no counts: "),
        (Some("caught 14 of 20, by `make x`"), "7 gives no counts: "),
        (
            Some("caught 1 of 2, stopped 0 of 2,01, by `make x`"),
            "7 gives no counts: ",
        ),
        (
            Some("caught 1 of 2.5, stopped 0 of 2, by `make x`"),
            "7 gives no counts: ",
        ),
        (
            Some("caught 21 of 20, stopped 1 of 30, by `make x`"),
            "7 counts more cases",
        ),
        (
            Some("caught 2 of 20, stopped 31 of 30, by `make x`"),
            "7 counts more cases",
        ),
        (
            Some("caught 0 of 0, stopped 0 of 0, by `make x`"),
            "7 counts more cases",
        ),
    ] {
        let Past::Neither(Some(told)) = past(said) else {
            unreachable!("{said:?}")
        };
        assert!(told.starts_with(why), "{told}");
    }
}

// Would catch another task's answers taken for this one's, or a section whose questions nobody began held for the seventh.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted.
#[test]
fn a_section_s_own_answers_are_read_once_they_are_begun() {
    let head = "### S1 Questions: Process change, any work (docs/process/tooling-checklist.md)";
    let of = |whose: &str, first: &str| {
        format!("{head}{whose}\n\n1. **Which?**\n   - **Answer**: {first}\n7. **Past?**\n   - **Answer**: none on record: `git log`\n")
    };
    let own = of("", "`A.one`");
    assert_eq!(said_of(&own, None), Some(Past::NoneOnRecord));
    assert_eq!(said_of(&own, Some("S2")), None);
    assert_eq!(
        said_of(&of(", for S2", "`A.one`"), Some("S2")),
        Some(Past::NoneOnRecord)
    );
    assert_eq!(said_of(&of("", "<x>"), None), None);
    assert_eq!(said_of("words", None), None);
    // where no repository holds the tree nothing is kept, and nothing stops
    refused(Path::new("/nowhere-at-all"), "S1");
}
