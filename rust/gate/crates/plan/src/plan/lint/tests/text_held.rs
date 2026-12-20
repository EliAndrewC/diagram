// The lint held to its decision's text where process-drift found it short (495 T56): a repeated misquotation, the label's form, a
// task line's place, a hyphenated number and a bundle's item 4.

use std::path::Path;

use super::super::{decide_findings, decide_refusal, has_label};
use super::{first, holds, refusal, scratch, unlabeled_count, unlabeled_figure};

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
