// What a small change is, and what its plan section owes and is still asked.

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use std::path::{Path, PathBuf};

use karo_text::builder_pool::{write as write_pool, Tree};

use super::super::tests::{feature_at, git, repo, run};
use super::{
    code_lines, commit_lines, counted, not_small, size_note, tasks, test_blocks, tree_lines,
    why_not, work, UNDER,
};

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
fn held(section: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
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
    let lines = |root: &Path| work(root, "").map(|s| s.lines);
    assert_eq!(lines(&root), None);
    put(&root, "docs/a.md", "words\n");
    assert_eq!(lines(&root), None);
    put(&root, "rust/new.rs", &code(UNDER - 2));
    put(
        &root,
        "specs/open/features/375-x/plan.md",
        "## T05 the bath, again\n",
    );
    assert_eq!(lines(&root), Some(8));
    put(&root, "rust/a.rs", &code(21));
    let small = work(&root, "").unwrap();
    assert_eq!(small.lines, 9);
    for held in ["+words", "+++ b/rust/new.rs", "+fn f20() {}"] {
        assert!(small.diff.contains(held), "{held}: {}", small.diff);
    }
    assert!(!small.diff.contains("again"), "{}", small.diff);
    let plan = "## T05 the bath\n";
    assert_eq!(tasks(&root, plan), ["T05"]);
    put(&root, "rust/a.rs", &code(22));
    assert_eq!(lines(&root), None);
    assert!(tasks(&root, plan).is_empty());
}

const SAID: &str = "**Small change.** One bound is mended.\n";

// The setting `small-change-lines` of the repository `root`, committed.
fn limit(root: &Path, most: &str) {
    let real = super::super::questions::tests::root().join(".settings/knobs.json");
    put(
        root,
        ".settings/knobs.json",
        &std::fs::read_to_string(real).unwrap(),
    );
    let row = format!("{{\"small-change-lines\": {{\"state\": \"{most}\"}}}}");
    karo_os::testkit::knobs::write(root, &row);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the setting"]);
}

// Would catch: a change of ten to 49 lines that no review reads still asked every answer, label and approach item, or one asked none of
// them that its section does not call small, or that is past the setting; and the aims let go with the rest.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_change_its_section_calls_small_is_asked_its_aims_alone_up_to_the_setting() {
    let aim = LIST.replace("Measurement, quick count", "Aim, any work");
    let aim = aim.replace("measurements.md", "aim.md");
    let body = format!(
        "## T05 the bath\n\n{SAID}\nit takes 48 s, for a fault in 7 files.\n\n{LIST}\n{aim}"
    );
    let (root, dir) = held(&body);
    let list = "## A. Before\n\n1. **The goal.** x\n";
    put(&root, "docs/process/approach-checklist.md", list);
    limit(&root, "50");
    let decide = || run(&root, &["decide", "375", "T05"]);
    put(&root, "rust/a.rs", &code(20 + 49));
    let said = decide();
    assert_ne!(said.code, 0, "{}", said.stdout);
    let why = "no plan review rules on its three aims";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    for free in ["48 s", "7 files", "Measurement:", "Approach` block"] {
        assert!(!said.stderr.contains(free), "{free}: {}", said.stderr);
    }
    let aims = "**Aims.** (1) No complaint. (2) No amount. (3) The bound in `rust/a.rs` goes.\n";
    let plan = body.replace(SAID, &format!("{SAID}\n{aims}"));
    plan_files(&dir, &plan);
    let said = decide();
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(tasks(&root, &plan), ["T05"]);
    assert!(tasks(&root, &plan.replace(SAID, "")).is_empty());
    put(&root, "rust/a.rs", &code(20 + 50));
    let said = decide().stderr;
    for why in ["48 s", "Measurement:", "Approach` block"] {
        assert!(said.contains(why), "{why}: {said}");
    }
    // where every change is reviewed the word lets nothing past ten lines go
    limit(&root, "0");
    put(&root, "rust/a.rs", &code(20 + 50 + UNDER));
    assert!(work(&root, &plan).is_none());
}

// Would catch: a tree with code changed in tests alone read as not begun, so that its section's word let nothing go (S1963); and the word
// taken for a tree with nothing changed, or a change in tests called small without the word.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_change_in_tests_alone_is_small_by_its_section_s_word() {
    let (root, _dir) = held("## T05 the bath\n");
    let block = |n: usize| format!("a();\n#[cfg(test)]\nmod tests {{\n    b({n});\n}}\n");
    put(&root, "rust/b.rs", &block(1));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a test"]);
    let small = |section: &str| work(&root, section).map(|s| s.lines);
    assert_eq!(small(SAID), None);
    put(&root, "rust/a/tests.rs", &code(UNDER * 10));
    assert_eq!((small(SAID), small("")), (Some(0), None));
    std::fs::remove_file(root.join("rust/a/tests.rs")).unwrap();
    put(&root, "rust/b.rs", &block(2));
    assert_eq!((small(SAID), small("")), (Some(0), None));
}

// Would catch: documents or comments changed alone read as work not begun, so that make decide asks the whole section and every list of a
// change whose section says small (S1979, S1965); and the word taken for a tree where the plan section alone was written, or a change in
// documents called small without the word.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_change_in_documents_or_comments_alone_is_small_by_its_section_s_word() {
    let aims = "**Aims.** (1) No complaint. (2) No amount. (3) `docs/a.md` says the rule.\n";
    let body = format!("## T05 the bath\n\n{SAID}\n{aims}\nit takes 48 s.\n\n{LIST}");
    let (root, dir) = held("## T05 the bath\n");
    plan_files(&dir, &body);
    let small = |section: &str| work(&root, section).map(|s| s.lines);
    assert_eq!(small(SAID), None);
    let said = run(&root, &["decide", "375", "T05"]).stderr;
    for why in ["48 s", "Measurement:"] {
        assert!(said.contains(why), "{why}: {said}");
    }
    let commented = format!("// why\n{}", code(20));
    for (rel, text) in [("docs/a.md", "words\n"), ("rust/a.rs", &commented)] {
        put(&root, rel, text);
        assert_eq!((small(SAID), small("")), (Some(0), None), "{rel}");
        let said = run(&root, &["decide", "375", "T05"]);
        assert_eq!(said.code, 0, "{rel}: {}", said.stderr);
        put(&root, "rust/a.rs", &code(20));
        let _ = std::fs::remove_file(root.join("docs/a.md"));
    }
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
        // a file git does not track is counted once from the tree read whole, which holds it
        let read = format!("{} {}", git(&root, &["write-tree"]), root.display());
        git(&root, &["reset", "-q"]);
        let by_read = karo_base::untracked::given(&read, || tree_lines(&root));
        assert_eq!(by_read, Some(lines));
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
    task_files(&dir, "- [ ] T05 the bath\n");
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

// Would catch: a section that says small change over a change past the setting refused with no word of its size, so that its builder trims
// code until it passes (S2212); the size of a small one left for its builder to count (S2304); one over a tree with nothing changed told nothing of that; and the size said where the word holds, where it
// does not stand, or in a tree that holds several tasks' work.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_refusal_opens_with_the_size_that_makes_the_change_no_small_one() {
    let plan = format!("## T05 the bath\n\n{SAID}\nit takes 48 s.\n\n{LIST}");
    let (root, dir) = held("## T05 the well\n");
    limit(&root, "50");
    plan_files(&dir, &plan);
    let decide = || run(&root, &["decide", "375", "T05"]).stderr;
    assert_eq!(size_note(&root, false), "");
    let said = decide();
    let begun = "decide: refused - T05: its section says small change, but nothing outside `specs/` is changed yet";
    assert!(said.starts_with(begun), "{said}");
    put(&root, "rust/a.rs", &code(20 + 49));
    let small = size_note(&root, true);
    assert!(small.starts_with("this tree changes 49 code lines ("));
    assert!(small.ends_with(" under 50 (`small-change-lines`)"));
    assert_eq!(not_small(&root, &plan), None);
    // the size once, and not in a tree of several tasks (below)
    let said = decide();
    assert_eq!(said.matches("code lines (").count(), 1, "{said}");
    assert!(said.contains("decide: this tree changes 49 code lines ("),);
    put(&root, "rust/a.rs", &code(20 + 50));
    let size = "T05: its section says small change, but the tree changes 50 code lines (";
    let said = decide();
    let opens = format!("decide: refused - {size}");
    assert!(said.starts_with(&opens), "{said}");
    assert!(said.contains("only one under 50 (`small-change-lines`) is small"));
    assert_eq!(not_small(&root, "## T05 the bath\n"), None);
    let none = why_not(None, 50);
    assert!(none.contains("git gave no diff"), "{none}");
    write_pool(&root.join(".git"), &[]).unwrap();
    assert_eq!(not_small(&root, &plan), None);
    assert!(!decide().contains("code lines ("));
}

// Would catch: the form of a small change's section, which the fix builder's page no longer holds, not printed for work that may take it, code
// or a page alone; one printed that the checks then refuse; and one printed where the size allows none or the section stands in it already.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
#[test]
fn work_under_the_bound_is_given_the_form_of_its_section() {
    let (root, _) = held("## T05 the well\n");
    limit(&root, "50");
    let form = "`**Small change.** <what changed and why>`\n`**Aims.** (1) <";
    put(&root, "README.md", "a word\n");
    let page = size_note(&root, false);
    assert!(page.starts_with("this tree changes 0 code lines (") && page.contains(form));
    put(&root, "rust/a.rs", &code(20 + 49));
    let given = size_note(&root, false);
    for part in [form, "`**Guard.** (4)", "`**Should take.** <"] {
        assert!(given.contains(part), "{given}");
    }
    assert!(!size_note(&root, true).contains(form));
    let decide = || run(&root, &["decide", "375", "T05"]).stderr;
    assert!(decide().contains(form));
    put(&root, "rust/a.rs", &code(20 + 50));
    assert!(!size_note(&root, false).contains(form));
}

// Would catch: two tasks held for one tree judged by one section's word, so that a task whose own section claims nothing is asked nothing.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn two_tasks_of_one_tree_are_each_small_by_their_own_section() {
    let plan = format!("## T05 the bath\n\n{SAID}\n## T06 the well\n\n- **Approach**: x\n");
    let (root, _dir) = held(&plan);
    limit(&root, "50");
    let tree = Tree {
        tree: root.to_path_buf(),
        feature: "375".to_owned(),
        tasks: vec!["T05".to_owned(), "T06".to_owned()],
        since: String::new(),
    };
    write_pool(&root.join(".git"), &[tree]).unwrap();
    put(&root, "rust/a.rs", &code(20 + UNDER));
    assert_eq!(tasks(&root, &plan), ["T05"]);
    put(&root, "rust/a.rs", &code(21));
    assert_eq!(tasks(&root, &plan), ["T05", "T06"]);
}

// Catches a comment, a blank line, a test block or a test's own file read as code.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn the_code_lines_of_a_text_leave_out_its_tests_comments_and_blank_lines() {
    let text = "// why\nfn a() {}\n\n#[cfg(test)]\nmod tests {\n    fn b() {}\n}\nfn c() {}\n";
    let of = |path: &str| code_lines(path, text).into_iter().collect::<Vec<_>>();
    assert_eq!(of("rust/x/src/a.rs"), [2, 8]);
    assert_eq!(of("rust/x/src/a/tests.rs"), [0_usize; 0]);
    assert_eq!(of("docs/a.md"), [0_usize; 0]);
}

// Would catch a file with no lines to show (a binary one, a mode alone), one deleted or one whose name holds a space or " b/" lost from the
// paths a change is read by, or a line of a file's text taken for a head.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn a_diff_is_cut_at_each_file_s_head() {
    let diff = "diff --git a/x b/y.rs b/x b/y.rs\n--- a/x b/y.rs\t\n+++ /dev/null\n@@ -1 +0,0 @@\n-diff --git a/no b/no\ndiff --git a/i.png b/i.png\nBinary files differ\n";
    let parts = super::by_file(diff);
    let paths: Vec<&str> = parts.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(paths, ["x b/y.rs", "i.png"]);
    let whole: String = parts.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(whole, diff);
    assert!(super::tracked(Path::new("/nowhere")).is_empty());
}

// Catches a tick that asks git for the tree's whole work again for each question put to it, and one told of the work as it stood before
// its hold (S2083). The count that says whether a change is small is the same inside the hold.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none.
// Asserts PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled.
// Asserts TASK_APPROACH_ANSWERED.small_change_not_asked.
#[test]
fn the_tree_s_work_is_asked_of_git_once_in_a_hold() {
    let (root, _dir) = held("## T05 the bath\n");
    put(&root, "rust/new.rs", &code(3));
    let lines = || work(&root, "").map(|s| s.lines);
    let _ = (karo_os::held::makes(), karo_base::untracked::scans());
    let changed = || super::super::checklist::changed(&root);
    let asked = super::super::held_reads(|| (lines(), lines(), tree_lines(&root), changed()));
    let paths = asked.3;
    assert_eq!((asked.0, asked.1, asked.2), (Some(3), Some(3), Some(3)));
    assert!(paths.contains(&"rust/new.rs".to_owned()), "{paths:?}");
    let makes = karo_os::held::makes();
    assert_eq!((makes["tree's work"], makes["tree's diff"]), (1, 1));
    assert_eq!(karo_base::untracked::scans(), 1);
    put(&root, "rust/new.rs", &code(4));
    assert_eq!(lines(), Some(4));
}
