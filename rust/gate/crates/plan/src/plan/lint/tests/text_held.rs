// The lint held to its decision's text where process-drift found it short: a repeated misquotation, the label's form, a task line's
// place, a hyphenated number and a bundle's item 4 (495 T56); a wrapped quotation, a count with words before its noun, a number joined
// to a letter or a hyphen in item 4 and a multiple after a bare "to" (495 T59).

use std::path::Path;

use super::super::{decide_findings, decide_refusal, has_label};
use super::{
    first, gm_quotes_missing, holds, refusal, scratch, unlabeled_count, unlabeled_figure,
    unlabeled_unit_figure,
};

// 495 T56 (1): the same misquotation written twice is named at both its places, so correcting the first leaves no second refusal; two
// mentions of the GM before one quotation are still one finding.
// Asserts PLAN_LINTED_BEFORE_REVIEW.all_at_once and PLAN_LINTED_BEFORE_REVIEW.gm_words_held.
#[test]
fn a_misquotation_written_twice_is_named_at_both_places() {
    let dir = scratch("t56-twice");
    std::fs::write(dir.join("request.md"), "words\n").unwrap();
    let told = refusal(
        &dir,
        "The GM: \"never said so\".\n\nAgain the GM, as the GM put it: \"never said so\".\n",
    );
    assert!(told.starts_with("2 findings"), "{told}");
    holds(
        &told,
        &["line 1: \"never said so\"", "line 3: \"never said so\""],
    );
}

// 495 T56 (2): the label is `measured <YYYY-MM-DD> (<method>)`, its three parts together, wrapped or not.
// Asserts PLAN_LINTED_BEFORE_REVIEW.figures_labeled.
#[test]
fn a_measurement_s_label_is_its_word_date_and_method_together() {
    for label in [
        "It took 40 s, measured 2026-12-01 (the run log).",
        "Measured 2026-12-01 (`make where-time`): 40 s.",
        "It took 40 s, measured\n  2026-12-01\n  (the run log).",
        "It took 40 s (`m:gate-time`).",
    ] {
        assert!(has_label(label), "{label}");
    }
    for none in [
        "The run of 2026-12-01 measured 40 s (slower than before).",
        "Measured at 40 s (the run log) on 2026-12-01.",
        "It took 40 s (measured 2026-12-01).",
        "It took 40 s, measured 2026-12-01 ().",
        "It took 40 s, unmeasured 2026-12-01 (the run log).",
    ] {
        assert!(!has_label(none), "{none}");
    }
}

// 495 T56 (3): a fault on a task's line is placed by the file and line that line stands at - tasks.md's, or a part's where the open
// tasks are rolled over (477 T330) - never by the plan section's heading.
// Asserts PLAN_LINTED_BEFORE_REVIEW.all_at_once and PLAN_LINTED_BEFORE_REVIEW.task_line_held.
#[test]
fn a_task_line_s_fault_is_placed_in_the_file_holding_it() {
    use l7r_records::features::archive::tasks_parts::{END, MARK};
    let dir = scratch("t56-task-place");
    std::fs::write(dir.join("request.md"), "words\n").unwrap();
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    std::fs::write(
        dir.join("tasks/01-t01.md"),
        "<!-- Part 1 -->\n\n- [ ] T01 a (the GM: 'words that stand in the part')\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("tasks.md"),
        format!("# Tasks\n\n{MARK}\n- `tasks/01-t01.md`\n{END}\n\n- [ ] T02 b (the GM: 'words that stand in the head')\n"),
    )
    .unwrap();
    let section = "### T01, T02 (why)\n\nplain\n";
    let members = ["T01".to_owned(), "T02".to_owned()];
    let found = decide_findings(&dir, section, &members);
    let told = decide_refusal(&dir, section, section, &found, None);
    holds(
        &told,
        &[
            "2 findings",
            "\n  tasks/01-t01.md:3: T01's line: 'words that stand in the part'",
            "\n  tasks.md:7: T02's line: 'words that stand in the head'",
        ],
    );
    assert!(!told.contains("plan.md:"), "{told}");
}

// 495 T56 (4): a hyphenated number is a count as its words are, and a limit stated in one is a limit still.
// Asserts PLAN_LINTED_BEFORE_REVIEW.figures_labeled.
#[test]
fn a_hyphenated_number_is_a_count() {
    for counted in [
        "It moved twenty-five files.\n",
        "Forty-one tests failed.\n",
        "It read one-hundred pages.\n",
        "It read two-hundred-and-six pages.\n",
    ] {
        assert_ne!(first(unlabeled_count(counted)), "", "{counted}");
    }
    for fine in [
        "It moved twenty-five files (observed 2026-12-19, method: the diff).\n",
        "At most twenty-five files a write.\n",
        "A twenty-file crate.\n",
        "The twenty-first file.\n",
        "The one-file form.\n",
    ] {
        assert_eq!(first(unlabeled_count(fine)), "", "{fine}");
    }
}

// 495 T56 (5): a bundle's Approach block, its heading listing every task, has its item 4 read as one task's is.
// Asserts PLAN_LINTED_BEFORE_REVIEW.figures_labeled.
#[test]
fn a_bundle_s_item_4_is_read() {
    for head in ["T01, T02 Approach", "T01, T02b,T03 part B"] {
        let block = format!("### {head}\n\n4. **World.** The ratio is 9.\n");
        assert_eq!(unlabeled_figure(&block).len(), 1, "{head}");
    }
    let observed =
        "### T01, T02 Approach\n\n4. **World.** It took 7 tries (observed 2026-12-19, method: the log).\n";
    holds(
        &refusal(Path::new("/no/such"), observed),
        &["Approach item 4"],
    );
    let perf = "### T01, T02 Performance checklist\n\n4. **Growth.** An exponent of 1.2.\n";
    assert_eq!(unlabeled_figure(perf), []);
}

// 495 T59 (1): a mention of the GM inside a quotation attributes nothing, the quotation wrapped over a line break or not; the marks
// of an earlier paragraph are not counted, and a mention after a wrapped quotation's close attributes still.
// Asserts PLAN_LINTED_BEFORE_REVIEW.gm_words_held.
#[test]
fn a_mention_inside_a_wrapped_quotation_attributes_nothing() {
    for inside in [
        "The page says \"a rule\nthe GM gave\" and the author adds \"words of mine\".\n",
        "The page says \"a rule the GM gave\" and the author adds \"words of mine\".\n",
    ] {
        assert_eq!(gm_quotes_missing(inside, "words\n"), [], "{inside}");
    }
    for his in [
        "A 5\" mark left open.\n\nThe GM: \"never said so\".\n",
        "The page says \"a rule\nof old\", and the GM: \"never said so\".\n",
    ] {
        let found = gm_quotes_missing(his, "words\n");
        assert_eq!(found.len(), 1, "{his}");
        assert_eq!(found[0].1, "never said so", "{his}");
    }
}

// 495 T59 (2): a count is read past the words that describe its noun; a limit, an id, a share and a number that counts another thing
// are no count of it.
// Asserts PLAN_LINTED_BEFORE_REVIEW.figures_labeled.
#[test]
fn a_count_is_read_past_a_word_before_its_noun() {
    for counted in [
        "It holds 183 changed lines.\n",
        "It left 25 failing tests.\n",
        "It moved twenty-five hand-written files.\n",
        "It read 70k cached tokens.\n",
        "It kept 4 previous land runs.\n",
    ] {
        assert_ne!(first(unlabeled_count(counted)), "", "{counted}");
    }
    for fine in [
        "It left 25 failing tests (observed 2026-12-20, method: the run's summary).\n",
        "At most 10 changed keys.\n",
        "No file over 1,000 written lines.\n",
        "Three of the files.\n",
        "Three queues run beside it.\n",
        "A 12 ft test of it.\n",
        "Two source-file changes.\n",
        "The 483 T59 tick row.\n",
        "Part 116, whose sources moved.\n",
        "The two in tests.\n",
        "Task 451 and tests beside it.\n",
        "It adds two, lines aside.\n",
    ] {
        assert_eq!(first(unlabeled_count(fine)), "", "{fine}");
    }
}

// 495 T59 (3): in item 4 any number is a figure, joined to a letter or a hyphen as it may be; an ordinal and a commit's hash name.
// Asserts PLAN_LINTED_BEFORE_REVIEW.figures_labeled.
#[test]
fn a_number_joined_to_a_letter_or_a_hyphen_is_a_figure_in_item_4() {
    let item = |words: &str| format!("### T01 Approach\n\n4. **World.** {words}\n");
    for figure in [
        "It takes 30s (observed 2026-12-20, method: the log).",
        "A 10-minute run (observed 2026-12-20, method: the log).",
        "It reads 70k a turn.",
    ] {
        assert_eq!(unlabeled_figure(&item(figure)).len(), 1, "{figure}");
    }
    for fine in [
        "It takes 30s, measured 2026-12-20 (the log).",
        "The 2nd form, since 4a904a67fb.",
        "The p90 of T59b on 2026-12-20.",
        "The log of 2026-12-10 to 12-16.",
        "As 489 T22 and 486-T06 said, in 477-lane-builder-followups, the run 20261121T180351Z.",
    ] {
        assert_eq!(unlabeled_figure(&item(fine)), [], "{fine}");
    }
}

// 495 T59 (4): a multiple after a bare "to" is what a thing came to; after "up to" it is a limit.
// Asserts PLAN_LINTED_BEFORE_REVIEW.figures_labeled.
#[test]
fn a_multiple_after_a_bare_to_is_a_figure() {
    let risen = "The run rose to 704x its budget.\n";
    assert_ne!(first(unlabeled_unit_figure(risen)), "");
    for fine in [
        "The run rose to 704x its budget, measured 2026-12-20 (the log).\n",
        "A run of up to 2x its budget passes.\n",
        "A run past 2x its budget fails.\n",
    ] {
        assert_eq!(first(unlabeled_unit_figure(fine)), "", "{fine}");
    }
}
