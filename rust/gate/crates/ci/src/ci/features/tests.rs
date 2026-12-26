// A named, complete feature; what holds a landing is read from the clone's active task.

use super::super::fixtures::{commit, git, held_repo, put, scratch};
use super::{active_feature, feature_status, FeatureStatus, Reviewed};
use l7r_gate_core::ci::fixtures::task_files;

#[test]
fn no_name_and_a_missing_directory_each_say_what_to_do() {
    // Asserts PAID_CI_RUN_CONDITIONS.feature_complete.
    let dir = scratch("none");
    assert!(FeatureStatus::default()
        .why()
        .contains("no feature is named"));
    assert_eq!(feature_status(&dir, None), FeatureStatus::default());
    let missing = feature_status(&dir, Some("9-x"));
    assert!(!missing.complete() && missing.why().contains("feature '9-x' has no directory"));
}

#[test]
fn the_environment_names_it_first_and_the_feature_json_after() {
    let dir = scratch("json");
    assert_eq!(active_feature(&dir, Some(" 9-x ")).as_deref(), Some("9-x"));
    assert_eq!(active_feature(&dir, Some(" ")), None);
    assert_eq!(active_feature(&dir, None), None);
    put(
        &dir,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/449-x/\"}",
    );
    assert_eq!(active_feature(&dir, None).as_deref(), Some("449-x"));
    put(&dir, ".tooling/feature.json", "not json");
    assert_eq!(active_feature(&dir, None), None);
    put(&dir, ".tooling/feature.json", "{}");
    assert_eq!(active_feature(&dir, None), None);
}

#[test]
fn only_the_held_box_counts_and_a_missing_verdict_is_named_beside_it() {
    // Asserts PAID_CI_RUN_CONDITIONS.feature_complete.
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    let dir = held_repo("held");
    task_files(&dir.join("specs/open/features/9-x"), "- [ ] T01 open and held\n- [ ] T02 open but nobody started it\n- [x] T03 done\n- [ ] not a task\n");
    put(
        &dir,
        ".git/active-task",
        r#"{"feature": "9-x", "task": "T01"}"#,
    );
    let st = feature_status(&dir, Some("9-x"));
    assert!(st.exists && st.reviewed == Reviewed::SpecOwed && !st.complete());
    assert_eq!(st.open_tasks, ["T01 [touches: none] open and held"]);
    assert!(
        st.why().contains("no FAITHFUL verdict")
            && st.why().contains("1 open task(s) in tasks.md: T01")
    );
    put(
        &dir,
        "specs/open/features/9-x/spec.md",
        "# F\n\n## Review history\n\nStatus: FAITHFUL\n",
    );
    std::fs::remove_file(dir.join(".git/active-task")).unwrap();
    let done = feature_status(&dir, Some("9-x"));
    assert!(done.complete() && done.why().contains("no task holds this landing"));
}

#[test]
fn a_long_list_is_cut_at_three_and_an_unreadable_mark_holds_nothing() {
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    let many = FeatureStatus {
        name: Some("9-x".to_owned()),
        exists: true,
        reviewed: Reviewed::Spec,
        open_tasks: vec![
            "a".to_owned(),
            "b".to_owned(),
            "c".to_owned(),
            "d".to_owned(),
        ],
    };
    assert!(many
        .why()
        .ends_with("4 open task(s) in tasks.md: a; b; c; +1 more"));
    let dir = held_repo("nopy");
    task_files(&dir.join("specs/open/features/9-x"), "- [ ] T01 x\n");
    put(&dir, ".git/active-task", "[\"not an object\"]");
    assert_eq!(
        feature_status(&dir, Some("9-x")).open_tasks,
        Vec::<String>::new()
    );
}

// FR-008's one end-to-end test (ask:449-T167-realtree): a gated push counts a spec as FAITHFUL only on a review line that says so, by
// the arbiter's `spec_verdict`, which the review gate asks too.
#[test]
fn the_merge_and_the_review_gate_read_one_verdict() {
    // Asserts PAID_CI_RUN_CONDITIONS.feature_complete.
    // Asserts SPEC_VERDICT_READ_ONCE.one_reader.
    // Asserts SPEC_VERDICT_READ_ONCE.line_names_review.
    let dir = held_repo("one-verdict");
    let real = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts");
    std::os::unix::fs::symlink(real, dir.join("scripts")).unwrap();
    task_files(&dir.join("specs/open/features/9-x"), "- [x] T01 done\n");
    for (body, want) in [
        ("- round 2 (spec-fidelity-verify): FAITHFUL\n", true),
        ("- round 1: NOT FAITHFUL\n", false),
        ("the word FAITHFUL in prose\n", false),
    ] {
        put(
            &dir,
            "specs/open/features/9-x/spec.md",
            &format!("# F\n\n## Review history\n{body}"),
        );
        let st = feature_status(&dir, Some("9-x"));
        assert_eq!(st.reviewed == Reviewed::Spec, want);
    }
}

// Catches the standalone tasks' home read as a feature that is not there, since it has no `tasks.md`, and a held task whose id is not
// `T` and digits alone passed over.
#[test]
fn the_standalone_home_is_there_and_a_late_notes_box_holds() {
    let dir = held_repo("held-standalone");
    let text = "---\nid: S2\ntitle: two\ntype: Lane\n---\n\nWhy.\n";
    put(&dir, "specs/open/standalone-tasks/S2.md", text);
    assert!(feature_status(&dir, Some("standalone-tasks")).exists);
    put(
        &dir,
        ".git/active-task",
        r#"{"feature": "standalone-tasks", "task": "S2"}"#,
    );
    let st = feature_status(&dir, Some("standalone-tasks"));
    assert_eq!(st.open_tasks.len(), 1, "{:?}", st.open_tasks);
    assert!(st.open_tasks[0].starts_with("S2 "));
    task_files(
        &dir.join("specs/open/features/9-x"),
        "- [ ] T01a a late note\n",
    );
    let mark = r#"{"feature": "9-x", "task": "T01a"}"#;
    put(&dir, ".git/active-task", mark);
    let st = feature_status(&dir, Some("9-x"));
    assert_eq!(st.open_tasks, ["T01a [touches: none] a late note"]);
}

// Catches a standalone task's push refused for a spec that it has none of by design, and one let through with its section unreviewed.
#[test]
fn a_standalone_task_is_asked_its_section_s_review_and_never_a_spec() {
    // Asserts PAID_CI_RUN_CONDITIONS.feature_complete.
    let dir = held_repo("standalone-review");
    let tier = r#"{"review-tier": {"state": "builder"}}"#;
    put(&dir, l7r_lane_facts::switches::FILE, tier);
    let task =
        "---\nid: S2\ntitle: two\ntype: Lane\n---\n\n### S2 (why)\n\n- **Approach**: a door.\n";
    put(&dir, "specs/open/standalone-tasks/S2.md", task);
    commit(&dir, "specs/open/standalone-tasks/note.md", "filed\n");
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    // nothing ticked: no section owes a review, and no spec is asked for
    let st = feature_status(&dir, Some("standalone-tasks"));
    assert!(st.complete(), "{}", st.why());
    assert!(st.why().ends_with("no plan section owes a review"));
    std::fs::remove_file(dir.join("specs/open/standalone-tasks/S2.md")).unwrap();
    commit(&dir, "specs/closed/standalone-tasks/S2.md", task);
    let st = feature_status(&dir, Some("standalone-tasks"));
    let why = st.why();
    let owed = why.contains("no reviewed plan section: no plan review recorded");
    assert!(owed && !why.contains("FAITHFUL"), "{why}");
    assert!(!st.complete());
}
