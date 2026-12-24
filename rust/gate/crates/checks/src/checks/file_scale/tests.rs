// The bar, its carve-out, and the directory ceiling.

use std::fmt::Write as _;
use std::path::Path;

use super::super::scratch;
use super::super::tests::{commit, put, repo};
use super::{
    cli, crowded, dir_counts, raw_lines, run, DIR_GUIDANCE, GUIDANCE, HEADER_LINES, MARKER,
    MAX_LINES,
};

fn lines(n: usize) -> String {
    "x = 1\n".repeat(n)
}

fn ask(args: &[&str]) -> super::Outcome {
    cli(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
}

// Asserts FILE_LINE_CAP.over_bar_refused.
#[test]
fn the_bar_is_a_thousand_raw_lines_and_a_thousand_itself_passes() {
    let dir = scratch("bar");
    put(&dir, "edge.rs", &lines(MAX_LINES));
    put(&dir, "big.rs", &lines(MAX_LINES + 1));
    let scan = run(&dir);
    assert_eq!(
        (scan.over.len(), scan.over[0].0.as_str(), scan.scanned),
        (1, "big.rs", 2)
    );
    assert_eq!(raw_lines(b"a\nb"), 2);
    assert_eq!(raw_lines(b"\n\n"), 2);
    assert_eq!(raw_lines(b""), 0);
}

// Asserts FILE_LINE_CAP.reason_in_file.
#[test]
fn a_justified_file_passes_and_a_bare_or_buried_marker_does_not() {
    let dir = scratch("marker");
    put(
        &dir,
        "ok.rs",
        &format!(
            "# {MARKER} an ordered registry whose row order is the execution contract\n{}",
            lines(MAX_LINES + 1)
        ),
    );
    put(
        &dir,
        "thin.rs",
        &format!("# {MARKER} ordered\n{}", lines(MAX_LINES + 1)),
    );
    put(
        &dir,
        "late.rs",
        &format!(
            "{}# {MARKER} an ordered registry whose rows are the contract\n{}",
            lines(HEADER_LINES + 1),
            lines(MAX_LINES)
        ),
    );
    let scan = run(&dir);
    assert_eq!(
        scan.justified
            .iter()
            .map(|(p, ..)| p.as_str())
            .collect::<Vec<_>>(),
        ["ok.rs"]
    );
    assert_eq!(
        scan.over
            .iter()
            .map(|(p, _)| p.as_str())
            .collect::<Vec<_>>(),
        ["late.rs", "thin.rs"]
    );
    let listed = ask(&["--list", &dir.display().to_string()]);
    assert!(
        listed.stdout.contains("JUSTIFIED: an ordered")
            && listed.stdout.contains("(ceiling 5,000)")
    );
}

// Asserts FILE_LINE_CAP.every_language_read.
#[test]
fn the_excluded_trees_are_not_scanned() {
    let dir = repo("skip");
    for rel in [
        "legacy-hand-authored-pool/a.rs",
        ".worktrees/b1/f.rs",
        "specs/c.rs",
        "x/__pycache__/d.rs",
        "node_modules/e.rs",
    ] {
        put(&dir, rel, &lines(MAX_LINES + 1));
    }
    put(&dir, "ok.rs", "x = 1\n");
    put(&dir, "note.txt", &lines(MAX_LINES + 1));
    commit(&dir);
    assert_eq!(run(&dir).over, Vec::new());
    assert_eq!(run(&dir).scanned, 1);
}

#[test]
fn a_deleted_file_still_in_the_index_is_not_read() {
    let dir = repo("deleted");
    put(&dir, "gone.rs", "x = 1\n");
    put(&dir, "kept.rs", "x = 1\n");
    commit(&dir);
    std::fs::remove_file(dir.join("gone.rs")).unwrap();
    assert_eq!(run(&dir).scanned, 1);
}

// Asserts FILE_LINE_CAP.over_bar_refused.
#[test]
fn scanning_nothing_fails_loudly_and_a_refusal_prints_the_procedure() {
    let dir = scratch("zero");
    let empty = ask(&[&dir.display().to_string()]);
    assert_eq!(empty.code, 1);
    assert!(empty.stderr.contains("scanned ZERO files"));
    put(&dir, "big.rs", &lines(MAX_LINES + 2));
    let refused = ask(&[&dir.display().to_string()]);
    assert!(
        refused.stderr.contains("1 file(s) past the 1,000-line bar")
            && refused.stderr.contains("(+2)")
            && refused.stderr.contains("big.rs")
            && refused.stderr.contains("docs/process/FILE_LINE_CAP/")
    );
}

// Asserts FILE_LINE_CAP.split_into_directory.
// Asserts FILE_LINE_CAP.split_never_trimmed.
#[test]
fn the_refusal_says_split_to_about_two_thirds_never_trim_and_states_no_duration() {
    assert!(
        GUIDANCE.contains("NEVER TRIM IT TO JUST UNDER THE BAR")
            && GUIDANCE.contains("about 666 lines each")
            && GUIDANCE.contains("re-exporting every name importers used")
    );
    for text in [GUIDANCE, DIR_GUIDANCE] {
        assert!(!text.contains(" minutes") && !text.contains(" seconds"));
    }
}

#[test]
fn the_ceiling_fires_past_the_limit_and_counts_each_file_in_its_own_directory() {
    let dir = scratch("dirs");
    for (name, n) in [
        ("full", 3),
        ("over", 4),
        ("over/deep", 1),
        (".worktrees/b1", 9),
        (".git", 9),
    ] {
        for i in 0..n {
            put(&dir, &format!("{name}/{i}.json"), "{}");
        }
    }
    put(&dir, "top.json", "{}");
    assert_eq!(crowded(&dir, 3), [("over".to_owned(), 4)]);
    let counts = dir_counts(&dir);
    assert_eq!(
        (
            counts["."],
            counts["over/deep"],
            counts.contains_key(".worktrees/b1")
        ),
        (1, 1, false)
    );
}

#[test]
fn a_crowded_directory_fails_the_check() {
    let dir = repo("crowded");
    put(&dir, "a.rs", "x = 1\n");
    // one past the ceiling, placed in git's index by one `update-index` rather than written as 5,001 files: the check counts what git
    // lists, and writing them would take most of the test's time
    let entries = (0..=super::MAX_DIR_FILES).fold(String::new(), |mut all, i| {
        let _ = writeln!(
            all,
            "100644 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\tfull/{i}"
        );
        all
    });
    let mut index = std::process::Command::new("git")
        .arg("-C")
        .arg(&*dir)
        .args(["update-index", "--add", "--index-info"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut index.stdin.take().unwrap(), entries.as_bytes()).unwrap();
    assert!(index.wait().unwrap().success());
    let refused = ask(&[&dir.display().to_string()]);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("1 director(ies) past the 5,000-file ceiling")
            && refused.stderr.contains("(+1)  full/")
    );
    assert_eq!(ask(&["--list", &dir.display().to_string()]).code, 0);
}

// FR-008's one end-to-end test (ask:449-T167-realtree): the real tree's files and directories, read several times over; its time grows
// with the repository.
// Asserts FILE_LINE_CAP.over_bar_refused.
#[test]
fn the_repository_itself_is_under_the_bar_and_a_relative_root_prints_relative_paths() {
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    assert_eq!(run(&real).over, Vec::new());
    assert_eq!(crowded(&real, super::MAX_DIR_FILES), Vec::new());
    assert!(ask(&["--selftest"]).stdout.contains("selftest ok"));
    let listed = ask(&["--list"]);
    assert_eq!(listed.code, 0);
    assert!(listed.stdout.contains("JUSTIFIED") || listed.stdout.contains("every one of"));
    assert_eq!(ask(&[]).code, 0);
}

// Asserts FILE_LINE_CAP.over_bar_refused.
#[test]
fn several_over_the_bar_list_largest_first_and_a_path_is_shown_from_its_root() {
    let dir = repo("order");
    put(&dir, "small.rs", &lines(MAX_LINES + 1));
    put(&dir, "large.rs", &lines(MAX_LINES + 2));
    put(
        &dir,
        "a.rs",
        &format!(
            "# {MARKER} an ordered registry whose row order is the execution contract\n{}",
            lines(MAX_LINES + 1)
        ),
    );
    put(
        &dir,
        "b.rs",
        &format!(
            "# {MARKER} an ordered registry whose row order is the execution contract\n{}",
            lines(MAX_LINES + 2)
        ),
    );
    commit(&dir);
    let root = dir.display().to_string();
    let refused = ask(&[&root]);
    assert!(refused.stderr.find("large.rs").unwrap() < refused.stderr.find("small.rs").unwrap());
    let listed = ask(&["--list", &root]).stdout;
    assert!(listed.find("b.rs").unwrap() < listed.find("a.rs").unwrap());
    assert_eq!(super::shown_path(".", "a.rs"), "a.rs");
    assert_eq!(super::shown_path("/x", "a.rs"), "/x/a.rs");
    for name in ["one", "two"] {
        for i in 0..4 {
            put(&dir, &format!("{name}/{i}.json"), "{}");
        }
    }
    assert_eq!(crowded(&dir, 3).len(), 3);
}

fn git(dir: &Path, args: &[&str]) {
    let done = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(done.status.success(), "{args:?}");
}

// `make builder-checks` asks the bar of the delta's files - an untracked one and an edited one - and never of a file the base already
// held; its last lines name each file, its lines and the fix.
// Asserts FILE_LINE_CAP.over_bar_refused.
// Asserts FILE_LINE_CAP.split_never_trimmed.
#[test]
fn the_delta_form_refuses_a_new_or_edited_file_past_the_bar_and_names_the_file_its_lines_and_the_split(
) {
    let dir = repo("delta");
    put(&dir, "old.rs", &lines(MAX_LINES + 9));
    put(&dir, "edit.rs", &lines(3));
    commit(&dir);
    let root = dir.display().to_string();
    let clear = ask(&["--delta", &root]);
    assert_eq!(
        (clear.code, clear.stdout.as_str()),
        (
            0,
            "check-file-scale: no file of the delta (0 named) is past the 1,000-line bar\n"
        )
    );
    put(&dir, "edit.rs", &lines(MAX_LINES + 18));
    put(&dir, "new.rs", &lines(MAX_LINES + 37));
    put(&dir, "small.rs", &lines(2));
    let refused = ask(&["--delta", &root]);
    assert_eq!((refused.code, refused.stdout.as_str()), (1, ""));
    assert!(
        refused.stderr.contains("2 file(s) past the 1,000-line bar")
            && !refused.stderr.contains("old.rs")
    );
    let fix = " lines (+37 past the bar) - split it into a directory-module of files of about 666 lines (the procedure above), never trim it\n";
    assert!(refused.stderr.ends_with(&format!(
        "check-file-scale: {root}/new.rs is 1037{fix}check-file-scale: {root}/edit.rs is 1018{}",
        fix.replace("+37", "+18")
    )));
    // the whole tree's form ends the same way: a landing's first pass shows a refusal's last line, so that line must name the file (600
    // characters hold it whole)
    let whole = ask(&[&root]).stderr;
    let tail: String = whole.chars().skip(whole.chars().count() - 600).collect();
    assert!(tail.contains("old.rs is 1009 lines (+9 past the bar) - split it"));
}

// The delta's base: the merge base with origin/main where there is one, a hand-in's named base over it; outside a repository
// no file is named.
#[test]
fn the_delta_is_read_from_the_merge_base_or_the_base_a_hand_in_names() {
    let dir = repo("delta-base");
    put(&dir, "a.rs", "x = 1\n");
    commit(&dir);
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&dir, "mine.rs", &lines(MAX_LINES + 1));
    commit(&dir);
    put(&dir, "later.rs", &lines(MAX_LINES + 2));
    commit(&dir);
    let root = dir.display().to_string();
    let refused = ask(&["--delta", &root]).stderr;
    assert!(
        refused.contains("mine.rs is 1001 lines") && refused.contains("later.rs is 1002 lines")
    );
    let named = l7r_gate_core::delta_base::with("HEAD~1", || ask(&["--delta", &root]).stderr);
    assert!(!named.contains("mine.rs") && named.contains("later.rs is 1002 lines"));
    let bare = scratch("delta-bare");
    put(&bare, "big.rs", &lines(MAX_LINES + 1));
    assert_eq!(ask(&["--delta", &bare.display().to_string()]).code, 0);
}

// The bar holds for every source file - a Makefile, a `.mk` and a shell file, a script of any other language, by its extension or by its
// `#!` line alone - and for no document or record.
// Asserts FILE_LINE_CAP.every_language_read.
// Asserts FILE_LINE_CAP.reason_in_file.
#[test]
fn the_bar_reads_the_makefiles_and_the_shell_files_as_it_reads_the_rust() {
    let dir = repo("kinds");
    let long = lines(MAX_LINES + 1);
    for rel in [
        "Makefile",
        "sub/Makefile",
        "rules.mk",
        "scripts/a.sh",
        "a.py",
        "b.js",
        "c.css",
        "d.c",
        "e.ps1",
    ] {
        put(&dir, rel, &long);
    }
    put(
        &dir,
        "scripts/hook",
        &format!("#!/usr/bin/env bash\n{long}"),
    );
    put(&dir, "scripts/plain", &format!("#!/bin/sh\n{long}"));
    put(&dir, "other", &format!("#!/usr/bin/env node\n{long}"));
    put(&dir, "LICENSE", &long);
    put(&dir, "notes.md", &long);
    put(&dir, "specs/old.sh", &long);
    put(&dir, "small.sh", "echo\n");
    commit(&dir);
    let scan = run(&dir);
    let over: Vec<&str> = scan.over.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        over,
        [
            "Makefile",
            "a.py",
            "b.js",
            "c.css",
            "d.c",
            "e.ps1",
            "other",
            "rules.mk",
            "scripts/a.sh",
            "scripts/hook",
            "scripts/plain",
            "sub/Makefile"
        ]
    );
    assert_eq!(scan.scanned, 13);
    put(
        &dir,
        "Makefile",
        &format!("# {MARKER} one ordered table of targets that its readers take whole\n{long}"),
    );
    assert_eq!(run(&dir).justified[0].0, "Makefile");
}

// The words name what the check reads: the count line its kinds, the procedure a shell file's and the Makefile's own split.
// Asserts FILE_LINE_CAP.every_language_read.
// Asserts FILE_LINE_CAP.split_into_directory.
#[test]
fn the_words_name_every_kind_the_bar_reads() {
    let dir = repo("words");
    put(&dir, "a.sh", "echo\n");
    commit(&dir);
    let listed = ask(&["--list", &dir.display().to_string()]).stdout;
    assert!(listed.contains("every one of 1 source files is at or under 1,000 lines"));
    assert!(GUIDANCE.contains("A shell suite") && GUIDANCE.contains("Makefile"));
}
