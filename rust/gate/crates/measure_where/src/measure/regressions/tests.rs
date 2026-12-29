use std::path::Path;

use super::super::events::ts;
use super::super::feature_report::tests::{git, put};
use super::*;

fn commit(root: &Path, when: &str, files: &[(&str, &str)]) -> String {
    for (p, text) in files {
        put(root, p, text);
    }
    git(root, when, &["add", "-A"]);
    git(root, when, &["commit", "-q", "-m", "x"]);
    git(root, when, &["rev-parse", "HEAD"])
}

// An old commit, one inside the window, and then the window's filings.
fn world(root: &Path) -> (String, String) {
    karo_gate_core::ci::fixtures::held(root, &["-b", "main"]);
    let old = commit(
        root,
        "2026-12-01T10:00:00Z",
        &[
            (
                "specs/open/features/471-x/tasks.md",
                "- [ ] T1 one\n- [x] T0 old\n",
            ),
            (
                "specs/open/features/468-y/tasks.md",
                "- [ ] T63 sixty-three\n",
            ),
        ],
    );
    let inside = commit(root, "2026-12-01T20:00:00Z", &[("code.rs", "fn x() {}\n")]);
    let (o, i) = (&old[..10], &inside[..10]);
    let lines = [
        "- [ ] T1 one, restated".to_owned(),
        "- [x] T0 old".to_owned(),
        format!("- [ ] T2 [bugfix] [severity: major 2026-12-01] [regresses: {i}] a slip"),
        format!("- [ ] T3 [bugfix] the gate after {i} refuses"),
        "- [ ] T4 [regresses: 468 T63] reopened".to_owned(),
        "- [ ] T5 [regresses: T0] old work".to_owned(),
        "- [ ] T6 [bugfix] since deadbee1 broke".to_owned(),
        format!("- [ ] T7 [bugfix] the old {o} slip"),
        "- [ ] T8 a follow-up".to_owned(),
        "- [ ] T9 [regresses: soon] x".to_owned(),
    ];
    commit(
        root,
        "2026-12-01T21:00:00Z",
        &[(
            "specs/open/features/471-x/tasks.md",
            &(lines.join("\n") + "\n"),
        )],
    );
    commit(
        root,
        "2026-12-01T22:00:00Z",
        &[(
            "specs/open/features/471-x/tasks.md",
            &(lines.join("\n") + "\n- [ ] T10 [regresses: T2] again\n"),
        )],
    );
    (old, inside)
}

fn ids(lines: &[String]) -> Vec<&str> {
    lines.iter().map(|l| l.split(':').next().unwrap()).collect()
}

// Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
// Asserts NEW_TASKS_COUNTED_BY_KIND.undertagging_shown.
// Asserts NEW_TASKS_COUNTED_BY_KIND.nothing_dropped.
// Asserts TASK_IS_ITS_OWN_FILE.severity_said.
#[test]
fn the_window_classes_each_filing_and_drops_none() {
    let dir = tempfile_dir();
    let root = dir.path();
    world(root);
    let window = (
        ts("2026-12-01T19:00:00Z").unwrap(),
        ts("2026-12-01T23:00:00Z").unwrap(),
    );
    let filed = filed_in(root, window, "").unwrap();
    // T1 was only restated, and T0 was filed before the window.
    assert_eq!(
        filed.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(),
        ["T2", "T3", "T4", "T5", "T6", "T7", "T8", "T9", "T10"]
    );
    assert!(filed_in(root, window, "468").unwrap().is_empty());
    let landed = [
        ("471-x".to_owned(), "T2".to_owned()),
        ("471".to_owned(), "T1".to_owned()),
    ];
    let all = commits(root).unwrap();
    let r = classify(&filed, &|s| commit_at(&all, s, window), &|n, id| {
        task_at(root, &landed, (n, id))
    });
    assert_eq!(r.filed, 9);
    assert_eq!(ids(&r.tagged), ["471 T2", "471 T10"]);
    assert_eq!(ids(&r.named), ["471 T3"]);
    // A task still open, a commit that does not exist, and a tag that cannot be read are listed and not dropped.
    assert_eq!(ids(&r.unclassified), ["471 T4", "471 T6", "471 T9"]);
    assert_eq!(ids(&r.outside), ["471 T5"]);
    let text = window_text(root, window, &landed);
    for want in [
        "9 task lines filed in the window, 2 tasks landed.",
        "the change landed in the window: 2 of 2 (1.000, about 1 in 1.0)",
        "naming a commit of the window: 1 - both together: 3 of 2",
        "resolves to nothing): 3 - with them counted as regressions too, the rate is at most 6 of 2",
        "- bugs filed by severity: showstopper 0, critical 0, major 1, minor 0, theoretical 0; with none said 3\n",
        "Unclassified:\n- 471 T4: [regresses: 468 T63] reopened\n",
    ] {
        assert!(text.contains(want), "{want} in {text}");
    }
    // The feature's own report has no window: T0 is ticked and the old commit exists, so T5 and T7 count, but T2 is not ticked, so T10's
    // tag finds nothing.
    // It reads each open task from its own file.
    let home = root.join("specs/open/features/471-x");
    let list = std::fs::read_to_string(home.join("tasks.md")).unwrap();
    karo_gate_core::ci::fixtures::task_files(&home, list);
    let line = feature(root, &home, 4).unwrap();
    assert!(line.contains(": 2 of 4 (0.500, about 1 in 2.0) tagged of 4 tasks ticked; untagged `[bugfix]` lines naming a commit: 2; unclassified: 4 (all three counted: 8 of 4"), "{line}");
    assert!(line.ends_with("; with none said 3"), "{line}");
}

fn window_text(root: &Path, w: (f64, f64), landed: &[(String, String)]) -> String {
    window(root, w, "", landed).unwrap()
}

fn tempfile_dir() -> karo_os::tempdir::TempDir {
    karo_os::tempdir::TempDir::new("regressions")
}

#[test]
fn a_prefix_two_commits_share_is_nowhere_and_none_landed_is_said() {
    let all = vec![
        ("abc1234aa".to_owned(), 5.0),
        ("abc1234bb".to_owned(), 5.0),
        ("fff0000".to_owned(), 1.0),
    ];
    assert_eq!(commit_at(&all, "abc1234", (0.0, 9.0)), Where::Nowhere);
    assert_eq!(commit_at(&all, "abc1234a", (0.0, 9.0)), Where::Inside);
    assert_eq!(commit_at(&all, "fff0000", (2.0, 9.0)), Where::Outside);
    assert_eq!(commit_at(&all, "0000000", (2.0, 9.0)), Where::Nowhere);
    let r = Rate::default();
    assert!(section(&r, 0).contains("landed in the window: 0 (no task landed)"));
    assert!(section(&r, 4).contains("landed in the window: 0 of 4 (0.000)"));
    let long = Filed {
        feature: "471-x".to_owned(),
        id: "T1".to_owned(),
        title: "[bugfix] ".to_owned() + &"y".repeat(130) + " abc1234aa",
    };
    let tagged = Filed {
        feature: "471-x".to_owned(),
        id: "T2".to_owned(),
        title: "[regresses: T1] again".to_owned(),
    };
    let r = classify(&[long, tagged], &|_| Where::Inside, &|_, _| Where::Inside);
    assert!(r.named[0].ends_with("yyy..."), "{:?}", r.named);
    assert_eq!(r.filed, 2);
}

// A task filed as a file of its own is a filing, its tags read as a line's; its edit and its tick are none.
// Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
#[test]
fn a_task_filed_as_a_file_is_a_filing() {
    let dir = tempfile_dir();
    let root = dir.path();
    let (_, inside) = world(root);
    let own = "specs/open/features/471-x/tasks/F471.T11.md";
    let text = |more: &str| {
        format!("---\nid: F471.T11\ntitle: a slip\ntype: Lane\nregresses: {inside}\n{more}---\n\nWhy.\n")
    };
    commit(root, "2026-12-01T22:10:00Z", &[(own, &text(""))]);
    commit(
        root,
        "2026-12-01T22:20:00Z",
        &[(own, &text("bugfix: yes\n"))],
    );
    std::fs::remove_file(root.join(own)).unwrap();
    let closed = "specs/open/features/471-x/tasks/closed/F471.T11.md";
    commit(root, "2026-12-01T22:30:00Z", &[(closed, &text(""))]);
    let at = |t: &str| ts(t).unwrap();
    let filed = |from: &str| {
        let window = (at(from), at("2026-12-01T23:00:00Z"));
        filed_in(root, window, "").unwrap()
    };
    let found = filed("2026-12-01T22:05:00Z");
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].feature.as_str(), found[0].id.as_str()),
        ("471-x", "T11")
    );
    let title = format!("[regresses: {inside}] [touches: none] a slip");
    assert_eq!(found[0].title, title);
    assert!(filed("2026-12-01T22:15:00Z").is_empty());
}

// Catches a standalone task's filing left out of the count, and a tag that names a standalone task looked for in the filing's feature.
// Asserts NEW_TASKS_COUNTED_BY_KIND.regression_tagged.
#[test]
fn a_standalone_task_is_a_filing_and_a_regression_s_target() {
    let dir = tempfile_dir();
    let root = dir.path();
    world(root);
    let file = |state: &str, id: &str| format!("specs/{state}/standalone-tasks/{id}.md");
    let text = |id: &str| {
        format!("---\nid: {id}\ntitle: a slip\ntype: Lane\nregresses: S1\n---\n\nWhy.\n")
    };
    let files = [
        (file("closed", "S1"), text("S1")),
        (file("open", "S2"), text("S2")),
    ];
    let files = files.each_ref().map(|(f, t)| (f.as_str(), t.as_str()));
    commit(root, "2026-12-01T22:10:00Z", &files);
    let at = |t: &str| ts(t).unwrap();
    let window = (at("2026-12-01T22:05:00Z"), at("2026-12-01T23:00:00Z"));
    let found = filed_in(root, window, "standalone").unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "S2");
    let landed = [("standalone-tasks".to_owned(), "S1".to_owned())];
    for (landed, want) in [(&landed[..], Where::Inside), (&[], Where::Outside)] {
        let task = |n: &str, id: &str| task_at(root, landed, (n, id));
        assert_eq!(task("standalone", "S1"), want);
        let r = classify(&found, &|_| Where::Nowhere, &|n, id| {
            assert_eq!((n, id), ("standalone", "S1"));
            task(n, id)
        });
        assert_eq!(r.filed, 1);
    }
}
