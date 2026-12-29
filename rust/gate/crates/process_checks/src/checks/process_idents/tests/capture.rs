// The capture rules' two mechanical parts: a ticked task line marked `changes <IDENT>.<rule>` of a new-layout ident is refused unless
// that ident's history.md names its task (`history_on_change`), and the `process-format` bundle carries the text each history.md entry
// names, so a reason is judged against its source (`reasons_sourced`).

use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{ident, refused, run, GOOD};
use crate::checks::tests::{held as repo, put};
use karo_gate_core::ci::fixtures::task_files;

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

// Would catch the `rule` field of a task's own file passed over, for a rule it changes or adds, and a rule it only serves refused.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing.
#[test]
fn a_finished_task_s_field_is_read_as_the_marker_is() {
    let root = repo("pi-capture-field");
    new_ident(&root, "NEW_RULE");
    history(&root);
    let file = |n: u32, rule: &str| {
        let text = format!("---\nid: F483.T{n}\ntitle: t\nrule: {rule}\n---\n");
        let at = format!("specs/open/features/483-some-feature/tasks/closed/F483.T{n}.md");
        put(&root, &at, &text);
    };
    task_files(
        &root.join("specs/open/features/483-some-feature"),
        "# Tasks\n",
    );
    file(30, "serves NEW_RULE.the_rule");
    file(31, "adds COMING.a_rule: of no decision yet");
    file(32, "none: nothing of it moves");
    file(12, "adds NEW_RULE.the_rule: named in the history");
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    file(33, "serves NEW_RULE.the_rule; changes NEW_RULE.other_rule");
    file(34, "adds NEW_RULE.the_rule: a rule in a sentence");
    let out = run(&root, &[]);
    refused(&out, "483 T33 changes NEW_RULE.other_rule, and");
    refused(&out, "483 T34 changes NEW_RULE.the_rule, and");
    assert!(!out.stderr.contains("T33 changes NEW_RULE.the_rule"));
}

#[test]
fn a_ticked_line_changing_a_rule_wants_its_task_in_the_ident_s_history() {
    let root = repo("pi-capture-line");
    new_ident(&root, "NEW_RULE");
    ident(&root, "OLD_RULE", GOOD);
    history(&root);
    task_files(
        &root.join("specs/open/features/483-some-feature"),
        concat!(
            "- [x] T06 the first, changes `NEW_RULE.the_rule`\n",
            "- [x] T12 a continued id, changes NEW_RULE.the_rule\n",
            "- [ ] T20 open, changes `NEW_RULE.the_rule`\n",
            "- [x] T21 a citation alone, NEW_RULE.the_rule, no marker\n",
            "- [x] T22 an old-layout ident, changes `OLD_RULE.the_rule`\n",
            "- [-] T23 no box, changes `NEW_RULE.the_rule`\n",
            "- [x] T24ab no task, changes `NEW_RULE.the_rule`\n",
            "- [x] T no number, changes `NEW_RULE.the_rule`\n",
        ),
    );
    // a directory of no feature's form, and a feature's tasks with no marker, are passed over
    task_files(
        &root.join("specs/notes"),
        "- [x] T1 changes `NEW_RULE.the_rule`\n",
    );
    task_files(
        &root.join("specs/open/features/484-other"),
        "- [x] T1 nothing changed\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    put(
        &root,
        "specs/open/features/483-some-feature/tasks-done.md",
        "- [x] T07 the second, changes `NEW_RULE.the_rule`\n",
    );
    put(
        &root,
        "specs/open/features/483-some-feature/archive/tasks-done/001-T08-T08.md",
        "- [X] T08 archived, changes NEW_RULE.other_rule and more\n",
    );
    let out = run(&root, &[]);
    refused(
        &out,
        "specs/open/features/483-some-feature/tasks-done.md:1: 483 T07 changes NEW_RULE.the_rule, and docs/process/NEW_RULE/history.md names no 483 T07 - add the entry that weighs the change (Weighed, Taken, Rejected, Reopens), naming 483 T07 (docs/process/process-format.md `history_on_change`)",
    );
    refused(
        &out,
        "specs/open/features/483-some-feature/archive/tasks-done/001-T08-T08.md:1: 483 T08 changes NEW_RULE.other_rule",
    );
    assert!(out.stderr.contains("2 problem(s)"), "{}", out.stderr);
}

#[test]
fn a_bundle_carries_the_text_each_history_entry_names() {
    let root = repo("pi-capture-bundle");
    new_ident(&root, "NEW_RULE");
    history(&root);
    task_files(
        &root.join("specs/open/features/483-some-feature"),
        "- [x] T06 the first task's words\n- [ ] T110 not T11\n",
    );
    put(
        &root,
        "specs/open/features/483-some-feature/archive/tasks-done/001-T11-T11.md",
        "- [x] T011 the eleventh task's words\n",
    );
    put(
        &root,
        "specs/open/features/477-other/arbiter.jsonl",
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
            "- 483 T06 (specs/open/features/483-some-feature/tasks/closed/F483.T06.md): - [x] T06 [touches: none] the first task's words"
        ),
        "{sources}"
    );
    assert!(
        sources.contains("- 483 T11 (specs/open/features/483-some-feature/archive/tasks-done/001-T11-T11.md): - [x] T011 the eleventh task's words"),
        "{sources}"
    );
    assert!(
        sources.contains("- 483 T12: no task line found"),
        "{sources}"
    );
    assert!(
        sources.contains("- ask:some-ruling (specs/open/features/477-other/arbiter.jsonl): process fault - the reason - what to do"),
        "{sources}"
    );
    assert!(
        sources.contains("- ask:no-such-ruling: no ruling found"),
        "{sources}"
    );
    assert_eq!(sources.matches("- ask:some-ruling").count(), 1, "{sources}");
    assert!(!sources.contains("not T11"), "{sources}");
}

// A trigger's own capitals and underscores are its name: `ask:444-T02-field-round-15` read as `ask:444` would find no ruling, and
// the reason would reach the process-format agent with no source.
#[test]
fn a_trigger_with_capitals_and_underscores_resolves_to_its_ruling() {
    let root = repo("pi-capture-capitals");
    put(
        &root,
        "specs/open/features/444-some-feature/arbiter.jsonl",
        "{\"trigger\": \"ask:444\", \"ruling\": \"accept\", \"why\": \"the wrong one\"}\n{\"trigger\": \"ask:444-T02-field-round-15\", \"ruling\": \"process-fault\", \"why\": \"rounds past the accept\"}\n{\"trigger\": \"ask:444-T03-lane_wells-round-3\", \"ruling\": \"continue\", \"why\": \"one more\"}\n",
    );
    let said = super::super::capture::sources(
        &root,
        "## A stage's rounds (2026-10-28, ask:444-T02-field-round-15)\n\n- **Weighed**: by ask:444-T03-lane_wells-round-3.\n",
    );
    assert!(said.contains("- ask:444-T02-field-round-15 (specs/open/features/444-some-feature/arbiter.jsonl): process-fault - rounds past the accept"), "{said}");
    assert!(said.contains("- ask:444-T03-lane_wells-round-3 (specs/open/features/444-some-feature/arbiter.jsonl): continue - one more"), "{said}");
    assert!(!said.contains("the wrong one"), "{said}");
}

// A wrapped task box is its source whole: with its first line alone, the bundle would lack a ruling that stands on the lines after.
#[test]
fn a_wrapped_task_line_reaches_the_bundle_whole() {
    let root = repo("pi-capture-wrapped");
    put(
        &root,
        "specs/open/features/239-some-feature/tasks.md",
        "- [x] T17 the cutoff was put to a check\n      after it shipped and ruled NOT LEGITIMATE.\n\n      not the task's\n- [x] T18 the next task\n",
    );
    let said = super::super::capture::sources(
        &root,
        "## A cutoff (2026-09-01, 239 T17)\n\n- **Rejected**: ruled out.\n",
    );
    assert!(said.contains("- 239 T17 (specs/open/features/239-some-feature/tasks.md): - [x] T17 the cutoff was put to a check\n      after it shipped and ruled NOT LEGITIMATE.\n"), "{said}");
    assert!(
        !said.contains("not the task's") && !said.contains("the next task"),
        "{said}"
    );
}

// Every form a history entry names a plan decision in (`243 D1, D2`, `243 D3 to D5`, `485 plan D2, D5`, `461 plan D4`,
// `385 T118, D137`), a range read as each decision in it, and a feature's T ids or a bare D alone naming no decision.
#[test]
fn a_history_entry_s_decision_ids_are_read_in_every_form() {
    let ids = super::super::capture::decision_ids(
        "(243 D1, D2) (243 D3 to D5) (243 D1-D5) (485 plan D2/D5, and D7) (461 plan D4) (385 T118, D137) (461 T136, D21 step 3) (243 D9-D8) (243 D3a and D2) 483 T06, D60 bare",
    );
    let said: Vec<String> = ids.iter().map(|(f, d)| format!("{f} {d}")).collect();
    assert_eq!(
        said,
        [
            "243 D1", "243 D2", "243 D3", "243 D4", "243 D5", "485 D2", "485 D5", "485 D7",
            "461 D4", "385 D137", "461 D21", "243 D9", "243 D8", "243 D3a", "483 D60"
        ]
    );
}

// The block of each plan decision an entry names reaches the bundle fenced, as `make plan-section` prints it: from plan.md, or from
// plan-done.md for one that plan.md does not hold, else from spec.md or a part under spec/. One that cannot be found is said so.
#[test]
fn a_bundle_carries_each_named_plan_decision_s_block() {
    let root = repo("pi-capture-decisions");
    put(
        &root,
        "specs/open/features/243-some-feature/plan.md",
        "# Plan\n\n### D1 - the reviewer judges every block\n\nWhy: the author's labels miss the decisions.\n\n### D2 - no script finds them\n\nThe second.\n",
    );
    put(
        &root,
        "specs/open/features/243-some-feature/plan-done.md",
        "# Done\n\n**D3 - the push holds too** a draft plan is held.\n\n**D4 - the next one** not D3's.\n",
    );
    put(
        &root,
        "specs/open/features/243-some-feature/spec.md",
        "# Spec\n\n**D1 - the spec's D1, never read** while the plan holds one.\n\n**D7 - the spec decides** the gate holds.\n",
    );
    put(
        &root,
        "specs/open/features/243-some-feature/spec/01-part.md",
        "**D8 - a part decides** the push holds.\n",
    );
    let said = super::super::capture::sources(
        &root,
        "## The decisions (2026-09-13, 243 D1, D2)\n\n- **Taken**: every block (243 D1; 243 D3 and D6; 243 D7, D8).\n",
    );
    assert!(said.contains("- 243 D1 (specs/open/features/243-some-feature/plan.md):\n\n````text\n### D1 - the reviewer judges every block\n\nWhy: the author's labels miss the decisions.\n````\n"), "{said}");
    assert!(said.contains("- 243 D2 (specs/open/features/243-some-feature/plan.md):\n\n````text\n### D2 - no script finds them\n\nThe second.\n````\n"), "{said}");
    assert!(said.contains("- 243 D3 (specs/open/features/243-some-feature/plan-done.md):\n\n````text\n**D3 - the push holds too** a draft plan is held.\n````\n"), "{said}");
    assert!(said.contains("- 243 D7 (specs/open/features/243-some-feature/spec.md):\n\n````text\n**D7 - the spec decides** the gate holds.\n````\n"), "{said}");
    assert!(said.contains("- 243 D8 (specs/open/features/243-some-feature/spec/01-part.md):\n\n````text\n**D8 - a part decides** the push holds.\n````\n"), "{said}");
    assert!(!said.contains("never read"), "{said}");
    assert!(said.contains("- 243 D6: no plan decision found"), "{said}");
    assert!(!said.contains("not D3's"), "{said}");
    assert_eq!(said.matches("- 243 D1 ").count(), 1, "{said}");
}

// Catches a finished standalone task, or a feature's that is a file of its own, whose changed rule no entry weighs and no check names,
// and one that an entry names by its id alone refused all the same.
#[test]
fn a_task_that_is_a_file_changing_a_rule_wants_its_entry_too() {
    let root = repo("pi-capture-file");
    new_ident(&root, "NEW_RULE");
    history(&root);
    let text = |id: &str| {
        format!("---\nid: {id}\ntitle: it changes `NEW_RULE.the_rule`\ntype: Lane\n---\n\nWhy.\n")
    };
    let alone = |state: &str, id: &str| format!("specs/{state}/standalone-tasks/{id}.md");
    put(&root, &alone("open", "S1"), &text("S1"));
    put(&root, &alone("closed", "S2"), &text("S2"));
    let own = "specs/open/features/483-some-feature/tasks/closed/F483.T09.md";
    put(&root, own, &text("F483.T09"));
    let out = run(&root, &[]);
    refused(&out, &format!("{}:1: standalone S2 changes NEW_RULE.the_rule, and docs/process/NEW_RULE/history.md names no standalone S2", alone("closed", "S2")));
    refused(&out, &format!("{own}:1: 483 T09 changes NEW_RULE.the_rule"));
    assert!(!out.stderr.contains("S1"), "{}", out.stderr);
    let file = format!("{DIR}/NEW_RULE/history.md");
    let was = std::fs::read_to_string(root.join(&file)).unwrap();
    put(&root, &file, &was.replace("483 T11, T12", "483 T09, S2"));
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let refs = std::fs::read_to_string(root.join(format!("{DIR}/NEW_RULE/refs.json"))).unwrap();
    assert!(refs.contains("\"S2\""), "{refs}");
    // a late note's lettered task is one of its own: its host's entry is not its, and one that names it is
    put(&root, &alone("closed", "S2a"), &text("S2a"));
    refused(&run(&root, &[]), "standalone S2a changes NEW_RULE.the_rule");
    put(
        &root,
        &file,
        &was.replace("483 T11, T12", "483 T09, S2, S2a"),
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let refs = std::fs::read_to_string(root.join(format!("{DIR}/NEW_RULE/refs.json"))).unwrap();
    assert!(refs.contains("\"S2a\""), "{refs}");
}

// Would catch an entry that names its task by the whole id `F483.T06`, as FEATURE_NAMED_BY_NUMBER teaches it, taken as no entry of that
// task (498 T14, 2026-12-26), and the text it names left out of the bundle.
#[test]
fn a_whole_id_names_its_task_as_the_spaced_one_does() {
    use super::super::capture::{decision_ids, ids, last_id};
    let named: Vec<String> = ids("F483.T06, T07 and 483 T06, F484.T8, F485.T9; G483.T1, F1483.T2")
        .into_iter()
        .map(|(.., id)| id)
        .collect();
    assert_eq!(named, ["483 T06", "483 T07", "484 T8", "485 T9"]);
    assert_eq!(last_id("F483.T06 (its"), Some(("483", "T06")));
    let both = decision_ids("F461.T136, D21 and F485 D2");
    let want = [("461", "D21"), ("485", "D2")].map(|(f, d)| (f.to_owned(), d.to_owned()));
    assert_eq!(both, want);

    let root = repo("pi-capture-whole-id");
    new_ident(&root, "NEW_RULE");
    history(&root);
    let at = format!("{DIR}/NEW_RULE/history.md");
    let entry = std::fs::read_to_string(root.join(&at)).unwrap();
    put(
        &root,
        &at,
        &entry.replace("483 T06)", "F483.T06; F483.T06's plan section)"),
    );
    task_files(
        &root.join("specs/open/features/483-some-feature"),
        "- [x] T06 the first, changes `NEW_RULE.the_rule`\n",
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let refs = std::fs::read_to_string(root.join(format!("{DIR}/NEW_RULE/refs.json"))).unwrap();
    assert!(refs.contains("\"483 T06\"") && !refs.contains("F483"));
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let out = run(&root, &["--format-bundle", "--idents", "NEW_RULE"]);
    let path = out.stdout.split("Read the bundle ").nth(1).unwrap();
    let text = std::fs::read_to_string(path.split(" and rule").next().unwrap()).unwrap();
    assert!(
        text.contains("- 483 T06 (specs/open/features/483-some-feature/tasks/closed/F483.T06.md)")
    );
    assert!(text.contains("483 T06's plan section"), "{text}");
}
