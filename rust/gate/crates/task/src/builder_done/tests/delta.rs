//! 468 T151: the hand-in reads its own delta for the two defects the lane's fix-ups carried that no check of theirs could see - an
//! item inserted between another item's doc comment and that item (f176, f183), and a scratch file at the repository's root (f211)
//! or under a root scratch directory (477 T457).

use std::path::PathBuf;

use l7r_gate_core::ci::fixtures::{commit, put};

use super::super::delta;
use super::{done, refused};
use crate::builder_tree::tests::{env, layout_world, words};
use crate::builder_tree::{self, Env};

/// `tier/tests.rs` as lane-124's batch carried it, before its fix-up ee42b338c8.
const BEFORE: &str = "use x;\n\n/// Whether `done` holds within five seconds, asked every 20 ms.\nfn within(done: impl Fn() -> bool) -> bool {\n    done()\n}\n";

/// The fixture's clone with `path` committed as `text`, and the tree `T01` took on it.
fn held_on(
    tag: &str,
    path: &str,
    text: &str,
) -> (l7r_shared::tempdir::TempDir, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    commit(&root, ".gitignore", "*.profraw\n");
    commit(&root, path, text);
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    (dir, root, e, tree)
}

const TIER: &str = "rust/gate/crates/lane/src/dispatch/builder/tier/tests.rs";

#[test]
fn an_item_inserted_under_another_s_doc_comment_is_refused() {
    // RED FIRST (f176, lane-124's fix-up ee42b338c8, again as f183 in lane-125's 48c4a2da2d): `env_of` and its test put between
    // `within`'s doc line and `within`, so the line documents `env_of` and `within` has none - the old hand-in committed it
    let (_dir, root, e, b1) = held_on("delta-doc", TIER, BEFORE);
    let after = BEFORE.replace(
        "asked every 20 ms.\n",
        "asked every 20 ms.\n/// The runner's environment naming `program` and `sh`, nothing else.\nfn env_of(program: String) -> String {\n    program\n}\n\n#[test]\nfn the_environment_names_nothing_else() {}\n\n",
    );
    put(&b1, TIER, &after);
    let said = done(&root, &e, "T01", "m", "");
    refused(&root, &said, &format!("{TIER}: the doc comment `/// Whether `done` holds within five seconds, asked every 20 ms.` now stands on the inserted `fn env_of(program: String) -> String {{`"));
    assert!(
        said.stderr
            .contains("move the inserted item above that doc comment"),
        "{}",
        said.stderr
    );
}

#[test]
fn a_doc_extended_an_attribute_added_or_an_item_renamed_is_not_refused() {
    let (_dir, root, e, b1) = held_on("delta-doc-fine", TIER, BEFORE);
    // a doc line appended, an attribute added on the same item, the item's line rewritten, a new item above the doc
    let after = BEFORE
        .replace(
            "asked every 20 ms.\n",
            "asked every 20 ms.\n/// Its last answer is the one read.\n#[must_use]\n",
        )
        .replace("fn within(done", "pub fn within(done")
        .replace("use x;\n\n", "use x;\n\n/// One.\nfn one() {}\n\n");
    put(&b1, TIER, &after);
    let said = done(&root, &e, "T01", "m", "");
    assert_eq!(said.code, 0, "{}", said.stderr);
}

#[test]
fn a_scratch_file_at_the_repository_s_root_is_refused() {
    // RED FIRST (f211, lane-160's fix-up f216bf13f9 committed another task's empty `468-t147-done.log` at the root; 1e8 history
    // holds `.git-468-t133-done.log` and `l7r-guard-permits.jsonl` there too) - the old hand-in committed each
    for stray in [
        "468-t147-done.log",
        ".git-468-t133-done.log",
        "l7r-guard-permits.jsonl",
        "470-t5-notes.md",
    ] {
        let (_dir, root, e, b1) = held_on("delta-stray", "scripts/a.py", "a = 1\n");
        put(&b1, "scripts/a.py", "a = 2\n");
        put(&b1, stray, "");
        let said = done(&root, &e, "T01", "m", "");
        refused(
            &root,
            &said,
            &format!(
                "a scratch file in the tree: {stray} (rm {})",
                b1.join(stray).display()
            ),
        );
    }
    // a root file of no scratch shape, and a measurement's own prefixed file below the root, are work
    let (_dir, root, e, b1) = held_on("delta-root-fine", "scripts/a.py", "a = 1\n");
    put(&b1, "NOTICE.md", "n\n");
    put(
        &b1,
        "docs/records/measurements/2026-12-04/468-t151-x/468-t151-run.log",
        "r\n",
    );
    assert_eq!(done(&root, &e, "T01", "m", "").code, 0);
}

#[test]
fn a_new_file_under_a_root_scratch_directory_is_refused() {
    // RED FIRST (477 T457: 483 T54's hand-in 2fd9ab81de committed its builder's empty `scratchpad/483-t54-done.log`, a log
    // redirected by a relative path into the tree) - the old hand-in committed each, its check reading root files alone
    for stray in [
        "scratchpad/483-t54-done.log",
        "scratch/notes.txt",
        "tmp/a/b.json",
    ] {
        let (_dir, root, e, b1) = held_on("delta-scratch-dir", "scripts/a.py", "a = 1\n");
        put(&b1, "scripts/a.py", "a = 2\n");
        put(&b1, stray, "");
        let said = done(&root, &e, "T01", "m", "");
        refused(
            &root,
            &said,
            &format!("{stray} (rm {})", b1.join(stray).display()),
        );
    }
    // a tracked scratch file's removal (this task's own cleanup of 483 T54's log) and a `tmp/` below the root are work
    let (_dir, root, e, b1) = held_on("delta-scratch-gone", "scratchpad/483-t54-done.log", "");
    std::fs::remove_file(b1.join("scratchpad/483-t54-done.log")).unwrap();
    put(&b1, "rust/x/tmp/tests.rs", "\n");
    assert_eq!(done(&root, &e, "T01", "m", "").code, 0);
}

#[test]
fn the_diff_reader_names_each_displaced_doc_and_passes_a_replaced_item() {
    let diff = "+++ b/a.rs\n@@ -1,2 +1,4 @@\n /// Doc of b.\n+fn a() {}\n+\n fn b() {}\n+++ b/c.rs\n@@ -1,2 +1,2 @@\n /// Doc of d.\n-fn d() {}\n+fn e() {}\n+++ b/n.md\n@@ -1 +1,2 @@\n /// not rust\n+fn x() {}\n x\n";
    assert_eq!(
        delta::displaced(diff),
        vec![
            "a.rs: the doc comment `/// Doc of b.` now stands on the inserted `fn a() {}`"
                .to_owned()
        ]
    );
    // an insertion that runs to the hunk's end has no old item after it
    assert!(delta::displaced("+++ b/a.rs\n /// Doc.\n+fn a() {}\n").is_empty());
    // a `pub`, `pub(...)` and qualified item is an item too
    for new in ["pub fn a() {}", "pub(crate) async fn a() {}", "pub(super)"] {
        let diff = format!("+++ b/a.rs\n /// Doc.\n+{new}\n fn b() {{}}\n");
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
