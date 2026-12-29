// `make procedure-sort` classes a run's findings as `make procedure-close` does.

use super::super::sort::sorted;
use super::*;

const CARD: &str = "docs/process/X_Y/CLAUDE.md";

// Three runs of X_Y, "Came back." in the second's text alone, and the third run's verdict with `extra` saved: the root, the
// verdict's path and its text.
fn three_runs(extra: &str) -> (karo_os::tempdir::TempDir, String, String) {
    let root = repo();
    bundle(
        &root,
        "20261201T000000Z",
        "X_Y",
        &[(CARD, "From the start.\n")],
    );
    bundle(&root, "20261202T000000Z", "X_Y", &[(CARD, "Came\nback.\n")]);
    let third = bundle(&root, "20261203T000000Z", "X_Y", &[(CARD, "Other.\n")]);
    let count = extra.matches(": BROKEN").count();
    let text = format!("BUNDLE: {third}\nprocess-format: X_Y - {count} finding(s)\n{extra}");
    let file = root.join("verdict").display().to_string();
    std::fs::write(&file, &text).unwrap();
    (root, file, text)
}

// The fault: words that stood at an earlier run, were gone at the next and came back were new ground to the close-out's sort and
// old text to its record. Here they stood at run 1 alone or at run 2 alone, and the sort and the record give one answer on each.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.order_is_code.
#[test]
fn the_sort_and_the_record_class_words_that_came_back_alike() {
    for (words, old) in [
        ("From the start.", true),
        ("Came back.", true),
        ("Never seen.", false),
    ] {
        let (root, file, text) = three_runs(&broken(CARD, words));
        let projects = root.join("projects");
        let new = root.join("new").display().to_string();
        let said = sorted(&root, &projects, "X_Y", &file, &new).unwrap();
        assert_eq!(said.contains("1 old"), old, "{said}");
        let passes = new_ground_run(&root.join(".git"), &projects, "X_Y", &text).is_some();
        assert_eq!(passes, !old, "{words}");
    }
}

// The new ground is a verdict of its own, its blocks verbatim and no other line of the reply in it; the old findings are printed,
// each with the first run that saw it, and one with no words cannot be classed, so it is the arbiter's too.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.order_is_code.
#[test]
fn the_new_ground_is_written_and_the_old_printed() {
    let fresh = broken(CARD, "Never seen.");
    let extra = format!(
        "{}{fresh}terse_card: HOLDS\nold rule: \"x\" - KEPT in y\nno_words: BROKEN\nAT: {CARD}, line 1\n",
        broken(CARD, "Came back.")
    );
    let (root, file, _) = three_runs(&extra);
    let new = root.join("new").display().to_string();
    let said = sorted(&root, &root.join("projects"), "X_Y", &file, &new).unwrap();
    let old = format!("no_title at {CARD}: \"Came back.\" (first seen in run 20261202T000000Z)\nno_words at {CARD}: \"(no WORDS)\" (cannot be classed)\n");
    assert_eq!(said, format!("procedure-sort: X_Y - 1 new ground, written to {new}; 2 old, for the round arbiter\n{old}"));
    let written = std::fs::read_to_string(&new).unwrap();
    let (head, body) = written.split_once("\n\n").unwrap();
    assert!(
        head.ends_with("/20261203T000000Z/X_Y.md\nprocess-format: X_Y - 1 finding(s)"),
        "{head}"
    );
    assert_eq!(body, fresh);
}

// What cannot be sorted is refused and nothing written: above all a verdict naming no run, whose every finding would otherwise pass
// as new ground.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.order_is_code.
#[test]
fn a_verdict_that_cannot_be_sorted_is_refused() {
    let found = broken(CARD, "Came back.");
    let (root, file, text) = three_runs(&found);
    let new = root.join("new").display().to_string();
    let sort =
        |ident: &str, file: &str, new: &str| run(&root, &["procedure-sort", ident, file, new]);
    let unnamed = text.split_once('\n').unwrap().1.to_owned();
    for (text, why) in [
        (unnamed, "names no process-format bundle"),
        (text.replace(&found, ""), "rules no rule BROKEN"),
        (
            text.replace("X_Y - ", "Z - "),
            "is no process-format verdict on X_Y",
        ),
    ] {
        std::fs::write(&file, text).unwrap();
        let said = sort("X_Y", &file, &new);
        assert_eq!(said.code, 1);
        assert!(said.stdout.contains(why), "{}", said.stdout);
    }
    assert_eq!(sort("X_Y", "/nonexistent/v", &new).code, 1);
    assert!(!std::path::Path::new(&new).exists());
    std::fs::write(&file, &text).unwrap();
    assert_eq!(sort("X_Y", &file, "/nonexistent/new").code, 1);
    assert_eq!(sort("X_Y", &file, &new).code, 0);
    assert_eq!(run(&root, &["procedure-sort", "X_Y"]).code, 2);
}
