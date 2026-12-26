// A finding is carried once: the task that carries it is found by its deferral, or by a task line of the tree or of `staging`,
// and a second filing is refused.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::ci::fixtures::task_files;
use l7r_gate_core::ci::fixtures::tasks_as_lines;
use l7r_gate_reviews::reviews::tier_review::{self, Change};

use super::{has_word, line, named, refusal};
use crate::held::repo;
use crate::tests::{env_of, root_of};

const T114: &str = "- [ ] T114 the tier review of batch lane-125: finding f180 (scope, left open by the fix-up 48c4a2da2d) - no after figure\n";

// The fixture's findings log: two findings of one batch, `f1` and `f2`, since an id is one past the log's highest.
fn found(common: &std::path::Path) {
    let changes = [Change {
        commit: "93b9c6eb54".to_owned(),
        feature: "468".to_owned(),
        tasks: vec!["T106".to_owned()],
    }];
    let review = "FINDING 93b9c6eb54 | prose | dependent: no | occurred: no | a\n\
                  FINDING 93b9c6eb54 | scope | dependent: no | occurred: no | b\nVERDICT: FINDINGS\n";
    tier_review::record(common, "t", "lane-125", &changes, review).unwrap();
}

#[test]
fn a_word_is_bounded_by_no_letter_digit_or_underscore() {
    assert!(has_word("(lane-125 review f180, scope)", "f180"));
    assert!(has_word("lane-125's f180", "lane-125"));
    assert!(!has_word("f1800 and xf180 and f180_a", "f180"));
    assert!(!has_word("lane-1250", "lane-125"));
}

#[test]
fn a_carried_finding_is_found_by_its_deferral_then_by_an_open_line_of_the_tree_or_of_staging() {
    let dir = repo("carried-line");
    let root = root_of(&dir);
    let common = root.join(".git");
    found(&common);
    tasks_as_lines(&root.join("specs/open/features/468-x"), "- [ ] T01 a\n");
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "base"]);
    crate::git(&root, &["branch", "staging"]);
    assert_eq!(line(Some(&common), &root, "lane-125", "f2"), None);
    // on staging alone, its tree not yet holding it
    let wt = dir.join("staging-tree");
    crate::git(
        &root,
        &["worktree", "add", "-q", &wt.to_string_lossy(), "staging"],
    );
    tasks_as_lines(
        &wt.join("specs/open/features/468-x"),
        &format!("- [ ] T01 a\n{}", T114.replace("f180", "f2")),
    );
    crate::git(&wt, &["commit", "-qam", "carried"]);
    assert_eq!(
        line(Some(&common), &root, "lane-125", "f2"),
        Some("468 T114".to_owned())
    );
    // another batch's f2, a withdrawn line and a line that is no task box are not it
    assert_eq!(line(Some(&common), &root, "lane-126", "f2"), None);
    let withdrawn =
        "- [x] T116 lane-125 review f1 Withdrawn 2026-12-03: duplicates T114\n- note lane-125 f1\n";
    tasks_as_lines(
        &root.join("specs/open/features/468-x"),
        &format!("- [ ] T01 a\n{withdrawn}"),
    );
    assert_eq!(line(Some(&common), &root, "lane-125", "f1"), None);
    // the tree's own uncommitted line, and the deferral above every line
    tasks_as_lines(
        &root.join("specs/open/features/468-x"),
        "- [ ] T117 measure it (lane-125 review f1, scope)\n",
    );
    assert_eq!(
        line(Some(&common), &root, "lane-125", "f1"),
        Some("468 T117".to_owned())
    );
    tier_review::defer(&common, "u", "lane-125", "f1", "461 T9").unwrap();
    assert_eq!(
        line(Some(&common), &root, "lane-125", "f1"),
        Some("461 T9".to_owned())
    );
    assert_eq!(line(None, &dir, "lane-125", "f9"), None);
}

// Would catch: a finding that a task's own file carries filed a second time, the file not read; and one whose task was withdrawn taken
// for carried.
#[test]
fn a_finding_is_carried_by_a_task_s_own_file_open_or_closed_unless_it_was_withdrawn() {
    use l7r_gate_core::ci::fixtures::{tasks, tasks_done};
    const HOME: &str = "specs/open/features/468-x";
    let dir = repo("carried-file");
    let root = root_of(&dir);
    let asked = |finding: &str| line(None, &root, "lane-125", finding);
    let withdrawn = "specs/open/features/468-x/tasks/closed/F468.T4.md";
    let all = |root: &std::path::Path| {
        tasks(root, HOME, &["T1 a (lane-125 review f1)", "T2 lane-126 f2"]);
        tasks_done(root, HOME, &["T3 lane-125: finding f3", "T4 lane-125: f4"]);
        let path = root.join(withdrawn);
        l7r_records::features::task_view::set_field(&path, "withdrawn", "2026-12-26: x").unwrap();
        let own = "---\nid: S7\ntitle: lane-125's f7\ntype: Lane\n---\n\nlane-125 f8, in its words alone\n";
        put(root, "specs/open/standalone-tasks/S7.md", own);
    };
    let answers = || ["f1", "f2", "f3", "f4", "f7", "f8"].map(asked);
    let want = [
        Some("468 T1"),
        None,
        Some("468 T3"),
        None,
        Some("standalone S7"),
        None,
    ]
    .map(|t| t.map(str::to_owned));
    // uncommitted in the tree
    all(&root);
    assert_eq!(answers(), want);
    // on `staging` alone
    crate::git(&root, &["checkout", "-q", "-b", "staging"]);
    crate::git(&root, &["add", "-A"]);
    crate::git(&root, &["commit", "-qm", "filed"]);
    crate::git(&root, &["checkout", "-q", "--detach", "HEAD~1"]);
    assert!(!root.join(withdrawn).exists());
    assert_eq!(answers(), want);
}

#[test]
fn a_title_naming_a_carried_finding_is_refused_naming_its_line_and_an_escape_files_it() {
    let dir = repo("carried-refusal");
    let root = root_of(&dir);
    let common = root.join(".git");
    found(&common);
    assert_eq!(named(&common, "an f64 sum of lane-125"), None);
    assert_eq!(named(&common, "f2 with no batch"), None);
    let title = "measure T106's after-figure (lane-125 review f2, scope)";
    assert_eq!(
        named(&common, title),
        Some(("lane-125".to_owned(), "f2".to_owned()))
    );
    let none = env_of(&[]);
    assert!(refusal(&root, title, &none).is_none());
    tier_review::defer(&common, "u", "lane-125", "f2", "468 T114").unwrap();
    let r = refusal(&root, title, &none).unwrap();
    assert_eq!(r.code, 2);
    let said = "lane-125's finding f2 is already carried as 468 T114 (468 T117)";
    assert!(r.stderr.contains(said), "{}", r.stderr);
    assert!(
        r.stderr.contains("DUPLICATE_OK=\"<reason>\""),
        "{}",
        r.stderr
    );
    let short = env_of(&[("DUPLICATE_OK", "x")]);
    assert!(refusal(&root, title, &short).is_some());
    let given = env_of(&[("DUPLICATE_OK", "a second measurement, different window")]);
    assert!(refusal(&root, title, &given).is_none());
    // through make task-add itself: nothing written
    task_files(&root.join("specs/open/features/468-x"), "- [ ] T01 a\n");
    let words = vec!["468".to_owned()];
    let r = super::super::cli_with(&words, &root, title, &none);
    let out = format!("{}{}", r.stdout, r.stderr);
    assert!(r.code == 2 && r.stderr.contains(said), "{out}");
    let tasks = std::fs::read_dir(root.join("specs/open/features/468-x/tasks")).unwrap();
    assert_eq!(tasks.count(), 1);
}
