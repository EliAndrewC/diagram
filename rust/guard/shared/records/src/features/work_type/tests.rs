// A task's type: read by the signs of its line, or as it is given, and where one is owed.

use super::*;
use l7r_os::tempdir::TempDir;

#[test]
fn a_type_is_read_by_the_signs_of_a_line_and_as_it_is_given() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    assert_eq!(of("- [ ] T1 [perf] a hook that is slow"), "Hook, Speed-up");
    assert_eq!(of("- [ ] T1 words"), "");
    for saves in [
        "token efficiency",
        "fewer tokens",
        "641k weighted tokens",
        "0.64 M tokens",
        "14 tokens a turn",
        "the prompt cache",
    ] {
        assert_eq!(of(&format!("- [ ] T1 {saves}")), "Token-efficiency");
    }
    assert_eq!(of("- [ ] T1 past 300,000 tokens, an escape token"), "");
    // in any case and with any space, each once
    assert_eq!(
        named(" speed-up,rule text , Speed-up").unwrap(),
        "Speed-up, Rule text"
    );
    assert_eq!(
        named("Hook, Other").unwrap_err(),
        format!("`Other` is no type of work: {}", all())
    );
    for none in ["", " , "] {
        assert_eq!(named(none).unwrap_err(), format!("no `type`: {}", all()));
    }
    assert!(all().starts_with("one or more of Hook, Lane, "));
}

// Would catch: a type given for what a line only names, as 228 open tasks were Rule text for a decision they named (S1578), or a sign that
// went with one of those though it shows the work.
#[test]
fn what_a_line_only_names_is_no_sign_of_its_type() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    for (line, types) in [
        // a guard's own file, against a shared crate, a suite's file and the hooks' launcher
        ("rust/guard/session/src/guards/review.rs refuses it", "Hook"),
        ("rust/guard/shared/hooks/src/guards/x.rs", "Hook"),
        ("builder_confine_hooks lets it by", "Hook"),
        ("rust/guard/shared/records/src/features/rulings.rs", ""),
        ("tests/hooks/queue.sh and make hooks-test", ""),
        ("scripts/hooks/l7r-hook starts it", ""),
        // the landing's lane, against a village's
        ("the lane stood still", "Lane"),
        ("rust/gate/crates/land_carry drops a row", "Lane"),
        ("[kind: local/map] a well stands in a lane", "Map"),
        ("a lane between two farmhouses and a grove", ""),
        ("l7r/diagram/ways draws a lane\nof 14 ft", ""),
        // a page of rules, against a decision the line names or an audit it cites
        ("docs/process/question-lists/types.md is wrong", "Rule text"),
        ("[kind: docs/tooling] a page put right", "Rule text"),
        ("SOME_RULE_KEPT is skipped", ""),
        ("docs/process/SOME_RULE_KEPT/why.md", ""),
        ("docs/process/audits/builder-agent.md found it", ""),
        // research is a search for new sources; writing in the record from what we hold is Rule text, and a tool of it neither
        ("a search pass on how wide a gate stood", "Research"),
        ("two research-pass runs, then search the web", "Research"),
        (
            "research/questions/0006.md by a new research pass",
            "Research",
        ),
        ("research/questions/0006.md put right", "Rule text"),
        ("briefs/c12 written", "Rule text"),
        ("rust/gate/crates/research skips a quote-check", ""),
        ("make record-owed and a page session", ""),
        // a thing moved or taken out, against one that is not
        ("the old layout is read no more", "Move"),
        ("two files renamed, one deleted", "Move"),
        ("a backup is not deleted", ""),
        // every crate of the reviews
        ("rust/gate/crates/review_owed counts one twice", "Review"),
    ] {
        assert_eq!(of(&format!("- [ ] S1 {line}")), types, "{line}");
    }
    // a common word is a sign where the work is named, and a path or a phrase of its own wherever it stands
    let far = "x ".repeat(110);
    for (says, near, past) in [
        ("the lane", "Lane", ""),
        ("a hand-in", "Lane", ""),
        ("one deleted", "Move", ""),
        ("the old layout", "Move", "Move"),
        ("make builder-done", "Lane", "Lane"),
    ] {
        assert_eq!(of(&format!("- [ ] S1 {says}")), near, "{says}");
        assert_eq!(of(&format!("- [ ] S1 {far}{says}")), past, "{says}");
    }
}

// Would catch: every finding a tier review carries typed Lane and Review by the words its title opens with, or one with no sign of its own
// left with no type, which the filing refuses.
#[test]
fn a_carried_finding_is_typed_by_what_it_says_and_not_by_its_title_s_opening() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    let on = "(edge, on 1db6bc82fd, 454 T10; carried, not fixed in place, 468 T165)";
    let by = "(edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads)";
    for (opening, says, types) in [
        (format!("finding f360 {on}"), "a flaky test", "Check"),
        (
            format!("the fix-up 48c4a2da2d's own finding f183 {by}"),
            "a flaky test",
            "Check",
        ),
        (format!("finding f360 {on}"), "a word", "Lane, Review"),
    ] {
        let line = format!("- [ ] T1 the tier review of batch lane-284: {opening} - {says}");
        assert_eq!(of(&line), types, "{line}");
    }
}

// Would catch: a type asked of a file before the move, or of a finished feature's; or none asked of a standalone task after it.
#[test]
fn a_type_is_owed_by_the_open_tasks_of_the_new_layout_alone() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    let d = TempDir::new("work-type");
    let at = At::Tree(&d);
    let home = "specs/open/standalone-tasks";
    std::fs::create_dir_all(d.join("specs/498-x")).unwrap();
    let owed = |dirs: [&str; 4]| dirs.map(|dir| owed_at(at, dir).unwrap());
    let dirs = [
        "specs/498-x/tasks",
        home,
        "specs/open/features/499-y/tasks",
        "specs/closed/features/1-z/tasks",
    ];
    assert_eq!(owed(dirs), [false, false, true, false]);
    std::fs::create_dir_all(d.join("specs/closed/features/1-z")).unwrap();
    assert_eq!(owed(dirs), [false, true, true, false]);
    assert!(owed_at(At::Rev(&d, "none"), home).is_err());
}
