// A comment-only change compiles nothing in a builder's tree (`comments.rs`): the verdict over a scratch repository (each file's
// change is read by the core crate's `comment_form/only.rs`, tested there).

use std::path::Path;

use super::super::comments::{run, verdict};
use super::fakes::{commit, git, held};

// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn the_verdict_reads_the_tree_s_delta() {
    let dir = l7r_os::tempdir::TempDir::new("485-t58-comments");
    let root = dir.path();
    held(root);
    std::fs::create_dir_all(root.join("c/src")).unwrap();
    std::fs::write(root.join("c/src/lib.rs"), "fn f() {}\n").unwrap();
    std::fs::write(root.join("x.sh"), "a\n").unwrap();
    commit(root, "base");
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

    // the files of a process decision's directory, its ident.json and refs.json among them, count as comments
    let ident = root.join("docs/process/BUILDER_SCHEDULING_POLICY");
    std::fs::create_dir_all(&ident).unwrap();
    for name in ["ident.json", "refs.json", "why.md"] {
        std::fs::write(ident.join(name), "{}\n").unwrap();
    }
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments", "{why}");
    assert!(why.contains("the 6 changed file(s)"), "{why}");
    // and a measurement run saved under it, its scripts too; a Rust source there is code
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
    // a record no list names is a document by its place; a setting is code
    std::fs::write(root.join("docs/process/new-record.json"), "{}\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments", "{why}");
    std::fs::remove_file(root.join("docs/process/new-record.json")).unwrap();
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(".settings/knobs.json"), "{}\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "code");
    assert!(why.contains("1 of 11 changed file(s)"), "{why}");
    for dir in ["docs", ".settings"] {
        std::fs::remove_dir_all(root.join(dir)).unwrap();
    }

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

// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn a_held_tree_s_delta_is_read_from_its_own_start() {
    // a tree taken on staging's tip stands past develop, and the commits between, other tasks', are none of its own
    let dir = l7r_os::tempdir::TempDir::new("485-t69-comments");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    held(&root);
    std::fs::write(root.join("lib.rs"), "fn f() {}\n").unwrap();
    commit(&root, "develop");
    git(&root, &["branch", "develop"]);
    // another task's staged work, already on the tree's start
    std::fs::write(root.join("other.rs"), "fn g() {}\n").unwrap();
    commit(&root, "staged");
    let head = git(&root, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("lib.rs"), "// why\nfn f() {}\n").unwrap();
    let args = ["--base".to_owned(), "develop".to_owned()];
    // no start recorded: develop's merge base, the other task's file read as code
    assert_eq!(run(&root, &args).stdout, "code\n");
    let pool = serde_json::json!({"trees": [{"tree": root, "tasks": ["T69"], "start": "staging", "base": head}]});
    let file = root.join(".git").join(l7r_text::builder_pool::FILE);
    std::fs::write(file, pool.to_string()).unwrap();
    let reply = run(&root, &args);
    assert_eq!(reply.stdout, "comments\n", "{}", reply.stderr);
    assert!(
        reply.stderr.contains("the 1 changed file(s)"),
        "{}",
        reply.stderr
    );
}

// Catches a light tree's deletion sent to a crate's tests, which are refused there, and one a Rust builder's tree would leave untested.
// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn a_deletion_compiles_nothing_in_a_light_tree_alone() {
    let dir = l7r_os::tempdir::TempDir::new("s1513-deletion");
    for (name, line) in [("light1", "comments"), ("b1", "code")] {
        let root = dir.path().join(name);
        std::fs::create_dir_all(&root).unwrap();
        held(&root);
        std::fs::write(root.join("a.rs"), "fn f() {}\n").unwrap();
        std::fs::write(root.join("b.rs"), "fn g() {}\n").unwrap();
        commit(&root, "base");
        git(&root, &["branch", "base"]);
        std::fs::remove_file(root.join("a.rs")).unwrap();
        let (got, why) = verdict(&root, "base");
        assert_eq!(got, line, "{why}");
        assert_eq!(why.contains("`Deletion safe: "), name == "light1", "{why}");
        std::fs::write(root.join("b.rs"), "fn h() {}\n").unwrap();
        assert_eq!(verdict(&root, "base").0, "code");
    }
}

// Catches a move of research data, its bytes unchanged (S1627, 2026-12-25), or a page of the record rewritten (S154, 2026-12-25), read as
// code in a light tree, and the reason asked for a file gone beside it counting that page.
// Asserts CHECK_RUN_AT_LATEST_STAGE.comments_compile_nothing.
#[test]
fn the_research_record_moved_or_written_compiles_nothing_in_a_light_tree() {
    let dir = l7r_os::tempdir::TempDir::new("s1809-move");
    let root = dir.path().join("light1");
    let works = root.join("research/sources/010-works-cited");
    std::fs::create_dir_all(works.join("a")).unwrap();
    held(&root);
    std::fs::write(works.join("1.html"), "<p>1</p>\n").unwrap();
    commit(&root, "base");
    git(&root, &["branch", "base"]);
    std::fs::rename(works.join("1.html"), works.join("a/1.html")).unwrap();
    let (got, why) = verdict(&root, "base");
    assert_eq!(got, "comments", "{why}");
    assert!(
        why.contains("0 file(s) of the research record are written and 1 moved"),
        "{why}"
    );
    std::fs::write(works.join("a/1.html"), "<p>2</p>\n").unwrap();
    let (got, why) = verdict(&root, "base");
    assert_eq!(got, "comments", "{why}");
    assert!(why.contains("1 file(s) are gone or only lose"), "{why}");
    std::fs::write(works.join("1.html"), "<p>3</p>\n").unwrap();
    let (got, why) = verdict(&root, "base");
    assert_eq!(got, "comments", "{why}");
    assert!(
        why.contains("2 file(s) of the research record are written and 0 moved"),
        "{why}"
    );
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    assert_eq!(verdict(&root, "base").0, "code");
}
