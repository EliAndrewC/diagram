// The file on a task's process rule that its brief names: what it holds of the rule, of what has changed since the filing, and what it asks.

use l7r_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git as run_git, put};
use l7r_os::tempdir::TempDir;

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
    run_git(&root, &["init", "-q"]);
    card(&root, "A", "- `one`: the first\n  rule.\n- `two`: b.\n");
    card(&root, "B", "- `old`: o.\n");
    put(
        &root,
        "docs/process/A/history.md",
        "## Moved (2026-12-01, 9001 T9)\n\n- **Taken**: this\n  way.\n\n## Mended (9001 T7)\n\nx\n\n## Dropped (9001 T6)\n",
    );
    put(
        &root,
        "src/a.rs",
        &format!("// {}: B.old, B.new\n// {}: A.six\n", "PROCESS", "PROCESS"),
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

// What the brief of T01 names, read; "" where it names nothing.
fn told(dir: &Path, root: &Path) -> String {
    let d = root.join("specs/open/features/9001-x");
    let lines: Vec<(String, String)> = l7r_records::features::task_view::of_dir(&d)
        .iter()
        .map(|f| ("T01".to_owned(), l7r_records::features::task_view::line(f)))
        .collect();
    let said = line((root, dir), ("9001", &["T01".to_owned()]), &lines);
    let file = dir.join("l7r-task-rules/9001-T01.md");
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

// Would catch a rule's change, its decision's new, reworded or dropped entry or a new rule near it that the builder is not told of, and an
// entry moved whole told as either.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn a_rule_that_changed_since_the_filing_is_told_and_asked_to_be_confirmed() {
    let fields = "touches: src/a.rs\nrule: changes A.one; serves A.two; adds A.six: a sixth rule; serves B.gone\n";
    let (dir, root) = world("brief-rule", fields);
    let said = told(&dir, &root);
    let rules = "## 9001 T01: its process rule\n\n- changes `A.one`: the first rule.\n- serves `A.two`: b.\n- adds `A.six`: a sixth rule\n- serves `B.gone`: (on no card now)\n\nNothing of it has changed since the task was filed.\n";
    // no command stands in it: one would be a step every builder pays for
    assert!(said.starts_with(rules), "{said}");
    assert!(!said.contains("`make "), "{said}");
    card(
        &root,
        "A",
        "- `one`: other words.\n- `six`: here.\n- `seven`: new.\n",
    );
    card(&root, "B", "- `old`: o.\n- `new`: n.\n- `uncited`: u.\n");
    put(
        &root,
        "docs/process/A/history.md",
        "## Another (2026-12-02, 9001 T8)\n\n## Mended (9001 T7)\n\nIts result was over the bar.\n",
    );
    put(
        &root,
        "docs/process/A/history/01.md",
        "## Moved (2026-12-01, 9001 T9)\n\n- **Taken**: this way.\n",
    );
    landed(&root);
    let said = told(&dir, &root);
    for what in [
        "- `A.one` has other words; at the filing: the first rule.\n",
        "- `A.two` is on the card no longer\n",
        "- `A.six` stands on the card, and did not\n",
        "- rules added to A: seven\n",
        "- a new entry in A's history: Another (2026-12-02, 9001 T8)\n",
        "- an entry with other words in A's history: Mended (9001 T7)\n",
        "- an entry gone from A's history: Dropped (9001 T6)\n",
        "- rules added to B: new, uncited\n",
        "in the header of specs/open/features/9001-x/tasks/F9001.T01.md: `rule-confirmed: <why the rule still fits>`",
    ] {
        assert!(said.contains(what), "{what}: {said}");
    }
    assert!(said.contains("\nCHANGED SINCE THE TASK WAS FILED ("),);
    assert!(!said.contains("history: Moved"), "{said}");
    filed(&root, &format!("{fields}rule-confirmed: it fits still\n"));
    let said = told(&dir, &root);
    assert!(said.contains("Confirmed already: it fits still. "),);
    assert!(!said.contains("Before any other edit"), "{said}");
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
    }
}

// Would catch a task a program filed started with no rule asked, and one asked that `make decide` asks, or that owes none.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn only_a_rule_left_unsettled_or_unreadable_is_asked_for() {
    for (fields, asks) in [
        ("kind: local/tooling\n", ""),
        ("", ""),
        (
            "rule: unsettled\n",
            "Its rule is unsettled: a program filed it. Before any other edit",
        ),
        (
            "rule: the lane\n",
            "Its `rule` cannot be read: `the lane` is not of the form",
        ),
        ("kind: local/map\n", ""),
        ("rule: none: a file split alone\n", ""),
    ] {
        let (dir, root) = world("brief-rule-none", fields);
        let said = told(&dir, &root);
        assert!(said.contains(asks) && said.is_empty() == asks.is_empty(),);
    }
}

// A file no commit holds yet is compared with nothing; a task that is a line of a list, and one of no feature, have none to write in.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.confirmed_at_the_start.
#[test]
fn what_cannot_be_compared_or_written_is_passed_over() {
    let (dir, root) = world("brief-rule-new", "rule: serves A.one\n");
    std::fs::rename(
        root.join(TASK),
        root.join("specs/open/features/9001-x/tasks/F9001.T02.md"),
    )
    .unwrap();
    let text = "---\nid: F9001.T02\ntitle: a task\ntype: Lane\nrule: serves A.one\n---\n";
    put(&root, "specs/open/features/9001-x/tasks/F9001.T02.md", text);
    let said = told(&dir, &root);
    assert!(said.contains("- serves `A.one`: the first rule.\n") && !said.contains("changed"),);
    let of = |key: &str, id: &str| {
        let lines = [(id.to_owned(), format!("- [ ] {id} [rule: serves A.one] x"))];
        line((&root, &dir), (key, &[id.to_owned()]), &lines)
    };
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
        let changed = "`A.one` has other words; at the filing: the first rule.";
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
    let left = ["9001-T01-rule.md", "9001-T01.md", "T01-a1.md"];
    for name in left {
        put(&dir, &format!("l7r-handoffs/{name}"), "what is left\n");
    }
    assert!(told(&dir, &root).contains("serves `A.one`"));
    assert!(told(&dir, &root).contains("serves `A.one`"));
    for name in left {
        let kept = std::fs::read_to_string(dir.join("l7r-handoffs").join(name)).unwrap();
        assert_eq!(kept, "what is left\n", "{name}");
    }
    let files = std::fs::read_dir(dir.join("l7r-handoffs")).unwrap().count();
    assert_eq!(files, left.len());
}
