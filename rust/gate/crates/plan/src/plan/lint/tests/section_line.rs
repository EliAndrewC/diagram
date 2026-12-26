// One line that labels its section's figures and counts.

use super::super::{lines_elsewhere, plan_refusal, refusal};
use super::{every, never, scratch};

// Would catch: a section whose method is said once refused for each figure and count, as in 64 of the 111 refused turns S2002 counted.
// Asserts PLAN_LINTED_BEFORE_REVIEW.section_labeled_once.
#[test]
fn one_line_labels_every_figure_and_count_of_its_section() {
    let dir = scratch("s2002-line");
    let body = "It takes 48 s; two callers.\n\n### T05 Approach (checklist part A)\n\n4. **World.** The ratio is 9.\n";
    let with = |line: &str| refusal(&dir, &format!("### T05 (x)\n\n{line}\n\n{body}"));
    assert!(with("").starts_with("3 findings"), "{}", with(""));
    assert!(with("").contains("**Figures.** measured"));
    assert_eq!(with("**Figures.** measured 2026-12-26 (`make pace`)"), "");
    // its paragraph may wrap
    assert_eq!(
        with("**Figures.** Each was\nmeasured 2026-12-26 (the log)."),
        ""
    );
    // an observation labels all but item 4, as in a sentence
    let seen = with("**Figures.** observed 2026-12-26, method: the logs read");
    assert!(seen.starts_with("1 finding "), "{seen}");
    assert!(seen.contains("The ratio is 9."), "{seen}");
    // no method, a decision's label or a line unfilled labels nothing
    for line in [
        "**Figures.** measured 2026-12-26",
        "**Figures.** observed 2026-12-26",
        "**Figures.** GUESS",
        "**Figures.** measured <YYYY-MM-DD> (<method>)",
        "The **Figures.** measured 2026-12-26 (the log)",
    ] {
        assert!(with(line).starts_with("3 findings"), "{line}");
    }
}

// Would catch: the line passing what is no label's: a misquotation, or a differential's count with no report.
// Asserts PLAN_LINTED_BEFORE_REVIEW.section_labeled_once.
#[test]
fn the_figures_line_clears_labels_alone() {
    let dir = scratch("s2002-alone");
    let told = refusal(
        &dir,
        "**Figures.** measured 2026-12-26 (the log)\n\nThe differential: 16 cases, 0 differing.\n",
    );
    assert!(told.starts_with("1 finding "), "{told}");
    assert!(told.contains("diff-run"), "{told}");
}

// Would catch: `make plan-delta` refusing a changed block whose section says the method in another, or its reviewer not told of it.
// Asserts PLAN_LINTED_BEFORE_REVIEW.section_labeled_once.
#[test]
fn a_changed_block_is_labeled_by_its_sections_line() {
    let dir = scratch("s2002-delta");
    let line = "**Figures.** measured 2026-12-26 (the log)";
    let block = "### T01 more\n\nIt takes 48 s.\n";
    let other = "### T02 b\n\nIt takes 9 s.\n";
    let plan = format!("# p\n\n### T01 a\n\n{line}\n\n{block}\n{other}");
    let of = |b: &str| (b.to_owned(), plan.find(b).unwrap());
    let told = plan_refusal(&dir, &plan, &[of(block), of(other)], &never, &every);
    assert!(!told.contains("48 s"), "{told}");
    assert!(told.contains("It takes 9 s."), "{told}");
    let said = lines_elsewhere(&plan, &[block, other]);
    assert!(said.contains(line) && said.contains("T01"), "{said}");
    assert!(!said.contains("T02"), "{said}");
    let first = format!("### T01 a\n\n{line}\n");
    assert_eq!(lines_elsewhere(&plan, &[&first, block]), "");
}
