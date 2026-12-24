// Which changes a hand-in's scope is told of without a search of the tree.

use super::super::{Work, BASELINE};
use super::{commit, git, repo, section};

// The conversion of `X_Y` from HEAD to `now`, `listed` its queue entry's files.
fn work<'a>(listed: &'a [String], now: &'a str) -> Work<'a> {
    Work {
        revs: ("HEAD", now),
        ident: "X_Y",
        feature: "375-x",
        listed,
    }
}

// The tree's citing files are searched only for a change they alone can place: none for one its path, the queue's `files=` or its own
// citation places, a successor's record and another ident's `refs.json` among them, and none for a page of prose with no line of the
// ident's, which no search could place. A citing file's test names no ident, so it is placed by the search, and stays in scope.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_change_told_by_its_own_paths_and_citations_searches_no_tree() {
    let root = repo();
    commit(
        &root,
        "between",
        &[
            ("rust/a.rs", "// PROCESS: `X_Y`\n"),
            ("rust/a/tests.rs", "// a\n"),
            ("rust/b/tests.rs", "// Asserts X_Y.one.\n// a\n"),
            ("rust/listed.rs", "// a\n"),
            ("rust/other.rs", "// a\n"),
            ("docs/prose.md", "a\n"),
            ("docs/cited.md", "<!-- PROCESS: X_Y -->\n"),
            (BASELINE, "{}\n"),
        ],
    );
    let listed = ["rust/listed.rs".to_owned()];
    let next = ["376-y".to_owned()];
    let told = |path: &str| {
        let diff = section(path, &["// b"], &["// a"]);
        work(&listed, "HEAD").told(&root, &diff, &next)
    };
    for path in [
        "docs/process/X_Y/why.md",
        "docs/process/OTHER/refs.json",
        "docs/records/review-ledger/2026-12-50.md",
        "specs/375-x/tasks.md",
        "specs/376-y/plan.md",
        "rust/a.rs",
        "rust/listed.rs",
        "docs/prose.md",
        "docs/gone.md",
    ] {
        assert_eq!(told(path), Some(Vec::new()), "{path}");
    }
    assert_eq!(
        told("rust/b/tests.rs"),
        Some(vec!["rust/b/tests.rs".to_owned()])
    );
    for path in ["rust/a/tests.rs", "rust/other.rs", "rust/gone.rs", BASELINE] {
        assert_eq!(told(path), None, "{path}");
    }
    let out = |path: &str, text: &str| {
        std::fs::write(root.join(path), text).unwrap();
        git(&root, &["add", "-A"]);
        let now = git(&root, &["write-tree"]);
        git(&root, &["reset", "-q", "--hard"]);
        let refused = work(&listed, now.trim()).refused(&root, None, false);
        refused.unwrap().len()
    };
    assert_eq!(out("rust/a/tests.rs", "// b\n"), 0);
    assert_eq!(out("rust/b/tests.rs", "// Asserts X_Y.two.\n// a\n"), 0);
    assert_eq!(out("rust/other.rs", "// b\n"), 1);
    // a citation taken out is the conversion's work; a page with none before or after is out of scope
    assert_eq!(out("docs/cited.md", "\n"), 0);
    assert_eq!(out("docs/prose.md", "<!-- b -->\n"), 1);
    // told by its own line, a change of its code is refused as before
    assert_eq!(
        out("rust/b/tests.rs", "// Asserts X_Y.one.\nfn b() {}\n"),
        1
    );
}
