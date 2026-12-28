// Which entries are a change's own, and what the copy without them holds.

use super::super::super::tests::git;
use super::super::tests::{put, world};
use super::{copy, less, names, written, Own};

fn of(number: &str, task: &str) -> Own {
    Own::of_tasks(number, &[(task.to_owned(), String::new())])
}

// Would catch the work's own entry left where a search meets it, by the task it names, uncommitted, or in a file not yet tracked; its words
// left on a card or in an older entry; a decision it adds or takes out shown as it leaves it; another's entry left out with it; a copy made where nothing is to be left out; and
// a decision copied that it never wrote in.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn the_copy_leaves_out_the_change_s_own_entry_and_nothing_else() {
    let (root, _dir) = world();
    let out = crate::checks::scratch("cut");
    for own in [Own::default(), of("999", "T0")] {
        let at = copy(&root, &out, &own);
        assert!(at.join("commit.md").is_file() && !at.join("docs").exists());
    }
    let process = root.join("docs/process");
    put(&process, "GONE/CLAUDE.md", "- `old`: taken out.\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "another decision"]);
    let was = std::fs::read_to_string(process.join("A/history.md")).unwrap();
    put(
        &process,
        "A/history.md",
        &format!("{was}\n## Mine, by no task (2026-12-26)\n\n- **Taken**: `one`.\n")
            .replace("`one`.", "`one`, till mine."),
    );
    put(&process, "A/CLAUDE.md", "- `mine`: new words.\n");
    put(&process, "NEW/CLAUDE.md", "- `mine`: a new decision.\n");
    put(
        &process,
        "NEW/history.md",
        "## Mine too (2026-12-26)\n\nx\n",
    );
    put(&process, "NEW/notes.md", "## No entry\n");
    std::fs::remove_file(process.join("GONE/CLAUDE.md")).unwrap();
    let at = copy(&root, &out, &of("999", "T01"));
    let read = |f: &str| std::fs::read_to_string(at.join("docs/process").join(f)).unwrap();
    assert_eq!(read("A/history.md"), was);
    assert_eq!(read("A/history/01.md"), "");
    assert!(read("A/CLAUDE.md").contains("`two`") && !read("A/CLAUDE.md").contains("mine"));
    // no other decision is copied: at the commit the one it takes out stands, and the one it adds does not
    let held = std::fs::read_dir(at.join("docs/process")).unwrap();
    assert_eq!(held.count(), 1);
    let over = super::histories::laid_over(&root, &at);
    assert_eq!(over["docs/process/GONE/CLAUDE.md"], "- `old`: taken out.\n");
    assert!(!over.keys().any(|p| p.contains("/NEW/")));
}

// Would catch a landed fix's entry read as an earlier attempt at itself, and its words on a card shown to the search.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn a_landed_fix_s_own_entries_are_those_its_commit_wrote() {
    let (root, _dir) = world();
    put(
        &root.join("docs/process"),
        "A/history/02.md",
        "## By hand (2026-12-26)\n\nx\n",
    );
    let card = "docs/process/A/CLAUDE.md";
    let was = std::fs::read_to_string(root.join(card)).unwrap();
    put(&root, card, "- `one`: by hand.\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "fix"]);
    let own = Own::of_commit(&root, "HEAD");
    assert_eq!(own.before, [(card.to_owned(), Some(was))].into());
    assert_eq!(
        own.headings.iter().collect::<Vec<_>>(),
        ["By hand (2026-12-26)"]
    );
    assert_eq!(
        less("a\n## By hand (2026-12-26)\nb\n## Other\nc\n", &own),
        "a\n## Other\nc\n"
    );
}

// Would catch an entry that only moved to another file taken for the change's own, a heading of a page that is no history, and a task's id
// found inside a longer one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.own_entry_left_out.
#[test]
fn a_moved_entry_or_another_page_s_heading_is_not_its_own() {
    let diff = "diff --git a/docs/process/A/history.md b/docs/process/A/history.md\n-## Moved\n+## New\ndiff --git a/docs/process/x.md b/docs/process/x.md\n+## A page's\ndiff --git a/docs/process/A/history/01.md b/docs/process/A/history/01.md\n+## Moved\n+text\n";
    assert_eq!(written(diff).into_iter().collect::<Vec<_>>(), ["New"]);
    assert!(
        names("x (2026-12-26, 999 T01)", "999 T01")
            && !names("999 T011", "999 T01")
            && !names("1999 T01", "999 T01")
    );
    assert_eq!(of("standalone", "S12").ids, ["S12"]);
    assert_eq!(of("999", "T01").ids, ["999 T01", "F999.T01"]);
}
