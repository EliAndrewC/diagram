// What a small change is, and what its plan section owes and is still asked.

use std::path::{Path, PathBuf};

use l7r_text::builder_pool::{write as write_pool, Tree};

use super::super::tests::{feature_at, git, repo, run};
use super::{commit_lines, counted, tasks, test_blocks, tree_lines, work, UNDER};

// `n` lines of code.
fn code(n: usize) -> String {
    (0..n).map(|i| format!("fn f{i}() {{}}\n")).collect()
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A builder's tree held for 375 T05, with `section` as the feature's plan and `rust/a.rs` of twenty lines, all committed.
fn held(section: &str) -> (l7r_os::tempdir::TempDir, PathBuf) {
    let root = repo();
    let dir = feature_at(&root, Some(section), None, "375-x");
    put(&root, "rust/a.rs", &code(20));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let tree = Tree {
        tree: root.to_path_buf(),
        feature: "375".to_owned(),
        tasks: vec!["T05".to_owned()],
        since: String::new(),
    };
    write_pool(&root.join(".git"), &[tree]).unwrap();
    (root, dir)
}

// Would catch: a comment, a blank line, a test or a document counted as code; a removed line that opens with dashes read as a file's name; and
// the code after a test block left out.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn the_code_lines_alone_are_counted_the_added_or_the_removed() {
    let text = "a();\n#[cfg(test)]\nmod tests {\n    b();\n}\nc();\n#[cfg(test)]\nmod more;\n";
    assert_eq!(test_blocks(text), [(2, 5)]);
    let read = |_: &str| text.to_owned();
    let of = |path: &str, hunk: &str| {
        counted(
            &format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n{hunk}"),
            &read,
        )
    };
    let hunk = "@@ -1,3 +1,2 @@\n--- a/x\n-b();\n-// gone\n+a();\n+\n";
    assert_eq!(of("rust/a.rs", hunk), 2);
    assert_eq!(of("rust/a.rs", "@@ -4 +4 @@\n-x();\n+b();\n"), 0);
    assert_eq!(
        of(
            "rust/a.rs",
            "@@ -6 +6 @@\n-x();\n+c();\n\\ No newline at end of file\n"
        ),
        1
    );
    assert_eq!(of("scripts/a.sh", "@@ -0,0 +1,2 @@\n+run\n+# why\n"), 1);
    for free in [
        "docs/a.md",
        "rust/a/tests.rs",
        "rust/a/tests/b.rs",
        "scripts/a_test.sh",
    ] {
        assert_eq!(of(free, "@@ -0,0 +1 @@\n+a();\n"), 0, "{free}");
    }
    // a new file whole in one hunk: its code counts and its test block does not
    let whole: String = text.lines().map(|l| format!("+{l}\n")).collect();
    assert_eq!(of("rust/a.rs", &format!("@@ -0,0 +1,8 @@\n{whole}")), 4);
    let gone = "--- a/rust/b.rs\n+++ /dev/null\n@@ -1,2 +0,0 @@\n-a();\n-b();\n";
    assert_eq!(counted(gone, &|_| String::new()), 2);
}

// Would catch: the bound off by one, an untracked file left out, a tree with nothing changed called small, and a plan's own text in its diff.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_change_is_small_from_one_code_line_to_nine() {
    let (root, _dir) = held("## T05 the bath\n");
    let lines = |root: &Path| work(root).map(|s| s.lines);
    assert_eq!(lines(&root), None);
    put(&root, "docs/a.md", "words\n");
    assert_eq!(lines(&root), None);
    put(&root, "rust/new.rs", &code(UNDER - 2));
    put(&root, "specs/375-x/plan.md", "## T05 the bath, again\n");
    assert_eq!(lines(&root), Some(8));
    put(&root, "rust/a.rs", &code(21));
    let small = work(&root).unwrap();
    assert_eq!(small.lines, 9);
    for held in ["+words", "+++ b/rust/new.rs", "+fn f20() {}"] {
        assert!(small.diff.contains(held), "{held}: {}", small.diff);
    }
    assert!(!small.diff.contains("again"), "{}", small.diff);
    assert_eq!(tasks(&root), ["T05"]);
    put(&root, "rust/a.rs", &code(22));
    assert_eq!(lines(&root), None);
    assert!(tasks(&root).is_empty());
}

// Would catch: a commit counted with the ones beside it, and a tree or a commit git gives no diff of read as a change of no lines.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_commit_is_counted_by_itself_and_one_not_there_is_no_count() {
    let (root, _dir) = held("## T05 the bath\n");
    for (rel, lines) in [("rust/b.rs", 4), ("rust/c.rs", 7)] {
        put(&root, rel, &code(lines));
        assert_eq!(tree_lines(&root), Some(lines));
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", rel]);
        assert_eq!(commit_lines(&root, "HEAD"), Some(lines));
    }
    assert_eq!(tree_lines(&root), Some(0));
    assert_eq!(commit_lines(&root, "0123456789abcdef"), None);
    assert_eq!(tree_lines(&root.join("rust/none")), None);
}

const LIST: &str = "### T05 Questions: Measurement, quick count (docs/process/question-lists/measurements.md)\n\n1. **What will be decided from it?**\n   - **Answer**: <what>\n";

// Would catch: a small change refused for a question, a label or an approach item; its reviewer not shown the diff; and any of the three
// let go for a change past the bound, for one not begun, or in a tree that holds several tasks' work.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_small_change_s_section_owes_what_changed_and_why_alone() {
    let section = format!("## T05 the bath\n\n- **Approach**: it takes 48 s, for a fault in 7 files.\n\n{LIST}\n### T06 Approach (checklist part A)\n\n1. **The goal.** x\n");
    let (root, dir) = held(&section);
    std::fs::write(dir.join("tasks.md"), "- [ ] T05 the bath\n").unwrap();
    put(
        &root,
        "docs/process/approach-checklist.md",
        "## A. Before\n\n1. **The goal.** x\n",
    );
    // where this command's bundles go in a test, outside the tree in use
    put(&root, ".gitignore", "bundles/\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the checklist"]);
    let owed = |words: &[&str]| {
        let said = run(&root, words);
        assert_ne!(said.code, 0, "{}", said.stdout);
        said.stderr
    };
    for lines in [20, 20 + UNDER] {
        put(&root, "rust/a.rs", &code(lines));
        let said = owed(&["decide", "375", "T05"]);
        for why in [
            "T05's questions due before the work are not all answered",
            "A change under 10 code lines owes none of them",
            "48 s",
            "7 files",
            "T05 has no `### T05 Approach` block",
        ] {
            assert!(said.contains(why), "{lines}, {why}: {said}");
        }
        let said = owed(&["delta", "375"]);
        for why in ["48 s", "block in the plan", "\n  T05"] {
            assert!(said.contains(why), "{lines}, {why}: {said}");
        }
    }
    put(&root, "rust/a.rs", &code(21));
    for words in [&["decide", "375", "T05"][..], &["delta", "375"]] {
        let said = run(&root, words);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let at = said.stdout.split_once("read ").unwrap().1;
        let bundle = Path::new(at.split_once("MANIFEST.md").unwrap().0);
        let read = |name: &str| std::fs::read_to_string(bundle.join(name)).unwrap();
        assert!(read("change.diff").contains("+fn f20() {}"));
        let told = read("MANIFEST.md");
        let small = told.contains("A SMALL CHANGE, 1 code line(s)");
        assert!(small, "{told}");
        assert!(told.contains("`Aim 1`: work begun by"), "{told}");
        assert!(told.contains("the three aims yourself"), "{told}");
        assert!(!told.contains("ONE OR TWO of the answers"), "{told}");
    }
    write_pool(&root.join(".git"), &[]).unwrap();
    assert!(owed(&["decide", "375", "T05"]).contains("48 s"));
}
