// The ledger's readers judged over fixture repositories, the change alone.

use std::path::Path;

use super::super::tests::{based, commit, put, repo};
use super::{cli, covered, LIST};

const READS: &str = "const L: &str = \".tooling/logs/review-ledger\";\n";

fn line(file: &str) -> String {
    format!("{{\"file\": \"{file}\", \"reads\": \"rows counted\"}}\n")
}

// A repository whose base holds one listed reader, `rust/a.rs`, and one that was never listed, `rust/old.rs`.
fn world(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = repo(tag);
    put(&dir, "rust/a.rs", READS);
    put(&dir, "rust/old.rs", READS);
    put(&dir, LIST, &line("rust/a.rs"));
    commit(&dir);
    based(&dir);
    dir
}

// The refusal's lines before its closing paragraph; none where the check passes.
fn refused(dir: &Path) -> Vec<String> {
    let got = cli(&[dir.to_string_lossy().into_owned()], Path::new("/nowhere"));
    assert_eq!(got.code == 0, got.stderr.is_empty(), "{}", got.stderr);
    got.stderr
        .lines()
        .take_while(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn a_reader_the_change_did_not_touch_refuses_nothing() {
    let dir = world("ledger-readers-untouched");
    put(&dir, "rust/b.rs", "fn b() {}\n");
    assert_eq!(refused(&dir), Vec::<String>::new());
}

// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn a_reader_added_is_refused_with_its_line_until_it_is_listed() {
    let dir = world("ledger-readers-added");
    put(&dir, "rust/b.rs", "use karo_records::ledger::folder;\n");
    let got = refused(&dir);
    assert_eq!(got, ["rust/b.rs: reads the review ledger and is not listed - add to rust/gate/crates/checks/ledger-readers.jsonl: {\"file\": \"rust/b.rs\", \"reads\": \"<what it reads the rows for>\"}"]);
    put(&dir, LIST, &[line("rust/a.rs"), line("rust/b.rs")].concat());
    assert_eq!(refused(&dir), Vec::<String>::new());
}

// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn a_comment_or_a_test_that_names_the_ledger_is_no_reader() {
    let dir = world("ledger-readers-comment");
    put(&dir, "rust/b.rs", "    // .tooling/logs/review-ledger\n");
    put(&dir, "rust/c/tests.rs", READS);
    put(&dir, "docs/b.rs", READS);
    assert_eq!(refused(&dir), Vec::<String>::new());
    assert!(covered("rust/c/src/b.rs"));
    for path in ["rust/c/tests/b.rs", "rust/c/b_tests.rs", "rust/c/b.md"] {
        assert!(!covered(path), "{path}");
    }
}

// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn a_listed_reader_gone_or_reading_no_longer_is_refused() {
    let dir = world("ledger-readers-gone");
    let want = ["rust/a.rs: listed, and reads the review ledger no longer - drop its line from rust/gate/crates/checks/ledger-readers.jsonl"];
    put(&dir, "rust/a.rs", "// review-ledger\n");
    assert_eq!(refused(&dir), want);
    std::fs::remove_file(dir.join("rust/a.rs")).unwrap();
    assert_eq!(refused(&dir), want);
    put(&dir, LIST, "");
    assert_eq!(refused(&dir), Vec::<String>::new());
}

// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn a_reader_moved_owes_its_new_line_and_the_old_one_dropped() {
    let dir = world("ledger-readers-moved");
    std::fs::rename(dir.join("rust/a.rs"), dir.join("rust/m.rs")).unwrap();
    put(&dir, LIST, &[line("rust/a.rs"), line("rust/m.rs")].concat());
    commit(&dir);
    let got = refused(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("rust/a.rs: listed, and reads"));
}

// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn a_changed_list_has_each_line_judged() {
    let dir = world("ledger-readers-list");
    let empty = "{\"file\": \"rust/old.rs\", \"reads\": \" \"}\n";
    put(
        &dir,
        LIST,
        &[&line("rust/a.rs"), &line("rust/none.rs"), empty, "no row\n"].concat(),
    );
    let got = refused(&dir);
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(got[0].starts_with(
        "rust/gate/crates/checks/ledger-readers.jsonl:3: not a reader with its reason"
    ));
    assert!(got[1].starts_with("rust/gate/crates/checks/ledger-readers.jsonl:4: "));
    assert!(got[2].starts_with("rust/none.rs: listed, and reads"));
}

// The list changed by its folder's new name is the list still, so every file on it is judged.
// Asserts CHECK_PASS_OWES_LEDGER_ROW.row_never_a_task_state.
#[test]
fn the_list_is_judged_once_its_folder_has_moved() {
    let dir = world("ledger-readers-moved");
    karo_gate_core::ci::fixtures::settings_moved(&dir);
    put(
        &dir,
        LIST,
        &[line("rust/a.rs"), line("rust/none.rs")].concat(),
    );
    let got = refused(&dir);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].starts_with("rust/none.rs: listed, and reads"));
}
