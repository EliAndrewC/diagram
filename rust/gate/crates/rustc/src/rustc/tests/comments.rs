// A comment-only change compiles nothing in a builder's tree (485 T58, `comments.rs`): each file's change and the
// verdict over a scratch repository.

use std::path::Path;
use std::process::Command;

use l7r_gate_core::comment_form::only::comments_only;

use super::super::comments::{run, verdict};

fn git(root: &Path, words: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(words)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {words:?}");
}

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

#[test]
fn the_verdict_reads_the_tree_s_delta() {
    let dir = l7r_base::tempdir::TempDir::new("485-t58-comments");
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join("c/src")).unwrap();
    std::fs::write(root.join("c/src/lib.rs"), "fn f() {}\n").unwrap();
    std::fs::write(root.join("x.sh"), "a\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
    git(root, &["branch", "base"]);

    let (line, why) = verdict(root, "nowhere");
    assert_eq!(line, "code");
    assert!(why.contains("no merge base"), "{why}");

    // nothing changed, then a doc comment, an untracked .md and a shell comment
    assert_eq!(verdict(root, "base").0, "comments");
    std::fs::write(root.join("c/src/lib.rs"), "/// why\nfn f() {}\n").unwrap();
    std::fs::write(root.join("notes.md"), "words\n").unwrap();
    std::fs::write(root.join("x.sh"), "# c\na\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments");
    assert!(why.contains("the 3 changed file(s)"), "{why}");

    // a conversion's shape (490 T02's e9890fab70): the decision's ident.json and refs.json beside them (490 T67)
    let ident = root.join("docs/process/BUILDER_SCHEDULING_POLICY");
    std::fs::create_dir_all(&ident).unwrap();
    for name in ["ident.json", "refs.json", "why.md"] {
        std::fs::write(ident.join(name), "{}\n").unwrap();
    }
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments", "{why}");
    assert!(why.contains("the 6 changed file(s)"), "{why}");
    // and the run it saves (490 T81's 90f2e86c04; 490 T90), its scripts too (490 T95), a Rust source beside it code
    let saved = ident.join("measurements/results/2026-12-19T01-00-39Z");
    std::fs::create_dir_all(&saved).unwrap();
    for name in ["commands.txt", "counts.tsv", "class.py", "probe.sh"] {
        std::fs::write(saved.join(name), "1\n").unwrap();
    }
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments", "{why}");
    assert!(why.contains("the 10 changed file(s)"), "{why}");
    std::fs::write(saved.join("count.rs"), "fn f() {}\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "code");
    assert!(why.contains("1 of 11 changed file(s)"), "{why}");
    std::fs::remove_file(saved.join("count.rs")).unwrap();
    // the stop point's records beside them (497 T73), another .json code
    for name in [
        "docs/generated/claims-index.json",
        "specs/9001-x/plan-review.json",
    ] {
        std::fs::create_dir_all(root.join(name).parent().unwrap()).unwrap();
        std::fs::write(root.join(name), "{}\n").unwrap();
    }
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments", "{why}");
    assert!(why.contains("the 12 changed file(s)"), "{why}");
    std::fs::remove_dir_all(root.join("specs")).unwrap();
    std::fs::remove_dir_all(root.join("docs/generated")).unwrap();
    std::fs::write(root.join("docs/process/other.json"), "{}\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "code");
    assert!(why.contains("1 of 11 changed file(s)"), "{why}");
    std::fs::remove_dir_all(root.join("docs")).unwrap();

    // code, past three files shortened; a file not text is code
    for (i, name) in ["a.rs", "b.rs", "d.rs"].iter().enumerate() {
        std::fs::write(root.join(name), format!("fn x{i}() {{}}\n")).unwrap();
    }
    std::fs::write(root.join("bin.dat"), [0xff_u8, 0xfe]).unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "code");
    assert!(why.contains("4 of 7") && why.contains(" ...)"), "{why}");

    let reply = run(root, &["--base".to_owned(), "base".to_owned()]);
    assert_eq!((reply.code, reply.stdout.as_str()), (0, "code\n"));
}

#[test]
fn the_verb_names_its_base() {
    for words in [&[][..], &["--base"], &["--base", " "], &["--rev", "x"]] {
        let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let reply = run(Path::new("."), &args);
        assert_eq!(reply.code, 2, "{words:?}");
        assert!(reply.stderr.starts_with("usage: l7r-gate rust comments"));
    }
    let reply = crate::rustc::cli(&["comments".to_owned()]);
    assert_eq!(reply.code, 2);
}

#[test]
fn a_held_tree_s_delta_is_read_from_its_own_start() {
    // 485 T69: b1 on 2026-12-15 stood 15 commits past develop on staging's tip, and those commits' code was read as its own
    let dir = l7r_base::tempdir::TempDir::new("485-t69-comments");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("lib.rs"), "fn f() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "develop"]);
    git(&root, &["branch", "develop"]);
    // another task's staged work, already on the tree's start
    std::fs::write(root.join("other.rs"), "fn g() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "staged"]);
    let head = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap()
        .stdout;
    let head = String::from_utf8(head).unwrap();
    std::fs::write(root.join("lib.rs"), "// why\nfn f() {}\n").unwrap();
    let args = ["--base".to_owned(), "develop".to_owned()];
    // no start recorded: develop's merge base, the other task's file read as code
    assert_eq!(run(&root, &args).stdout, "code\n");
    let pool = serde_json::json!({"trees": [{"tree": root, "feature": "9001", "tasks": ["T69", "489:T71"], "start": "staging", "base": head.trim()}]});
    let file = root.join(".git").join(l7r_base::builder_pool::FILE);
    std::fs::write(file, pool.to_string()).unwrap();
    let one = |said: &str| {
        let reply = run(&root, &args);
        assert_eq!(reply.stdout, said, "{}", reply.stderr);
        assert!(reply.stderr.contains("1 changed file(s)"));
    };
    one("comments\n");
    // 497 T85: staging gained more code and a stopped hand-in moved the tree onto it, the recorded start as it was (495 T77)
    git(&root, &["stash", "-q"]);
    std::fs::write(root.join("later.rs"), "fn h() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "staged later"]);
    git(&root, &["stash", "pop", "-q"]);
    assert_eq!(run(&root, &args).stdout, "code\n");
    // another task's stop is not this tree's; its own is, whichever of its tasks the ref names
    git(&root, &["update-ref", "refs/l7r/hand-in/9001-T70", "HEAD"]);
    assert_eq!(run(&root, &args).stdout, "code\n");
    git(&root, &["update-ref", "refs/l7r/hand-in/489-T71", "HEAD"]);
    one("comments\n");
    // its own code is still code there
    std::fs::write(root.join("lib.rs"), "fn k() {}\n").unwrap();
    one("code\n");
}
