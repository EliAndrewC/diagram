// A comment-only change compiles nothing in a builder's tree (`comments.rs`): the verdict over a scratch repository (each file's
// change is read by the core crate's `comment_form/only.rs`, tested there).

use std::path::Path;
use std::process::Command;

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
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    std::fs::write(root.join("docs/settings/knobs.json"), "{}\n").unwrap();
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
    // a tree taken on staging's tip stands past develop, and the commits between, other tasks', are none of its own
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
    let pool = serde_json::json!({"trees": [{"tree": root, "tasks": ["T69"], "start": "staging", "base": head.trim()}]});
    let file = root.join(".git").join(l7r_base::builder_pool::FILE);
    std::fs::write(file, pool.to_string()).unwrap();
    let reply = run(&root, &args);
    assert_eq!(reply.stdout, "comments\n", "{}", reply.stderr);
    assert!(
        reply.stderr.contains("the 1 changed file(s)"),
        "{}",
        reply.stderr
    );
}
