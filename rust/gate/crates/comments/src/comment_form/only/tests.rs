// What changes comments and documents alone: each file's change by its kind, and the paths of a tree's delta that are more.

use super::{comments_only, filed, more_than, recorded, same_code};
use l7r_gate_core::ci::fixtures::{commit, git, put, repo};

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn each_file_s_change_is_read_by_its_kind() {
    assert!(comments_only("a/b.md", "x", "y"));
    assert!(comments_only(
        "a.rs",
        "fn f() {}\n",
        "// why\nfn f() {} // more\n"
    ));
    assert!(comments_only(
        "a.rs",
        "fn f() {}\n",
        "/// doc\n//! inner\nfn f() {}\n"
    ));
    assert!(!comments_only("a.rs", "fn f() {}\n", "fn g() {}\n"));
    // a line opening `//` inside a string is the string's
    assert!(!comments_only(
        "a.rs",
        "let s = \"\n\";\n",
        "let s = \"\n// x\n\";\n"
    ));
    assert!(!comments_only("a.rs", "\"open\n", "\"open\n// x\n"));
    // a shell file, a Makefile and a script by its first line
    assert!(comments_only(
        "s/x.sh",
        "a\n# one\nb\n",
        "a\n# two\n  # three\nb\n"
    ));
    assert!(comments_only("Makefile", "t:\n\tdo\n", "# why\nt:\n\tdo\n"));
    assert!(!comments_only("x.mk", "a\n", "a\nb\n"));
    assert!(comments_only(
        "bin/run",
        "#!/bin/bash\na\n",
        "#!/bin/bash\n# c\na\n"
    ));
    assert!(!comments_only(
        "s/x.sh",
        "#!/bin/sh\na\n",
        "#!/bin/bash\na\n"
    ));
    // a `#` line continuing a command is code
    assert!(!comments_only(
        "s/x.sh",
        "a \\\n  b\n",
        "a \\\n  # b\n  b\n"
    ));
    assert!(!comments_only(
        "bin/x",
        "#!/usr/bin/env perl\n",
        "#!/usr/bin/env perl\n# c\n"
    ));
    // a blank line beside a comment is none either, but it ends a continued command
    assert!(comments_only("s/x.sh", "a\nb\n", "a\n\n# c\nb\n"));
    assert!(!comments_only("s/x.sh", "a \\\nb\n", "a \\\n\nb\n"));
    assert!(!comments_only("x.json", "{}", "{ }"));
}

// ONE RULE FOR EVERY RECORD: a data file under `docs/` or `specs/` is a document wherever it stands there and whatever its name. The
// first group is every kind the conversion trials met as code, one at a time; the second, kinds no trial had met.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_data_file_of_the_documents_is_read_as_a_md_is() {
    for path in [
        "docs/process/BUILDER_SCHEDULING_POLICY/ident.json",
        "docs/process/BUILDER_SCHEDULING_POLICY/refs.json",
        "docs/process/BUILDER_SCHEDULING_POLICY/measurements.jsonl",
        "docs/process/NO_POLLING/measurements/results/2026-12-19T01-00-39Z/commands.txt",
        "docs/process/NO_POLLING/measurements/results/2026-12-19T01-00-39Z/counts.tsv",
        "docs/process/NO_POLLING/measurements/a.log",
        "specs/open/features/451-x/measurements/2026-12-01/levers/rows.csv",
        "docs/generated/claims-index.json",
        "docs/generated/claims-pages.json",
        ".tooling/logs/claims-section-words.jsonl",
        ".tooling/logs/claims-triage-skips.jsonl",
        "docs/process/claims-index.json",
        "docs/process/claims-blocks.json",
        "specs/open/features/495-x/plan-review.json",
        "specs/open/features/495-x/arbiter.jsonl",
        "specs/open/features/495-x/archive/index.json",
        "specs/open/features/495-x/archive/plan-review/001-T2.json",
        "docs/process/coverage.jsonl",
        "docs/process/NO_POLLING/assessments/2026-12-15/run.json",
        ".tooling/logs/guard-messages.tsv",
        ".tooling/logs/deferred-reviews.jsonl",
        "specs/open/features/495-x/notes.txt",
        // a page, and what a command printed or a change saved beside a record
        "docs/generated/make-targets.html",
        "specs/open/features/451-x/measurements/2026-12-01/levers/run.out",
        "specs/open/features/451-x/measurements/2026-12-01/levers/run.err",
        "specs/open/features/495-x/audit/reverted/a.patch",
        "specs/open/features/495-x/audit/reverted/a.diff",
    ] {
        assert!(comments_only(path, "a\n", "b\n"), "{path}");
        // new, then gone
        assert!(comments_only(path, "", "b") && comments_only(path, "a", ""));
    }
    // a setting, the same data anywhere else, and code that stands among the documents
    for path in [
        "rust/gate/crates/claims/claims-deferred.json",
        ".settings/X/ident.json",
        "rust/gate/crates/claims/claims-deferred.json",
        "a/docs/process/X/refs.json",
        "rust/x/measurements/rows.tsv",
        "plan-review.json",
        "rows.tsv",
        "specs/open/features/495-x/archive/a.py",
        ".settings/page.html",
        "map-data/page.html",
        "rust/x/a.patch",
        "specs/open/features/451-x/measurements/2026-12-01/levers/main.rs",
        "specs/open/features/451-x/measurements/2026-12-01/levers/Cargo.toml",
        "specs/open/features/451-x/measurements/2026-12-01/levers/rows",
    ] {
        assert!(!comments_only(path, "a\n", "b\n"), "{path}");
    }
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_script_a_saved_measurement_ran_is_read_as_a_md_is() {
    let run = "docs/process/BUILDER_TREES_FROM_POOL/measurements/results/2026-12-19T01-00-39Z";
    for path in [
        format!("{run}/class.py"),
        format!("{run}/probe.sh"),
        "specs/open/features/451-x/measurements/2026-12-01/levers/run.py".to_owned(),
    ] {
        assert!(comments_only(&path, "a", "b"), "{path}");
    }
    for path in [
        "docs/records/other/run.py",
        "docs/process/NO_POLLING/probe.sh",
        "docs/process/NO_POLLING/assessments/measurements/run.py",
        "docs/process/measurements/run.py",
        "docs/process//measurements/run.py",
        "scripts/measurements/probe.sh",
    ] {
        assert!(!comments_only(path, "a\n", "b\n"), "{path}");
    }
}

// What a conversion's close-out asks of a file it may touch by its comments: a document's change is no comment there.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn the_code_alone_is_compared_where_a_document_is_no_comment() {
    assert!(same_code("a.rs", "fn f() {}\n", "fn f() {} // why\n"));
    assert!(same_code("x.sh", "a\n", "# why\na\n"));
    assert!(!same_code("a.rs", "fn f() {}\n", "fn g() {}\n"));
    for path in [
        "docs/a.md",
        "docs/records/rows.tsv",
        "specs/open/features/451-x/measurements/2026-12-01/x/run.txt",
    ] {
        assert!(!same_code(path, "a\n", "b\n"), "{path}");
    }
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_prune_of_the_citation_baseline_is_read_as_its_md_is() {
    // a conversion that cites a setting: `check process-idents --prune` takes its one row out
    let path = "rust/gate/crates/process_checks/process-citation-baseline.jsonl";
    for before in [
        ".settings/process-citation-baseline.jsonl",
        "docs/settings/process-citation-baseline.jsonl",
    ] {
        assert!(comments_only(before, "a\nb\nc\n", "a\nc\n"));
        assert!(!comments_only(before, "a\n", "a\nb\n"));
    }
    assert!(comments_only(path, "a\nb\nc\n", "a\nc\n"));
    assert!(comments_only(path, "a\nb\nb\n", "b\n"));
    // a row added, changed, moved or doubled, and the file new, gone or emptied, are code
    for (old, new) in [
        ("a\nb\n", "a\nb\nc\n"),
        ("a\nb\n", "a\nB\n"),
        ("a\nb\n", "b\na\n"),
        ("a\nb\n", "a\na\n"),
        ("", "a\n"),
        ("a\n", ""),
    ] {
        assert!(!comments_only(path, old, new), "{old:?} to {new:?}");
    }
    // no other setting is read so
    for other in [
        "rust/gate/crates/checks/md-size-baseline.jsonl",
        "a/rust/gate/crates/process_checks/process-citation-baseline.jsonl",
    ] {
        assert!(!comments_only(other, "a\nb\n", "a\n"), "{other}");
    }
}

// The delta read from git, in the order asked: a comment, a new document and a deleted one are none of it; code and a file that is
// no text are.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn the_paths_that_are_more_than_comments_are_named_in_order() {
    let root = repo("comment-only-delta");
    for (path, text) in [
        ("a.rs", "fn a() {}\n"),
        ("b.rs", "fn b() {}\n"),
        ("c.md", "c\n"),
    ] {
        commit(&root, path, text);
    }
    let from = git(&root, &["rev-parse", "HEAD"]);
    put(&root, "a.rs", "// why\nfn a() {}\n");
    put(&root, "b.rs", "fn other() {}\n");
    std::fs::remove_file(root.join("c.md")).unwrap();
    put(&root, "new.md", "new\n");
    std::fs::write(root.join("bin.md"), [0xff_u8, 0xfe]).unwrap();
    // a path with a space that the commit lacks takes nothing from the next one's text
    let files = ["bin.md", "a new one.md", "a.rs", "c.md", "new.md", "b.rs"];
    assert_eq!(more_than(&root, &from, files), ["bin.md", "b.rs"]);
    assert!(more_than(&root, &from, ["a.rs"]).is_empty());
}

// Catches a table that code opens by its name, a setting or a program taken for an entry of a folder of many, wherever it lies.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn research_data_is_an_entry_of_a_folder_of_many() {
    for path in [
        "research/sources/010-works-cited/10000/1.html",
        "research/archive/00/a.json",
        "research/questions/0001-a.html",
        "map-data/interactive/assets/glossary/1-oban.json",
        "map-data/interactive/assets/glossary/1-oban.json",
    ] {
        assert!(filed(path) && recorded(path), "{path}");
    }
    for path in [
        "research/contents.json",
        "research/archive/gm-copies.json",
        "research/sources/_front.html",
        "research/sources/010-works-cited.html",
        "research/questions/names.json",
        "research/sources/a.py",
        "map-data/interactive/assets/choices.json",
        ".settings/a.json",
        "rust/gate/a.json",
    ] {
        assert!(!filed(path) && !recorded(path), "{path}");
    }
    assert!(recorded("research/source-attempts.jsonl"));
}
