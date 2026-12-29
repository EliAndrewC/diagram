// The hand-in reads its own delta for two defects no other check sees: an item inserted between another item's doc comment and that
// item, and a scratch file at the repository's root or under a root scratch directory.

use super::super::delta;
use super::world;

const TIER: &str = "rust/gate/crates/lane_dispatch/src/dispatch/builder/tier/tests.rs";

#[test]
fn an_item_inserted_under_another_s_doc_comment_is_refused() {
    // `env_of` and its test put between `within`'s doc line and `within`, so the line documents `env_of` and `within` has none
    let w = world("delta-doc", "T01");
    w.change(" M", TIER, "x\n");
    w.says.borrow_mut().diff = format!("+++ b/{TIER}\n@@ -3,2 +3,10 @@ use x;\n // Whether `done` holds within five seconds, asked every 20 ms.\n+// The runner's environment naming `program` and `sh`, nothing else.\n+fn env_of(program: String) -> String {{\n+    program\n+}}\n+\n+#[test]\n+fn the_environment_names_nothing_else() {{}}\n+\n fn within(done: impl Fn() -> bool) -> bool {{\n");
    let said = w.done("T01", "m");
    w.refused(&said, &format!("{TIER}: the doc comment `// Whether `done` holds within five seconds, asked every 20 ms.` now stands on the inserted `fn env_of(program: String) -> String {{`"));
    let how = "move the inserted item above that doc comment";
    assert!(said.stderr.contains(how), "{}", said.stderr);
}

#[test]
fn a_doc_extended_an_attribute_added_or_an_item_renamed_is_not_refused() {
    // a new item above the doc, a doc line appended, an attribute added on the same item, the item's line rewritten
    let diff = "+++ b/a.rs\n@@ -1,5 +1,10 @@\n use x;\n \n+// One.\n+fn one() {}\n+\n // Whether `done` holds within five seconds, asked every 20 ms.\n-fn within(done: impl Fn() -> bool) -> bool {\n+// Its last answer is the one read.\n+#[must_use]\n+pub fn within(done: impl Fn() -> bool) -> bool {\n     done()\n";
    assert_eq!(delta::displaced(diff), Vec::<String>::new());
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused.
#[test]
fn a_scratch_file_in_the_tree_is_refused_with_the_command_that_removes_it() {
    let w = world("delta-stray", "T01");
    w.change(" M", "scripts/a.py", "a = 2\n");
    w.change("??", "468-t147-done.log", "");
    let at = w.b1.join("468-t147-done.log");
    let why = format!(
        "a scratch file in the tree: 468-t147-done.log (rm {})",
        at.display()
    );
    w.refused(&w.done("T01", "m"), &why);
}

// The files of `paths`, each with its status, the hand-in calls scratch.
fn strays(paths: &[(&str, &str)]) -> Vec<String> {
    let own = |(xy, path): &(&str, &str)| ((*xy).to_owned(), (*path).to_owned());
    delta::stray(&paths.iter().map(own).collect::<Vec<_>>())
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused.
#[test]
fn a_scratch_file_at_the_repository_s_root_is_refused() {
    // the first three are names of scratch files once committed at the root; the last two have a builder's `<feature>-t<n>-` and
    // `standalone-s<n>-` prefix
    for stray in [
        "468-t147-done.log",
        ".git-468-t133-done.log",
        "karo-guard-permits.jsonl",
        "470-t5-notes.md",
        "standalone-s2-notes.md",
    ] {
        assert_eq!(strays(&[(" M", "scripts/a.py"), ("??", stray)]), [stray]);
    }
    // a root file of no scratch shape, and a measurement's own prefixed file below the root, are work
    let run = "specs/closed/features/468-x/measurements/2026-12-04/468-t151-x/468-t151-run.log";
    assert!(strays(&[("??", "NOTICE.md"), ("??", run)]).is_empty());
    for work in [
        "standalone-s-x.md",
        "standalone-s2.md",
        "x-s2-y.md",
        "standalone-t2-y.md",
    ] {
        assert!(strays(&[("??", work)]).is_empty(), "{work}");
    }
}

// Asserts BUILDER_SCRATCH_NOT_COMMITTED.root_scratch_refused.
#[test]
fn a_new_file_under_a_root_scratch_directory_is_refused() {
    // a log redirected by a relative path into the tree lands here, where a check of root files alone would not see it
    for stray in [
        "scratchpad/483-t54-done.log",
        "scratch/notes.txt",
        "tmp/a/b.json",
    ] {
        assert_eq!(strays(&[(" M", "scripts/a.py"), ("??", stray)]), [stray]);
        // staged whole, and named to the index alone (`git add -N`), whose `A` is the second letter
        assert_eq!(strays(&[("A ", stray), (" A", stray)]), [stray, stray]);
    }
    // a tracked scratch file's removal and a `tmp/` below the root are work
    let gone = (" D", "scratchpad/483-t54-done.log");
    assert!(strays(&[gone, ("??", "rust/x/tmp/tests.rs")]).is_empty());
}

#[test]
fn the_diff_reader_names_each_displaced_doc_and_passes_a_replaced_item() {
    let diff = "+++ b/a.rs\n@@ -1,2 +1,4 @@\n // Doc of b.\n+fn a() {}\n+\n fn b() {}\n+++ b/c.rs\n@@ -1,2 +1,2 @@\n // Doc of d.\n-fn d() {}\n+fn e() {}\n+++ b/n.md\n@@ -1,2 +1,3 @@\n // not rust\n+fn x() {}\n x\n";
    assert_eq!(
        delta::displaced(diff),
        vec![
            "a.rs: the doc comment `// Doc of b.` now stands on the inserted `fn a() {}`"
                .to_owned()
        ]
    );
    // an insertion that runs to the hunk's end has no old item after it
    assert!(delta::displaced("+++ b/a.rs\n@@ -1 +1,2 @@\n // Doc.\n+fn a() {}\n").is_empty());
    // an inserted line that opens as a header does ends no run
    let plus = "+++ b/a.rs\n@@ -1,2 +1,4 @@\n // Doc.\n+fn a() {}\n+++ x\n fn b() {}\n";
    assert_eq!(delta::displaced(plus).len(), 1);
    // a `pub`, `pub(...)` and qualified item is an item too
    for new in ["pub fn a() {}", "pub(crate) async fn a() {}", "pub(super)"] {
        let diff = format!("+++ b/a.rs\n@@ -1,2 +1,3 @@\n // Doc.\n+{new}\n fn b() {{}}\n");
        assert_eq!(
            delta::displaced(&diff).len(),
            usize::from(new != "pub(super)"),
            "{new}"
        );
    }
    assert!(delta::stray(&[
        ("??".to_owned(), "x/468-t1-a.log".to_owned()),
        (" M".to_owned(), "468-t1-a.log".to_owned())
    ])
    .is_empty());
}
