// The file on a task's process rule that its brief names: what it holds of the rule, of what has changed since the filing, and what it asks.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git as run_git, held, put};
use karo_os::tempdir::TempDir;

use super::line;

const TASK: &str = "specs/open/features/9001-x/tasks/F9001.T01.md";

fn landed(root: &Path) {
    run_git(root, &["add", "-A"]);
    let who = ["-c", "user.name=a", "-c", "user.email=a@b.c"];
    let commit = ["commit", "-q", "-m", "x"];
    run_git(root, &[&who[..], &commit[..]].concat());
}

fn card(root: &Path, ident: &str, rules: &str) {
    put(
        root,
        &format!("docs/process/{ident}/CLAUDE.md"),
        &format!("x\n\n{rules}"),
    );
}

// A repository with two decisions and, filed in its last commit, task T01 of feature 9001 whose header has `fields`.
fn world(tag: &str, fields: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(tag);
    let root = dir.join("tree");
    std::fs::create_dir_all(&root).unwrap();
    held(&root, &[]);
    card(&root, "A", "- `one`: the first\n  rule.\n- `two`: b.\n");
    card(&root, "B", "- `old`: o.\n");
    put(
        &root,
        "src/a.rs",
        &format!("// {}: B.old, B.new\n", "PROCESS"),
    );
    task_files(&root.join("specs/open/features/9001-x"), "# Tasks\n");
    filed(&root, fields);
    landed(&root);
    (dir, root)
}

fn filed(root: &Path, fields: &str) {
    let text = format!("---\nid: F9001.T01\ntitle: a task\ntype: Lane\n{fields}---\ntext\n");
    put(root, TASK, &text);
}

// The commit checked out, as the file gives it.
fn head(root: &Path) -> String {
    super::git(root, &["rev-parse", "HEAD"])[..10].to_owned()
}

// What the brief of T01 names, read; "" where it names nothing.
fn told(dir: &Path, root: &Path) -> String {
    let d = root.join("specs/open/features/9001-x");
    let lines: Vec<(String, String)> = karo_records::features::task_view::of_dir(&d)
        .iter()
        .map(|f| ("T01".to_owned(), karo_records::features::task_view::line(f)))
        .collect();
    let said = line((root, dir), ("9001", &["T01".to_owned()]), &lines);
    let file = dir.join("karo-task-rules/9001-T01.md");
    if said.is_empty() {
        assert!(!file.exists());
        return said;
    }
    assert_eq!(
        said,
        format!("RULE: read {} before any edit.\n", file.display())
    );
    std::fs::read_to_string(file).unwrap()
}

// Would catch a file written where nothing has changed or an entry of the history alone is new; and a rule reworded, taken off its card or
// put on it, or a new one beside it, that the builder is not told of and asked to confirm.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_rule_that_changed_since_the_filing_is_told_and_asked_to_be_confirmed() {
    let fields = "rule: changes A.one; serves A.two; adds A.six: a sixth rule; serves B.gone\n";
    let (dir, root) = world("brief-rule", fields);
    assert_eq!(told(&dir, &root), "");
    let entry = "## Another (2026-12-02, 9001 T8)\n";
    put(&root, "docs/process/A/history.md", entry);
    landed(&root);
    assert_eq!(told(&dir, &root), "", "an entry changes no rule");
    card(
        &root,
        "A",
        "- `one`: other words.\n- `six`: here.\n- `seven`: new.\n",
    );
    card(&root, "B", "- `old`: o.\n- `new`: n.\n");
    landed(&root);
    let said = told(&dir, &root);
    let rules = "## 9001 T01: its process rule\n\n- changes `A.one`: other words.\n- serves `A.two`: (on no card now)\n- adds `A.six`: here.\n- serves `B.gone`: (on no card now)\n\nCHANGED SINCE THE TASK WAS FILED (";
    assert!(said.starts_with(rules), "{said}");
    // no command stands in it: one would be a step every builder pays for
    assert!(!said.contains("`make "), "{said}");
    let what = "\n- `A.one` has other words; before: the first rule.\n- `A.two` is on the card no longer\n- `A.six` stands on the card, and did not\n- rules added to A: seven\n- rules added to B: new\n\nBefore any other edit, write in the header of specs/open/features/9001-x/tasks/F9001.T01.md: `rule-confirmed: ";
    assert!(said.contains(what), "{said}");
    let asks = format!(
        "{} <why the rule fits>`, with `rule` changed first where another fits now.",
        head(&root)
    );
    assert!(said.contains(&asks), "{said}");
}

// Would catch a task briefed again told once more of what its builder has confirmed already, or not told of what is newer; and a line whose
// commit is missing or unknown taken for a confirmation of all that has changed.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_task_briefed_again_is_told_only_what_is_newer_than_its_confirmation() {
    let fields = "touches: src/a.rs\nrule: serves A.one\n";
    let (dir, root) = world("brief-rule-confirmed", fields);
    card(&root, "A", "- `one`: second words.\n");
    card(&root, "B", "- `old`: o.\n- `new`: n.\n");
    landed(&root);
    let at = head(&root);
    let confirmed = |said: &str| filed(&root, &format!("{fields}rule-confirmed: {said}\n"));
    // the line stands uncommitted, as in a tree kept for the next builder
    confirmed(&format!("{at} it fits still"));
    assert_eq!(told(&dir, &root), "");
    card(&root, "A", "- `one`: third words.\n");
    landed(&root);
    let said = told(&dir, &root);
    let newer = format!("CHANGED SINCE ITS RULE WAS LAST CONFIRMED ({at}):\n- `A.one` has other words; before: second words.\n\nIt was confirmed then: it fits still.\n\nBefore any other edit");
    assert!(said.contains(&newer), "{said}");
    for unread in ["it fits still", "0123456789 it fits", "deed it fits", "it"] {
        confirmed(unread);
        let said = told(&dir, &root);
        let all = "CHANGED SINCE THE TASK WAS FILED";
        assert!(said.contains(all), "{unread}: {said}");
        let first = "has other words; before: the first rule.";
        assert!(said.contains(first), "{unread}: {said}");
    }
}

// Would catch a new rule that the task's own files cite left out, where its decision is not the task's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_rule_the_files_cite_that_is_new_since_is_told() {
    for (touches, tells) in [("touches: src/a.rs\n", true), ("", false)] {
        let (dir, root) = world("brief-rule-near", &format!("{touches}rule: serves A.one\n"));
        card(&root, "B", "- `old`: o.\n- `new`: n.\n- `uncited`: u.\n");
        landed(&root);
        let said = told(&dir, &root);
        let near = "- rules its files cite, added since: B.new\n";
        assert_eq!(said.contains(near), tells, "{said}");
        assert_eq!(said.is_empty(), !tells, "{said}");
    }
}

// Would catch a builder sent, before its first edit, to settle a rule that `make decide` refuses anyway, or sent to a file with no rule to
// tell. The rule is reworded in each world, so that one that can be read is told of it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_rule_unsettled_unreadable_or_absent_is_left_to_the_plan_check() {
    for (rule, tells) in [
        ("rule: serves A.one\n", true),
        ("rule: unsettled\n", false),
        ("rule: the lane\n", false),
        ("rule: none: a file split alone\n", false),
        ("", false),
    ] {
        let (dir, root) = world("brief-rule-none", rule);
        card(&root, "A", "- `one`: other words.\n");
        landed(&root);
        assert_eq!(!told(&dir, &root).is_empty(), tells, "{rule}");
    }
}

// Would catch a new task told of an addition as a change: one no commit holds yet is compared with nothing. A task that is a line of a list,
// and one of no feature, have no file to write in.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn what_cannot_be_compared_or_written_is_passed_over() {
    let (dir, root) = world("brief-rule-new", "rule: serves A.one\n");
    let new = "specs/open/features/9001-x/tasks/F9001.T02.md";
    let text = "---\nid: F9001.T02\ntitle: a task\ntype: Lane\nrule: serves A.one\n---\n";
    put(&root, new, text);
    let of = |key: &str, id: &str| {
        let lines = [(id.to_owned(), format!("- [ ] {id} [rule: serves A.one] x"))];
        line((&root, &dir), (key, &[id.to_owned()]), &lines)
    };
    assert_eq!(of("9001", "T02"), "");
    assert_eq!(of("9001", "T07"), "");
    assert_eq!(of("9009", "T02"), "");
}

// Would catch a task moved, or once a line of a list, compared with what stood at its move, so that a change between the two is not told.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_moved_task_is_compared_with_what_stood_when_it_was_first_filed() {
    let first = "specs/open/features/8001-y/tasks/F8001.T03.md";
    let by_way = "specs/open/standalone-tasks/S5.md";
    let list = "specs/open/features/8001-y/tasks.md";
    for (at_first, text) in [
        (first, "---\nid: F8001.T03\ntitle: a task\n---\n"),
        (list, "- [ ] T03 a task\n"),
    ] {
        let (dir, root) = world("brief-rule-moved", "rule: serves A.one\n");
        let moved = |from: &str, to: &str| {
            if from == list {
                put(&root, list, "# Tasks\n");
            } else {
                run_git(&root, &["rm", "-q", from]);
            }
            put(&root, to, "---\nid: x\ntitle: a task\n---\n");
            landed(&root);
        };
        run_git(&root, &["rm", "-q", TASK]);
        put(&root, list, "# Tasks\n");
        put(&root, at_first, text);
        landed(&root);
        card(&root, "A", "- `one`: other words.\n- `two`: b.\n");
        landed(&root);
        moved(at_first, by_way);
        moved(by_way, TASK);
        filed(&root, "rule: serves A.one\n");
        put(
            &root,
            "specs/task-map.tsv",
            "8001 T03\tS5\t2026-12-02\nS5\t9001 T01\t2026-12-03\n",
        );
        landed(&root);
        let said = told(&dir, &root);
        let changed = "`A.one` has other words; before: the first rule.";
        assert!(said.contains(changed), "{at_first}: {said}");
    }
}

// Would catch a standalone task compared with nothing, its file standing in no feature.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_standalone_task_s_filing_is_the_commit_that_added_its_file() {
    let (_dir, root) = world("brief-rule-alone", "");
    let rel = "specs/open/standalone-tasks/S5.md";
    assert_eq!(super::filing(&root, rel), None);
    put(&root, rel, "---\nid: S5\ntitle: a task\n---\n");
    landed(&root);
    let head = super::git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(super::filing(&root, rel).as_deref(), Some(head.trim()));
}

// Would catch the rule's file written among the handoffs again, where a builder at its context cap leaves its own and the next brief
// writes over it.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_brief_again_leaves_every_handoff_as_it_stands() {
    let (dir, root) = world("brief-rule-again", "rule: serves A.one\n");
    card(&root, "A", "- `one`: other words.\n");
    landed(&root);
    let left = ["9001-T01-rule.md", "9001-T01.md", "T01-a1.md"];
    for name in left {
        put(&dir, &format!("karo-handoffs/{name}"), "what is left\n");
    }
    assert!(told(&dir, &root).contains("serves `A.one`"));
    assert!(told(&dir, &root).contains("serves `A.one`"));
    for name in left {
        let kept = std::fs::read_to_string(dir.join("karo-handoffs").join(name)).unwrap();
        assert_eq!(kept, "what is left\n", "{name}");
    }
    let files = std::fs::read_dir(dir.join("karo-handoffs"))
        .unwrap()
        .count();
    assert_eq!(files, left.len());
}
