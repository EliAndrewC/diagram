// The capture rules' two mechanical parts (feature 483 T29; spec US8 scenario 5, FR-032; plan D16): a ticked task line marked
// `changes <IDENT>.<rule>` of a new-layout ident is refused unless that ident's history.md names its task (`history_on_change`),
// and the `process-format` bundle carries the text each history.md entry names, so a reason is judged against its source
// (`reasons_sourced`).

use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{ident, refused, run, GOOD};
use crate::checks::tests::{put, repo};

// The history entry `new_ident` writes names `483 T06`; this one names `483 T11, T12` beside it, a bare id after a comma
// continuing its feature.
fn history(root: &std::path::Path) {
    put(
        root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n\n- `the_rule`: one.\n- `other_rule`: two.\n"),
    );
    put(
        root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## A choice (2026-12-08, 483 T06)\n\n- **Taken**: the choice.\n- **Measurements**:\n  - `2026-12-09T08-13-54Z` - its counts.\n\n## Another (2026-12-10, 483 T11, T12)\n\n- **Weighed**: one or two, by ruling ask:some-ruling.\n- **Taken**: two, ask:some-ruling again and ask:no-such-ruling.\n",
    );
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
}

#[test]
fn a_ticked_line_changing_a_rule_wants_its_task_in_the_ident_s_history() {
    let root = repo("pi-capture-line");
    new_ident(&root, "NEW_RULE");
    ident(&root, "OLD_RULE", GOOD);
    history(&root);
    put(
        &root,
        "specs/483-some-feature/tasks.md",
        concat!(
            "- [x] T06 the first, changes `NEW_RULE.the_rule`\n",
            "- [x] T12 a continued id, changes NEW_RULE.the_rule\n",
            "- [ ] T20 open, changes `NEW_RULE.the_rule`\n",
            "- [x] T21 a citation alone, NEW_RULE.the_rule, no marker\n",
            "- [x] T22 an old-layout ident, changes `OLD_RULE.the_rule`\n",
            "- [-] T23 no box, changes `NEW_RULE.the_rule`\n",
            "- [x] T24a no task, changes `NEW_RULE.the_rule`\n",
            "- [x] T no number, changes `NEW_RULE.the_rule`\n",
        ),
    );
    // a directory of no feature's form, and a feature's tasks with no marker, are passed over
    put(
        &root,
        "specs/notes/tasks.md",
        "- [x] T1 changes `NEW_RULE.the_rule`\n",
    );
    put(
        &root,
        "specs/484-other/tasks.md",
        "- [x] T1 nothing changed\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    put(
        &root,
        "specs/483-some-feature/tasks-done.md",
        "- [x] T07 the second, changes `NEW_RULE.the_rule`\n",
    );
    put(
        &root,
        "specs/483-some-feature/archive/tasks-done/001-T08-T08.md",
        "- [X] T08 archived, changes NEW_RULE.other_rule and more\n",
    );
    let out = run(&root, &[]);
    refused(
        &out,
        "specs/483-some-feature/tasks-done.md:1: 483 T07 changes NEW_RULE.the_rule, and docs/process/NEW_RULE/history.md names no 483 T07 - add the entry that weighs the change (Weighed, Taken, Rejected, Reopens), naming 483 T07 (docs/process/process-format.md `history_on_change`)",
    );
    refused(
        &out,
        "specs/483-some-feature/archive/tasks-done/001-T08-T08.md:1: 483 T08 changes NEW_RULE.other_rule",
    );
    assert!(out.stderr.contains("2 problem(s)"), "{}", out.stderr);
}

#[test]
fn a_bundle_carries_the_text_each_history_entry_names() {
    let root = repo("pi-capture-bundle");
    new_ident(&root, "NEW_RULE");
    history(&root);
    put(
        &root,
        "specs/483-some-feature/tasks.md",
        "- [x] T06 the first task's words\n- [ ] T110 not T11\n",
    );
    put(
        &root,
        "specs/483-some-feature/archive/tasks-done/001-T11-T11.md",
        "- [x] T011 the eleventh task's words\n",
    );
    put(
        &root,
        "specs/477-other/arbiter.jsonl",
        "{\"trigger\": \"ask:other\", \"ruling\": \"accept\", \"why\": \"no\"}\nnot json\n{\"trigger\": \"ask:some-ruling\", \"ruling\": \"process fault\", \"why\": \"the reason\", \"what\": \"what to do\"}\n",
    );
    let out = run(&root, &["--format-bundle", "--idents", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let path = out
        .stdout
        .lines()
        .find_map(|l| l.split("Read the bundle ").nth(1))
        .and_then(|l| l.split(" and rule").next())
        .unwrap()
        .to_owned();
    let text = std::fs::read_to_string(path).unwrap();
    let sources = text
        .split("## The sources history.md's entries name")
        .nth(1)
        .unwrap();
    assert!(
        sources.contains("### A choice (2026-12-08, 483 T06)"),
        "{sources}"
    );
    assert!(
        sources.contains(
            "- 483 T06 (specs/483-some-feature/tasks.md): - [x] T06 the first task's words"
        ),
        "{sources}"
    );
    assert!(
        sources.contains("- 483 T11 (specs/483-some-feature/archive/tasks-done/001-T11-T11.md): - [x] T011 the eleventh task's words"),
        "{sources}"
    );
    assert!(
        sources.contains("- 483 T12: no task line found"),
        "{sources}"
    );
    assert!(
        sources.contains("- ask:some-ruling (specs/477-other/arbiter.jsonl): process fault - the reason - what to do"),
        "{sources}"
    );
    assert!(
        sources.contains("- ask:no-such-ruling: no ruling found"),
        "{sources}"
    );
    assert_eq!(sources.matches("- ask:some-ruling").count(), 1, "{sources}");
    assert!(!sources.contains("not T11"), "{sources}");
}

// A trigger's own capitals and underscores are its name (485 T152): `ask:444-T02-field-round-15` was read as `ask:444` and found
// no ruling, so its history entry's reason reached the process-format agent unsourced.
#[test]
fn a_trigger_with_capitals_and_underscores_resolves_to_its_ruling() {
    let root = repo("pi-capture-capitals");
    put(
        &root,
        "specs/444-some-feature/arbiter.jsonl",
        "{\"trigger\": \"ask:444\", \"ruling\": \"accept\", \"why\": \"the wrong one\"}\n{\"trigger\": \"ask:444-T02-field-round-15\", \"ruling\": \"process-fault\", \"why\": \"rounds past the accept\"}\n{\"trigger\": \"ask:444-T03-lane_wells-round-3\", \"ruling\": \"continue\", \"why\": \"one more\"}\n",
    );
    let said = super::super::capture::sources(
        &root,
        "## A stage's rounds (2026-10-28, ask:444-T02-field-round-15)\n\n- **Weighed**: by ask:444-T03-lane_wells-round-3.\n",
    );
    assert!(said.contains("- ask:444-T02-field-round-15 (specs/444-some-feature/arbiter.jsonl): process-fault - rounds past the accept"), "{said}");
    assert!(said.contains("- ask:444-T03-lane_wells-round-3 (specs/444-some-feature/arbiter.jsonl): continue - one more"), "{said}");
    assert!(!said.contains("the wrong one"), "{said}");
}
