// 471 T18: the regression rate - tagged lines by where their change landed, the untagged `[bugfix]` lines naming a commit of the
// window counted apart, and every line that cannot be classed listed, never dropped.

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

// The world: an old commit and a commit inside the window, then the window's filings (the test's doc lines each).
fn world(root: &Path) -> (String, String) {
    git(root, "2026-12-01T10:00:00Z", &["init", "-q", "-b", "main"]);
    let old = commit(
        root,
        "2026-12-01T10:00:00Z",
        &[
            ("specs/471-x/tasks.md", "- [ ] T1 one\n- [x] T0 old\n"),
            ("specs/468-y/tasks.md", "- [ ] T63 sixty-three\n"),
        ],
    );
    let inside = commit(root, "2026-12-01T20:00:00Z", &[("code.rs", "fn x() {}\n")]);
    let (o, i) = (&old[..10], &inside[..10]);
    let lines = [
        "- [ ] T1 one, restated".to_owned(),
        "- [x] T0 old".to_owned(),
        format!("- [ ] T2 [bugfix] [regresses: {i}] a slip"),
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
        &[("specs/471-x/tasks.md", &(lines.join("\n") + "\n"))],
    );
    commit(
        root,
        "2026-12-01T22:00:00Z",
        &[(
            "specs/471-x/tasks.md",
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
    // T1's restatement is an amendment, not a filing; T0 was filed before the window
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
    // a task still open, a sha no commit holds, an unreadable tag: listed, never dropped
    assert_eq!(ids(&r.unclassified), ["471 T4", "471 T6", "471 T9"]);
    assert_eq!(ids(&r.outside), ["471 T5"]);
    let text = window_text(root, window, &landed);
    for want in [
        "9 task lines filed in the window, 2 tasks landed.",
        "the change landed in the window: 2 of 2 (1.000, about 1 in 1.0)",
        "naming a commit of the window: 1 - both together: 3 of 2",
        "resolves to nothing): 3 - with them counted as regressions too, the rate is at most 6 of 2",
        "Unclassified:\n- 471 T4: [regresses: 468 T63] reopened\n",
    ] {
        assert!(text.contains(want), "{want} in {text}");
    }
    // the feature report: every line, a change known anywhere inside (T5's T0 is ticked, T7's old commit named), T2 not ticked
    // so T10's tag resolves nowhere
    let line = feature(root, &root.join("specs/471-x"), 4).unwrap();
    assert!(line.contains(": 2 of 4 (0.500, about 1 in 2.0) tagged of 4 tasks ticked; untagged `[bugfix]` lines naming a commit: 2; unclassified: 4 (all three counted: 8 of 4"), "{line}");
}

fn window_text(root: &Path, w: (f64, f64), landed: &[(String, String)]) -> String {
    window(root, w, "", landed).unwrap()
}

fn tempfile_dir() -> l7r_base::tempdir::TempDir {
    l7r_base::tempdir::TempDir::new("regressions")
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
