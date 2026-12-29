// Check 5: a measured figure is derived, not typed.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::scratch;
use super::{appears, check_measured_figures, figure_source, is_check5, recorded_numbers, FIGURE};

fn entries() -> Value {
    json!({
        "spawn": {"value": 144, "unit": "ms", "varies": true, "quantity": "560 commands", "command": "x"},
        "window": {"value": 1034, "unit": "commands", "command": "x"},
        "in-process": {"value": 7.0, "unit": "ms", "varies": true, "quantity": "560 commands", "command": "x"},
    })
}

fn measured(
    spec: &str,
    recorded: &Value,
    research: Option<&str>,
    number: u32,
) -> karo_os::tempdir::Held<PathBuf> {
    let root = scratch("figures");
    let dir = root.join(format!("specs/open/features/{number}-a-feature"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("spec.md"), spec).unwrap();
    task_files(&dir, "- [ ] T01 the thing (FR-001)\n");
    std::fs::write(dir.join("measurements.json"), recorded.to_string()).unwrap();
    if let Some(text) = research {
        std::fs::write(dir.join("research.md"), text).unwrap();
    }
    root.hold(dir)
}

fn check(spec: &str) -> Vec<String> {
    check_measured_figures(&measured(spec, &entries(), None, 239))
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_figure_with_no_key_fails_and_the_keyed_form_matches_numerically() {
    assert!(
        check("## Summary\n\nIt costs 144 ms per command.\n")[0].contains("carries no `m:<key>`")
    );
    assert_eq!(check("## Summary\n\nIt costs 144 ms (`m:spawn`) against 7 ms (`m:in-process`) over 1,034 commands (`m:window`).\n"), Vec::<String>::new());
}

// Catches a figure passed unseen in a part, whether its heading is operative or it only stands with a requirement; and one named in a
// part that states no requirement, a user story, which is passed in an unsplit spec too.
// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_figure_in_a_part_is_read_as_the_spec_s() {
    let dir = measured("# S\n", &entries(), None, 239);
    std::fs::create_dir(dir.join("spec")).unwrap();
    let part = |text: &str| {
        std::fs::write(dir.join("spec/01-a.md"), text).unwrap();
        check_measured_figures(&dir)
    };
    let got =
        part("# Part\n\n**FR-001 - Fast.** Soon.\n\nIt costs 144 ms.\n\n## Why\n\nIt cost 9 ms.\n");
    assert_eq!(got.len(), 1);
    assert!(got[0].contains("spec/01-a.md:5: the figure '144 ms' carries no"));
    assert_eq!(
        part("# Part\n\n## Success criteria\n\nIt costs 144 ms.\n").len(),
        1
    );
    assert_eq!(
        part("# Part\n\n**FR-001 - Fast.** It costs 144 ms (`m:spawn`).\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        part("# User scenarios\n\nIt costs 144 ms.\n"),
        Vec::<String>::new()
    );
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_key_whose_value_is_not_stated_and_an_unknown_key_fail() {
    assert!(check("## Summary\n\nIt costs 160 ms (`m:spawn`).\n")[0].contains("records 144"));
    assert!(check("## Summary\n\nIt costs 144 ms (`m:nowhere`).\n")[0]
        .contains("not in measurements.json"));
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn it_reaches_research_and_the_review_history() {
    let got = check_measured_figures(&measured(
        "## Summary\n\nNothing measured.\n\n## Review history\n\nRound 1 saw 145 ms.\n",
        &entries(),
        Some("## R1\n\nIt took 81 s.\n"),
        239,
    ));
    assert!(
        got.iter().any(|x| x.contains("spec.md")) && got.iter().any(|x| x.contains("research.md"))
    );
    assert!(got[0].contains("or as a round's own run"));
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn it_reaches_a_nested_functional_requirements_section_and_requirements_with_no_subsection() {
    for body in [
        "## Requirements\n\n### Functional Requirements\n\n**FR-001** It costs 144 ms.\n\n### Key Entities\n\nA 3 s thing.\n",
        "## Requirements\n\n- **FR-001** It costs 144 ms.\n\n### Key Entities\n\nA 3 s thing.\n",
    ] {
        let got = check(body);
        assert!(got.len() == 1 && got[0].contains("144 ms"), "{got:?}");
    }
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_round_label_passes_in_the_review_history_only() {
    assert_eq!(
        check("## Review history\n\nIt measured 145 ms on round 2's own run.\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        check("## Summary\n\nIt measured 145 ms on round 2's own run.\n").len(),
        1
    );
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_round_label_covers_its_own_clause_not_the_whole_list() {
    // A list is one paragraph, so one item's labeled figure must not let another item's bare one pass.
    let got = check("## Review history\n\n- round 2: the baseline\n  (32 min over 130 tasks, round 2's own run of `make x`), taken.\n- later, on the 4 h 51 min stall: one round.\n");
    assert!(got.len() == 1 && got[0].contains("'4 h"), "{got:?}");
    let got =
        check("## Review history\n\nIt measured 145 ms on round 2's own run. It then took 81 s.\n");
    assert!(got.len() == 1 && got[0].contains("'81 s'"), "{got:?}");
    assert_eq!(check("## Review history\n\n- round 2: 32 min over 130 tasks, round 2's own run; then 9 s on this round's own run.\n"), Vec::<String>::new());
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_backtick_span_names_a_figure_and_a_heading_names_a_section() {
    assert_eq!(
        check("## Summary\n\nThe old claim was `2.2 s` and it was never measured.\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        check("## Summary\n\nThis section narrates. The old claim was 2.2 s.\n").len(),
        1
    );
    assert_eq!(
        check("## Summary\n\n### Where 208 min went\n\nNothing else measured here.\n"),
        Vec::<String>::new()
    );
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_labeled_one_shot_passes_and_its_label_may_open_a_sentence() {
    assert_eq!(check("## Summary\n\nThe container ran at 5 s per call (observed 2026-09-13; method: a stopwatch).\n"), Vec::<String>::new());
    assert_eq!(check("## Summary\n\nThe container ran at 5 s per call (Observed 2026-09-13; Method: a stopwatch).\n"), Vec::<String>::new());
    assert_eq!(
        check("## Summary\n\nThe container ran at 5 s per call.\n").len(),
        1
    );
}

// A one-shot label covers its own clause, as a round's label does. Read over the whole paragraph, one `observed <date>` and the word
// `method` would let every figure of a list pass.
// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_one_shot_label_covers_its_own_clause_not_the_whole_paragraph() {
    let got = check("## Summary\n\nThe container ran at 5 s per call (observed 2026-09-13; method: a stopwatch). The suite took 81 s.\n");
    assert!(got.len() == 1 && got[0].contains("'81 s'"), "{got:?}");
    let got = check("## Review history\n\n- round 2: 32 min over 130 tasks (observed 2026-11-27, method: a stopwatch).\n- later, on the 4 h 51 min stall: one round.\n");
    assert!(got.len() == 1 && got[0].contains("'4 h"), "{got:?}");
    let got =
        check("## Summary\n\nIt took 81 s by one method. It was observed 2026-09-13 at 5 s.\n");
    assert!(got.len() == 1 && got[0].contains("'81 s'"), "{got:?}");
    assert_eq!(check("## Review history\n\n- round 2: 32 min (observed 2026-11-27; method: a stopwatch); then 9 s on this round's own run.\n- method: a stopwatch, observed 2026-11-28, 3 s.\n"), Vec::<String>::new());
}

// The label's `method: <how>` is asked for, not the bare word `method` beside a date.
// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_dated_clause_that_only_mentions_a_method_is_unlabeled() {
    for (said, refused) in [
        ("Observed 2026-12-01, the new method took 5 min.", true),
        ("It took 5 min (observed 2026-12-01, method: ).", true),
        (
            "It took 5 min (observed 2026-12-01, method: `wc -l`).",
            false,
        ),
    ] {
        let got = check(&format!("## Summary\n\n{said}\n"));
        assert_eq!(!got.is_empty(), refused, "{said}");
    }
}

// The refusal prints the label's form, and the form it prints passes. A writer told only to give "date and method" cannot guess it.
// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn the_refusal_prints_the_one_shot_label_it_accepts() {
    let para = "## Summary\n\nThe container ran at 5 s per call.\n";
    let said = check(para).join("\n");
    assert!(said.contains("`observed <YYYY-MM-DD>, method: <how it was measured>`"));
    let example = said
        .split("e.g. `")
        .nth(1)
        .and_then(|r| r.split('`').next());
    let labeled = para.replace(" call.", &format!(" call {}.", example.unwrap_or("none")));
    assert_eq!(check(&labeled), Vec::<String>::new(), "{labeled}");
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn it_reaches_an_old_feature_a_draft_with_no_tasks_and_passes_the_number_claim() {
    let old = measured(
        "## Summary\n\nIt costs 144 ms per command.\n",
        &entries(),
        None,
        236,
    );
    assert_eq!(check_measured_figures(&old).len(), 1);
    std::fs::remove_dir_all(old.join("tasks")).unwrap();
    assert_eq!(check_measured_figures(&old).len(), 1);
    let claimed = scratch("claimed");
    assert_eq!(check_measured_figures(&claimed), Vec::<String>::new());
}

#[test]
fn the_spec_template_does_not_trip_it() {
    let dir = scratch("template");
    let template = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../.tooling/templates/spec-template.md");
    std::fs::copy(template, dir.join("spec.md")).unwrap();
    assert_eq!(check_measured_figures(&dir), Vec::<String>::new());
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn varies_on_a_count_and_a_timing_with_no_quantity_fail() {
    let recorded = json!({"n": {"value": 560, "unit": "commands", "varies": true}, "t": {"value": 144, "unit": "ms", "varies": true}, "still": {"varies": false}, "zero": {"varies": 0}, "blank": {"varies": ""}, "none": {"varies": []}, "empty": {"varies": {}}, "null": {"varies": null}});
    let got = check_measured_figures(&measured("## Summary\n\nNothing.\n", &recorded, None, 239));
    assert_eq!(got.len(), 3);
    assert!(got[0].contains("'commands' counts things"));
    assert!(got[1].contains("no `quantity`"));
    let truthy = json!({"a": {"varies": [1], "unit": "ms", "quantity": "x"}, "b": {"varies": {"k": 1}, "unit": "s", "quantity": "x"}, "c": {"varies": "yes", "unit": "h", "quantity": "x"}, "d": {"varies": 2, "unit": "x", "quantity": "x"}});
    assert_eq!(
        check_measured_figures(&measured("## Summary\n\nNothing.\n", &truthy, None, 239)),
        Vec::<String>::new()
    );
}

#[test]
fn invalid_json_is_named_and_a_message_set_aside_by_what_it_says() {
    let dir = measured("## Summary\n\nNothing.\n", &entries(), None, 239);
    std::fs::write(dir.join("measurements.json"), "{").unwrap();
    let got = check_measured_figures(&dir);
    assert!(got[0].contains("not valid JSON") && is_check5(&got[0]) && !is_check5("anything else"));
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.figure_keyed.
#[test]
fn a_figure_appears_in_a_table_valued_record() {
    let value = json!({"drawn box at 1 ft/px": {"before": [16, 6], "after": [20, 10]}, "note": "the footing", "flag": true});
    assert!(appears(&value, "the frame 20 x 10 ft on its footing"));
    assert!(!appears(&value, "a 2 ft margin"));
    assert!(appears(&json!(3.26), "about 3.3 acres"));
    assert!(!appears(&json!("n/a"), "3 ft"));
    assert_eq!(recorded_numbers(&json!("1,034")), [1034.0]);
}

#[test]
fn a_size_in_gigabytes_is_a_figure_and_a_superscript_ends_none() {
    assert!(FIGURE.is_match("transcripts total 2.5 GB").unwrap());
    assert!(!FIGURE.is_match("a basin of 2,179 px\u{b2} here").unwrap());
    assert!(figure_source().contains("(?:minutes|"));
}
