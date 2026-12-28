// The writer's source reaches a decision's tasks from before it had a name: a source chosen by the ident's name alone would miss
// the tasks that decided it before the ident existed.

use super::super::bundles::writer;
use crate::checks::process_idents::DIR;
use crate::checks::tests::{commit, git, held, put};
use l7r_gate_core::ci::fixtures::task_files;

// Asserts DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources, FEATURE_NAMED_BY_NUMBER.number_not_path.
#[test]
fn the_writer_reaches_tasks_its_code_s_commits_and_its_own_files_name_but_never_history_s() {
    let root = held("hq-trace");
    let dir = format!("{DIR}/OLD_RULE");
    // the code that enforces it, committed under a task that never names the ident
    put(
        &root,
        "rust/guard/x.rs",
        "// PROCESS: `OLD_RULE` - the rule\n",
    );
    put(
        &root,
        &format!("{dir}/refs.json"),
        "{\"citations\": [{\"file\": \"rust/guard/x.rs\"}], \"names\": []}\n",
    );
    put(&root, &format!("{dir}/why.md"), "Weighed in F470.T13.\n");
    put(
        &root,
        &format!("{dir}/history.md"),
        "- 462 T9: HISTORY-ONLY.\n",
    );
    put(
        &root,
        &format!("{dir}/measurements/results/2026-12-09T08-13-54Z/n.tsv"),
        "463 T4\n",
    );
    put(
        &root,
        "specs/open/features/461-a/archive/tasks-done/001-T255.md",
        "- [x] T255 a guard\n",
    );
    task_files(
        &root.join("specs/open/features/470-b"),
        "- [x] T13 the coordinator\n- [ ] T130 other\n",
    );
    task_files(
        &root.join("specs/open/features/462-c"),
        "- [x] T9 history's own\n",
    );
    task_files(
        &root.join("specs/open/features/463-d"),
        "- [x] T4 a measurement's\n",
    );
    commit(&root);
    put(
        &root,
        "rust/guard/x.rs",
        "// PROCESS: `OLD_RULE` - the rule, held\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "461 T255: the guard built"]);
    let out = root.join("bundles");
    let text =
        std::fs::read_to_string(writer(&root, "OLD_RULE", &out, false, None).unwrap()).unwrap();
    let traced = text
        .split("## Before it had a name")
        .nth(1)
        .unwrap_or_default();
    assert!(
        traced.contains("- 461 T255: specs/open/features/461-a/archive/tasks-done/001-T255.md"),
        "{text}"
    );
    assert!(
        traced.contains("- 470 T13: specs/open/features/470-b/tasks/closed/F470.T13.md"),
        "{text}"
    );
    assert!(
        !text.contains("462 T9") && !text.contains("463 T4"),
        "{text}"
    );
}

#[test]
fn a_traced_task_with_no_box_is_named_unfound_and_an_ident_with_no_trace_says_so() {
    let root = held("hq-trace-none");
    let dir = format!("{DIR}/LONE_RULE");
    put(&root, &format!("{dir}/why.md"), "Decided in 999 T1.\n");
    put(&root, &format!("{dir}/history.md"), "- none\n");
    commit(&root);
    let out = root.join("bundles");
    let text =
        std::fs::read_to_string(writer(&root, "LONE_RULE", &out, false, None).unwrap()).unwrap();
    assert!(text.contains("- 999 T1: no task box found"), "{text}");
    let lone = held("hq-trace-bare");
    put(&lone, &format!("{DIR}/BARE_RULE/history.md"), "- none\n");
    let text =
        std::fs::read_to_string(writer(&lone, "BARE_RULE", &out, false, None).unwrap()).unwrap();
    assert!(
        text.contains("## Before it had a name\n\n- none found"),
        "{text}"
    );
}

// The ident's own subdirectories are read too, and an id with no task number, or one running on into a word, is no id.
#[test]
fn a_subdirectory_s_ids_are_traced_and_a_half_id_is_not() {
    let root = held("hq-trace-sub");
    let dir = format!("{DIR}/DEEP_RULE");
    put(&root, &format!("{dir}/history.md"), "- none\n");
    put(
        &root,
        &format!("{dir}/notes/more.md"),
        "Weighed in 470 T13; not 471 T, nor 472 T5b.\n",
    );
    task_files(
        &root.join("specs/open/features/470-b"),
        "- [x] T13 the coordinator\n",
    );
    commit(&root);
    let out = root.join("bundles");
    let text =
        std::fs::read_to_string(writer(&root, "DEEP_RULE", &out, false, None).unwrap()).unwrap();
    let traced = text
        .split("## Before it had a name")
        .nth(1)
        .unwrap_or_default();
    assert!(
        traced.contains("- 470 T13: specs/open/features/470-b/tasks/closed/F470.T13.md"),
        "{text}"
    );
    assert!(
        !traced.contains("471 T") && !traced.contains("472 T5"),
        "{text}"
    );
}

// A search for the ident in backticks alone would trace nothing from code that `make process-cite` has rewritten; one for its bare
// letters would take a longer ident that opens with it.
// Asserts DECISION_TESTED_BY_BLIND_QUIZ.key_from_sources, FEATURE_NAMED_BY_NUMBER.number_not_path.
#[test]
fn a_bare_citation_is_traced_in_each_form_and_a_longer_ident_s_is_not() {
    let root = held("hq-trace-forms");
    put(&root, &format!("{DIR}/BARE_CITED/history.md"), "- none\n");
    let p = "PROCESS";
    for (file, text) in [
        (
            "rust/guard/a.rs",
            format!("// {p}: BARE_CITED\n// 901 T1\n"),
        ),
        (
            "rust/guard/b.rs",
            format!("// {p}: OTHER_RULE, BARE_CITED.held\n// 902 T1\n"),
        ),
        (
            "scripts/c.sh",
            format!("# {p}: BARE_CITED.held\n# 903 T1\n"),
        ),
        (
            "rust/guard/d.rs",
            format!("// {p}: `BARE_CITED`\n// 904 T1\n"),
        ),
        (
            "rust/guard/e.rs",
            format!("// {p}: BARE_CITED_LONGER\n// 905 T1\n"),
        ),
        ("rust/guard/f.rs", "// BARE_CITED\n// 906 T1\n".to_owned()),
    ] {
        put(&root, file, &text);
    }
    commit(&root);
    let traced = super::super::trace::traced(&root, "BARE_CITED");
    let want: Vec<String> = (901..=904)
        .map(|n| format!("- {n} T1: no task box found"))
        .collect();
    assert_eq!(traced, want);
}
