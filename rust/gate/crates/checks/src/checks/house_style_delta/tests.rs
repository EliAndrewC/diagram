// What this change wrote, and what it did not.

use super::super::tests::{based, commit, git, put, repo};
use super::{british, british_in, cli, exempt_path, findings};

fn base(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = repo(tag);
    put(&dir, "base.md", "the pre-existing colour stays here\n");
    commit(&dir);
    based(&dir);
    dir
}

#[test]
fn a_word_this_change_wrote_is_named_with_its_line_and_an_untracked_file_is_scanned() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = base("wrote");
    put(
        &dir,
        "base.md",
        "the pre-existing colour stays here\nan added behaviour line\n",
    );
    put(&dir, "new.md", "a fresh centre here\n");
    let got = findings(&dir);
    assert_eq!(
        got,
        [
            "base.md:2: 'behaviour' - CLAUDE.md: American spellings, project-wide",
            "new.md:1: 'centre' - CLAUDE.md: American spellings, project-wide"
        ]
    );
    let refused = cli(&[dir.display().to_string()]);
    assert_eq!(refused.code, 1);
    assert!(refused.stdout.contains("2 British spelling(s)"));
}

// What it catches: an untracked file passed over for its size, which leaves `make quick` green until the file is tracked (S1540). The one
// word stands past the 2,000,000 bytes the scan once stopped at, so a file read only in part fails too.
#[test]
fn an_untracked_file_is_scanned_to_its_end_whatever_its_size() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = base("large");
    let filler = "a plain line of nothing\n".repeat(100_000);
    std::fs::write(
        dir.join("large.md"),
        format!("{filler}a fresh centre here\n"),
    )
    .unwrap();
    std::fs::write(dir.join("large-clean.md"), &filler).unwrap();
    let found = findings(&dir);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("large.md:100001: 'centre'"));
}

#[test]
fn a_quotation_a_code_span_and_a_straight_quote_in_prose_are_someone_else_s() {
    // Asserts HOUSE_STYLE_CORRECTED.quotations_held.
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = base("quoted");
    put(&dir, "a.md", "<blockquote>\nthe colour there\n</blockquote>\nnames `colour` here\nsaid \"colour\" once\n");
    assert_eq!(findings(&dir), Vec::<String>::new());
    put(&dir, "b.py", "s = \"colour\"\n");
    assert_eq!(findings(&dir).len(), 1);
}

#[test]
fn a_moved_line_is_not_flagged_but_a_changed_one_owes_the_fix() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = repo("moved");
    put(
        &dir,
        "a.md",
        "one line of colour text here\nanother line of neighbour text\n",
    );
    commit(&dir);
    based(&dir);
    put(&dir, "a.md", "another line of neighbour text\n");
    put(&dir, "b.md", "one line of colour text here\n");
    assert_eq!(findings(&dir), Vec::<String>::new());
    put(&dir, "b.md", "one line of colour text there\n");
    assert_eq!(findings(&dir).len(), 1);
}

#[test]
fn a_whole_file_only_moved_is_nothing_this_change_wrote() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = repo("whole");
    put(&dir, "a.md", "one line of colour text here\n");
    commit(&dir);
    based(&dir);
    std::fs::rename(dir.join("a.md"), dir.join("b.md")).unwrap();
    assert_eq!(findings(&dir), Vec::<String>::new());
}

#[test]
fn a_line_the_base_already_held_and_a_short_one_copied_are_told_apart() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = base("copied");
    put(&dir, "copy.md", "the pre-existing colour stays here\n");
    put(&dir, "short.md", "a colour\n");
    let got = findings(&dir);
    assert_eq!(got.len(), 1);
    assert!(got[0].starts_with("short.md:1:"));
}

#[test]
fn only_a_whole_line_the_base_held_passes_whatever_its_length_or_indent() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    // Catches a line passed for standing only inside a longer base line, and a short line the base held reported.
    let dir = repo("whole-line");
    put(
        &dir,
        "a.md",
        "    our colour\nthe pre-existing colour stays here\n",
    );
    commit(&dir);
    based(&dir);
    put(&dir, "b.md", "our colour\n");
    put(&dir, "c.md", "pre-existing colour stays\n");
    let got = findings(&dir);
    assert_eq!(
        got,
        ["c.md:1: 'colour' - CLAUDE.md: American spellings, project-wide"]
    );
}

#[test]
fn a_british_word_inside_a_name_is_not_reported() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    // Asserts HOUSE_STYLE_CORRECTED.names_kept.
    let dir = base("name");
    let names = "by (Mary Neighbour Parent) in 1900\nkept as customs-fisheries-catalogue-1883\n";
    put(&dir, "a.md", names);
    assert_eq!(findings(&dir), Vec::<String>::new());
    // a line is read alone, so a name broken over two is reported, and its writer quotes it
    put(&dir, "a.md", "by Mary\nNeighbour Parent\n");
    assert_eq!(findings(&dir).len(), 1);
}

#[test]
fn what_is_exempt_by_its_path() {
    // Asserts HOUSE_STYLE_CORRECTED.rule_files_exempt.
    for path in [
        "CLAUDE.md",
        "specs/open/features/236-x/request.md",
        "tests/hooks/fixtures/x.txt",
        ".worktrees/b1/y.md",
        "x/.worktrees/y.md",
        "specs/open/features/412-x/measure/a_cells_by_address.txt",
        "rust/gate/crates/archive/src/mimetypes.tsv",
        // a feature in the open and closed folders is exempt as a flat one is
        "specs/open/features/236-x/request.md",
        "specs/closed/features/236-x/request/01-a.md",
        "specs/closed/features/412-x/measure/a_rows_raw.txt",
    ] {
        assert!(exempt_path(path), "{path}");
    }
    for path in [
        "docs/a.md",
        "specs/open/features/412-x/a_cells_by_address.txt",
        "specs/open/features/412-x/a_cells_by_address.txt",
        "docs/.worktrees",
        // a directory named `.clones` holds no other tree's copy: it is any other directory
        "x/.clones/y.md",
        ".clones/b1/y.md",
    ] {
        assert!(!exempt_path(path), "{path}");
    }
    let dir = base("exempt");
    put(
        &dir,
        "specs/open/features/236-x/request.md",
        "a colour of ours here today\n",
    );
    put(&dir, "big.md", &"x".repeat(2_000_001));
    assert_eq!(findings(&dir), Vec::<String>::new());
    assert_eq!(cli(&[dir.display().to_string()]).code, 0);
}

#[test]
fn the_word_table_is_the_guard_s_own_and_the_self_test_passes() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    assert!(british().contains(&"colour") && british().contains(&"centre"));
    // held, so that the self-test's own repository is made in memory
    let _held = karo_os::testkit::git::elsewhere();
    assert!(cli(&["--selftest".to_owned()])
        .stdout
        .contains("selftest ok"));
}

#[test]
fn a_staged_move_is_nothing_this_change_wrote_and_no_base_reads_the_worktree() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = repo("staged");
    put(&dir, "a.md", "one line of colour text here\n");
    commit(&dir);
    based(&dir);
    std::fs::copy(dir.join("a.md"), dir.join("b.md")).unwrap();
    git(&dir, &["add", "-A"]);
    assert_eq!(findings(&dir), Vec::<String>::new());
    let none = repo("nobase");
    put(&none, "a.md", "one line of plain text here\n");
    commit(&none);
    put(&none, "b.md", "a line of colour text here\n");
    assert_eq!(findings(&none).len(), 1);
}

// Work already checked is no part of the delta where a base is named; with none named, all that main lacks is.
#[test]
fn a_named_base_leaves_out_what_was_committed_below_it() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = base("named");
    put(&dir, "handed-in.md", "a fresh centre here\n");
    commit(&dir);
    assert_eq!(findings(&dir).len(), 1);
    let at = || karo_gate_core::delta_base::with("HEAD", || findings(&dir));
    assert_eq!(at(), Vec::<String>::new());
    put(&dir, "mine.md", "a new behaviour here\n");
    let mine = "mine.md:1: 'behaviour' - CLAUDE.md: American spellings, project-wide";
    assert_eq!(at(), [mine]);
}

#[test]
fn a_long_line_is_scanned_to_its_end_and_a_word_counts_only_whole() {
    // its one British word stands at the very end of a line of 60,000 characters: a scan that gave up on the way would find none
    let line = format!("{{\"x\": \"{}colour\"}}", "a b ".repeat(15_000));
    let found = |text: &str| -> Vec<String> {
        let at = british_in(text).into_iter();
        at.map(|(from, to)| text[from..to].to_owned()).collect()
    };
    assert_eq!(found(&line), ["colour"]);
    let whole = found("Centre, \u{e9}colour colour_x colours2 (COLOUR)");
    assert_eq!(whole, ["Centre", "COLOUR"]);
}

// Would catch an added line that opens with plus signs taken for the diff's header: the lines after it numbered short, or read as
// another file's.
#[test]
fn a_line_after_one_that_opens_with_plus_signs_keeps_its_number_and_its_file() {
    // Asserts HOUSE_STYLE_CORRECTED.delta_fails_quick.
    let dir = base("plus-signs");
    let text =
        "the pre-existing colour stays here\n++count\n++ b/other.md\nan added behaviour line\n";
    put(&dir, "base.md", text);
    assert_eq!(
        findings(&dir),
        ["base.md:4: 'behaviour' - CLAUDE.md: American spellings, project-wide"]
    );
}
