// What changes comments and documents alone (485 T58; moved here with the rule by 497 T09): each file's change by its kind, and the
// paths of a tree's delta that are more.

use super::{comments_only, more_than};
use crate::ci::fixtures::{commit, git, put, repo};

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
    assert!(!comments_only("x.json", "{}", "{ }"));
}

#[test]
fn a_process_decision_s_own_files_are_read_as_its_md_is() {
    // 490 T67: 490 T02's builder (e9890fab70) changed comment lines, .md and these two, and ran every test of two crates
    // 495 T71: 495 T68's light tree could not hand in its measurements.jsonl
    for name in ["ident.json", "refs.json", "measurements.jsonl"] {
        let path = format!("docs/process/BUILDER_SCHEDULING_POLICY/{name}");
        assert!(comments_only(&path, "{}", "{\"a\": 1}"), "{path}");
        // new, then gone
        assert!(comments_only(&path, "", "{}") && comments_only(&path, "{}", ""));
    }
    for path in [
        "docs/process/ident.json",
        "docs/process/NO_POLLING/calibration.json",
        "docs/process/NO_POLLING/assessments/2026-12-15/run.json",
        "docs/process/NO_POLLING/assessments/ident.json",
        "docs/process//ident.json",
        "docs/settings/X/ident.json",
        "a/docs/process/X/refs.json",
        "docs/process/measurements.jsonl",
        "docs/process/NO_POLLING/assessments/measurements.jsonl",
        "docs/process/NO_POLLING/other.jsonl",
        "docs/settings/X/measurements.jsonl",
        "ident.json",
    ] {
        assert!(!comments_only(path, "{}", "{\"a\": 1}"), "{path}");
    }
}

#[test]
fn the_stop_point_s_own_records_are_read_as_its_md_is() {
    // 497 T73: 495 T55's light tree was turned back on the first three and its feature's plan-review.json
    for path in [
        "docs/generated/claims-index.json",
        "docs/generated/claims-pages.json",
        "docs/records/claims-section-words.jsonl",
        "docs/records/claims-triage-skips.jsonl",
        "docs/process/claims-index.json",
        "docs/process/claims-blocks.json",
        "specs/495-x/plan-review.json",
        "specs/495-x/arbiter.jsonl",
        "specs/495-x/archive/index.json",
        "specs/495-x/archive/plan-review/001-T2.json",
    ] {
        assert!(comments_only(path, "{}", "{\"a\": 1}"), "{path}");
        assert!(comments_only(path, "", "{}"), "{path}");
    }
    // another record, the same name elsewhere, and code in a records directory
    for path in [
        "docs/generated/other.json",
        "docs/records/deferred-reviews.jsonl",
        "docs/settings/claims-deferred.json",
        "a/docs/generated/claims-index.json",
        "specs/plan-review.json",
        "specs/495-x/found.jsonl",
        "specs/495-x/sub/plan-review.json",
        "plan-review.json",
        "specs/495-x/archive/a.py",
    ] {
        assert!(!comments_only(path, "{}", "{\"a\": 1}"), "{path}");
    }
}

#[test]
fn a_saved_measurement_is_read_as_its_md_is() {
    // 490 T90: 490 T81's conversion (90f2e86c04) saved these two beside comments, .md and its json files, and compiled and tested
    let run = "docs/process/BUILDER_TREES_FROM_POOL/measurements/results/2026-12-19T01-00-39Z";
    for path in [
        format!("{run}/commands.txt"),
        format!("{run}/counts.tsv"),
        "docs/process/NO_POLLING/measurements/quiz/2026-12-15T08-51-59Z/run.json".to_owned(),
        "docs/process/NO_POLLING/measurements/a.log".to_owned(),
        "docs/records/measurements/2026-12-01/levers/rows.csv".to_owned(),
        "docs/records/measurements/2026-12-01/loose.txt".to_owned(),
        // the scripts it ran (490 T95: 490 T92's conversion saved these two, and 5 crates' checks ran past 10 minutes)
        format!("{run}/class.py"),
        format!("{run}/probe.sh"),
        "docs/records/measurements/2026-12-01/levers/run.py".to_owned(),
    ] {
        assert!(comments_only(&path, "a", "b"), "{path}");
        // new, then gone
        assert!(comments_only(&path, "", "b") && comments_only(&path, "a", ""));
    }
    // a Rust source or a manifest there is code, and so is the same data or script anywhere else
    for path in [
        "docs/records/other/run.py",
        "docs/process/NO_POLLING/probe.sh",
        "scripts/measurements/probe.sh",
        "docs/records/measurements/2026-12-01/levers/main.rs",
        "docs/records/measurements/2026-12-01/levers/Cargo.toml",
        "docs/records/measurements/2026-12-01/levers/rows",
        "docs/records/other/rows.tsv",
        "docs/process/NO_POLLING/rows.tsv",
        "docs/process/NO_POLLING/assessments/measurements/rows.tsv",
        "docs/process/measurements/rows.tsv",
        "docs/process//measurements/rows.tsv",
        "a/docs/records/measurements/rows.tsv",
        "rust/x/measurements/rows.tsv",
        "rows.tsv",
    ] {
        assert!(!comments_only(path, "a\n", "b\n"), "{path}");
    }
}

#[test]
fn a_prune_of_the_citation_baseline_is_read_as_its_md_is() {
    // 490 T95: 490 T92's conversion cited a setting, and `check process-idents --prune` took its one row out
    let path = "docs/settings/process-citation-baseline.jsonl";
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
    // no other list is read so
    for other in [
        "docs/settings/md-size-baseline.jsonl",
        "a/docs/settings/process-citation-baseline.jsonl",
    ] {
        assert!(!comments_only(other, "a\nb\n", "a\n"), "{other}");
    }
}

// The delta read from git, in the order asked: a comment, a new document and a deleted one are none of it; code and a file that is
// no text are.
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
    let files = ["bin.md", "a.rs", "c.md", "new.md", "b.rs"];
    assert_eq!(more_than(&root, &from, files), ["bin.md", "b.rs"]);
    assert!(more_than(&root, &from, ["a.rs"]).is_empty());
}
