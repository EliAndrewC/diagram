// The procedure tag read and placed, a procedure file's three parts and `replaces:` line checked, a name found by its file or on
// [`LISTED`].

use super::{
    check, conversion_records, find, is_conversion_record, is_name, of, parse, tagged, Replaces,
    DIR, LISTED,
};

// A conversion's own records: the feature's in its directory, with the archive's `-done` files the rulings' directory and the three the roll-over
// and the archive write, and the two claims triages'.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn a_conversion_s_own_records_are_its_feature_s_and_the_two_triages() {
    karo_project::testkit::shop();
    assert_eq!(
        conversion_records("specs/open/features/9001-x"),
        [
            "specs/open/features/9001-x/tasks.md",
            "specs/open/features/9001-x/plan.md",
            "specs/open/features/9001-x/plan-done.md",
            "specs/open/features/9001-x/tasks-done.md",
            "specs/open/features/9001-x/arbiter.jsonl",
            "specs/open/features/9001-x/rulings/",
            "specs/open/features/9001-x/plan/",
            "specs/open/features/9001-x/tasks/",
            "specs/open/features/9001-x/archive/",
            "docs/process/claims-index.json",
            "docs/process/claims-blocks.json",
            "docs/generated/claims-index.json",
            "docs/generated/claims-pages.json",
            ".tooling/logs/shop-words.jsonl",
            ".tooling/logs/shop-skips.jsonl",
        ]
    );
    // each listed where the feature stands, and each known as its record there
    for dir in ["specs/open/features/9001-x", "specs/closed/features/9001-x"] {
        let listed = conversion_records(dir);
        assert_eq!(listed[0], format!("{dir}/tasks.md"));
        assert_eq!(listed[8], format!("{dir}/archive/"));
        assert!(listed.iter().all(|r| is_conversion_record("9001-x", r)));
    }
}

// A record is matched whole, a directory of records with every file under it, a closing `/` ignored; another feature's, a name merely
// beginning with a record's, and the feature's other files are no record.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn a_file_under_a_records_directory_is_a_record() {
    for p in [
        "specs/open/features/9001-x/plan.md",
        "specs/open/features/9001-x/plan/03-t15.md",
        "specs/open/features/9001-x/tasks/",
        "specs/open/features/9001-x/tasks",
        "specs/open/features/9001-x/archive/plan/01-t1.md",
        "docs/process/claims-index.json",
        // Wherever the feature stands.
        "specs/open/features/9001-x/tasks.md",
        "specs/closed/features/9001-x/tasks/F9001.T1.md",
    ] {
        assert!(is_conversion_record("9001-x", p), "{p}");
    }
    for p in [
        "specs/open/features/9001-y/plan/03-t15.md",
        "specs/open/features/9001-x/planned/a.md",
        "specs/open/features/9001-x/plan.md.bak",
        "specs/open/features/9001-x/spec.md",
        "specs/open/features/9001-x",
    ] {
        assert!(!is_conversion_record("9001-x", p), "{p}");
    }
}

// Catches a standalone conversion's own records refused as out of its scope, and another feature's, or a file beside them, let in.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn the_standalone_tasks_records_are_a_standalone_conversion_s() {
    let of = |p: &str| is_conversion_record("standalone-tasks", p);
    for p in [
        "specs/open/standalone-tasks/arbiter.jsonl",
        "specs/open/standalone-tasks/S12.md",
        "specs/closed/standalone-tasks/S7.md",
        "docs/process/claims-index.json",
    ] {
        assert!(of(p), "{p}");
    }
    for p in [
        "specs/open/standalone-tasks/notes.md",
        "specs/open/standalone-tasks/plan-review.json",
        "specs/open/standalone-tasks-old/arbiter.jsonl",
        "specs/open/features/9001-x/arbiter.jsonl",
        "specs/open/features/9001-x/tasks/F9001.T1.md",
    ] {
        assert!(!of(p), "{p}");
    }
}

// Catches a feature's conversion refused for a finding it filed as a standalone task, by the command `make task-add` prints where the
// feature is full; and the home's other files let in with it.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn a_standalone_task_s_file_is_a_feature_conversion_s_record_too() {
    for p in [
        "specs/open/standalone-tasks/S12.md",
        "specs/closed/standalone-tasks/S7.md",
    ] {
        assert!(is_conversion_record("9001-x", p), "{p}");
    }
    for p in [
        "specs/open/standalone-tasks/arbiter.jsonl",
        "specs/open/standalone-tasks/notes.md",
    ] {
        assert!(!is_conversion_record("9001-x", p), "{p}");
    }
}

// A file in the shape of `process-decision-conversion.md`: prose and a PROCESS comment before the first part, and pitfall lines nested
// under the steps of every part, the close-out's among them.
const WHOLE: &str = "# The x procedure\n\nLoad this file when: ...\n\n<!-- PROCESS: GUESS -->\n\n## Opening check\n\nreplaces: plan review\n\nRun first.\n\n- The task line names one ident.\n  - A change past it is not of this kind.\n\n## Working checklist\n\n- Read each source once.\n  - Pitfall: reading took 30%.\n\nThe builder hands in.\n\n## Close-out\n\n<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE -->\n\n- process-format under its stopping rule.\n  - Pitfall: 27 of 31 findings fell on old text.\n- The record: `make procedure-close F=<feature> T=<task>`.\n";

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn a_whole_file_is_read_into_its_three_parts_its_pitfalls_kept() {
    let p = parse("x", WHOLE).unwrap();
    assert_eq!((p.name.as_str(), p.replaces), ("x", Replaces::PlanReview));
    assert!(p.parts[0].contains("replaces: plan review") && p.parts[0].contains("- The task line"));
    assert!(p.parts[1].contains("  - Pitfall: reading took 30%.") && !p.parts[1].contains("## "));
    assert!(p.parts[2].contains("  - Pitfall: 27 of 31") && p.parts[2].ends_with("T=<task>`.\n"));
    // replaces: nothing asks no recorder
    let p = parse(
        "y",
        &WHOLE
            .replace("plan review\n", "nothing\n")
            .replace("make procedure-close", "make x"),
    )
    .unwrap();
    assert_eq!(p.replaces, Replaces::Nothing);
    // a heading inside a fence is the part's text, no heading
    let fenced = WHOLE.replace("The builder hands in.", "```\n## Not a part\n```");
    assert!(parse("x", &fenced).unwrap().parts[1].contains("## Not a part"));
}

// Asserts PROCEDURE_BY_TASK_KIND.close_out_replaces_review.
#[test]
fn each_part_missing_or_out_of_order_and_each_bad_replaces_line_is_refused() {
    let refused = |text: &str| parse("x", text).unwrap_err();
    assert_eq!(refused("# x\n"), "its `## ` headings are none, not the three parts in order: Opening check, Working checklist, Close-out");
    let swapped = WHOLE
        .replace("## Working checklist", "## TEMP")
        .replace("## Close-out", "## Working checklist")
        .replace("## TEMP", "## Close-out");
    assert!(refused(&swapped)
        .starts_with("its `## ` headings are Opening check, Close-out, Working checklist,"));
    assert!(
        refused(&WHOLE.replace("## Close-out", "## Close-out\n\n- a\n\n## More"))
            .contains("Close-out, More, not")
    );
    assert_eq!(
        refused(&WHOLE.replace("replaces: plan review\n", "")),
        "no `replaces:` line under `## Opening check`: write `replaces: plan review` or `replaces: nothing`"
    );
    assert_eq!(
        refused(&WHOLE.replace("replaces: plan review", "replaces: the review")),
        "`replaces: the review` under `## Opening check` says neither `plan review` nor `nothing`"
    );
    assert_eq!(
        refused(&WHOLE.replace("Run first.", "replaces: nothing")),
        "2 `replaces:` lines under `## Opening check`: write one"
    );
    // a replaces: line under another part is no opening's
    assert!(refused(
        &WHOLE
            .replace("replaces: plan review\n", "")
            .replace("- Read each", "replaces: nothing\n- Read each")
    )
    .starts_with("no `replaces:` line"));
    assert_eq!(
        refused(&WHOLE.replace(
            "- Read each source once.\n  - Pitfall: reading took 30%.\n",
            ""
        )),
        "`## Working checklist` holds no step (a list line `- `)"
    );
    assert_eq!(
        refused(&WHOLE.replace("make procedure-close", "make done")),
        "`replaces: plan review`, and its `## Close-out` names no `make procedure-close`, which records it as the plan review's verdict is: name it, or write `replaces: nothing`"
    );
}

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn a_line_s_tag_is_read_and_written_after_its_leading_tags() {
    assert_eq!(of("- [ ] T01 [kind: docs/tooling] x"), None);
    assert_eq!(
        of("- [ ] T01 [kind: docs/tooling] [procedure: process-decision-conversion] x"),
        Some(Ok("process-decision-conversion".to_owned()))
    );
    assert_eq!(
        of("x [procedure: Big One] y"),
        Some(Err(
            "`Big One` is no procedure name (lowercase letters, digits and hyphens)".to_owned()
        ))
    );
    assert_eq!(
        of("x [procedure: y"),
        Some(Err("the tag [procedure: ...] has no closing `]`".to_owned()))
    );
    assert_eq!(
        tagged("[bugfix] [kind: local/tooling] the gate", "tooling"),
        "[bugfix] [kind: local/tooling] [procedure: tooling] the gate"
    );
    assert_eq!(
        tagged("the gate", "research"),
        "[procedure: research] the gate"
    );
    assert!(is_name("a-1") && !is_name("") && !is_name("CLAUDE") && !is_name("a_b"));
}

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn a_name_is_found_by_its_file_or_us3_s_list_and_refused_with_neither() {
    let d = karo_os::tempdir::TempDir::new("guard-procedure-find");
    let root = d.path();
    // no directory: no file checked, a listed name runs the default, another is refused
    assert_eq!(check(root), Ok(vec![]));
    assert_eq!(find(root, LISTED[0]), Ok(None));
    assert_eq!(
        find(root, "conversion").unwrap_err(),
        "`conversion` has no procedure file (docs/process/procedures/conversion.md) and is none of the kinds that run the default until theirs is written (research, implementation, tooling, documentation)"
    );
    assert!(find(root, "../x")
        .unwrap_err()
        .contains("is no procedure name"));
    std::fs::create_dir_all(root.join(DIR)).unwrap();
    std::fs::write(root.join(DIR).join("conversion.md"), WHOLE).unwrap();
    std::fs::write(
        root.join(DIR).join("CLAUDE.md"),
        "# the index, no procedure\n",
    )
    .unwrap();
    std::fs::write(root.join(DIR).join("notes.txt"), "no procedure\n").unwrap();
    assert_eq!(
        find(root, "conversion").unwrap().unwrap().replaces,
        Replaces::PlanReview
    );
    assert_eq!(check(root), Ok(vec!["conversion".to_owned()]));
    // a listed name with a file is read from it, and a broken file is refused by name
    std::fs::write(root.join(DIR).join("research.md"), "# r\n").unwrap();
    let why = "docs/process/procedures/research.md: its `## ` headings are none, not the three parts in order: Opening check, Working checklist, Close-out";
    assert_eq!(find(root, "research").unwrap_err(), why);
    assert_eq!(check(root), Err(vec![why.to_owned()]));
}
