// A made-up project whose bakery is the project worked on and whose tools are the factory. Its names are made up too: this file is renamed with the rest, and must
// still hold after it.

use std::path::Path;

use karo_gate_core::record::repo::git;
use karo_os::tempdir::TempDir;

use super::cli;
use super::names::{Names, Whose};
use crate::sides::DIR;

fn names() -> Names {
    let kept = ["host-bakt-repo", "bakt/oven", "bakt_cakes", "bakt-cakes"].map(str::to_owned);
    let mut out = Names::of("tiller", ["bakt", "oven"], &kept).unwrap();
    out.learn("bakt- bakt_os BAKT_TOKENS .git/bakt-lane /x/oven-b1 bakt-cakes");
    out
}

// Asserts MAP_DECISIONS_MARKED_APART.names_renamed_by_program.
// Would catch a form that stays behind, and one that is not the factory's to rename.
#[test]
fn each_form_of_a_name_is_renamed_in_the_factorys_files() {
    let cases = [
        ("use bakt_os::tempdir;", "use tiller_os::tempdir;"),
        ("\"a\\nbakt_os\"", "\"a\\ntiller_os\""),
        (
            "BAKT_TOKENS=1 BAKT Bakt Oven OVEN_X",
            "TILLER_TOKENS=1 BAKT Tiller Tiller TILLER_X",
        ),
        ("/x/oven/.git/bakt-lane/", "/x/tiller/.git/tiller-lane/"),
        ("-oven--git-bakt-tmp", "-tiller--git-tiller-tmp"),
        (
            "/host-bakt-repo/x bakt/oven/a.py",
            "/host-bakt-repo/x bakt/oven/a.py",
        ),
        (
            "bakt_cakes bakt-cakes-x \\nbakt_cakes",
            "bakt_cakes bakt-cakes-x \\nbakt_cakes",
        ),
        ("bakt_cakes2", "tiller_cakes2"),
        ("no name", "no name"),
    ];
    for (old, new) in cases {
        assert_eq!(names().renamed(old, Whose::Factory).0, new);
    }
}

// Asserts MAP_DECISIONS_MARKED_APART.names_renamed_by_program.
// Would catch the project's own names taken from it, and a use of the factory's that no longer finds it.
#[test]
fn another_projects_file_changes_only_in_the_factorys_names() {
    let cases = [
        (
            "bakt_os bakt-lane BAKT_TOKENS",
            "tiller_os tiller-lane TILLER_TOKENS",
        ),
        (
            "bakt bakt- bakt-notes oven oven-b1 bakt_cakes",
            "bakt bakt- bakt-notes oven oven-b1 bakt_cakes",
        ),
        (
            "[package.metadata.bakt] refs/bakt/done",
            "[package.metadata.tiller] refs/tiller/done",
        ),
    ];
    for (old, new) in cases {
        assert_eq!(names().renamed(old, Whose::Other).0, new);
    }
    let none = Names::of("tiller", ["bakt", "oven"], &[]).unwrap();
    assert_eq!(
        none.renamed("bakt bakt-x", Whose::Factory),
        ("tiller tiller-x".to_owned(), 2)
    );
}

const FILES: &[(&str, &str)] = &[
    (
        ".settings/split/sides.json",
        r#"{"factory": ["tools/", "docs/", "specs/", ".settings/split/"], "map project": ["cakes/", "rust/"]}"#,
    ),
    (".settings/split/by-hand.json", "[]"),
    (
        ".settings/split/renaming.json",
        r#"{"to": "tiller", "tooling": "bakt", "repository": "oven", "kept names": [], "kept files": ["tools/own.rs", ".settings/split/renaming.json"], "records": ["specs/", "/history.md", "/history/", "docs/audits/"], "record fields": {"docs/audits/": "covers: "}}"#,
    ),
    ("tools/bakt-gate.sh", "exec bakt-gate # bakt_cakes\n"),
    ("tools/own.rs", "bakt\n"),
    ("tools/Cargo.lock", "bakt_gate\n"),
    ("tools/plain.sh", "true\n"),
    ("cakes/Cargo.toml", "name = \"bakt_cakes\"\n"),
    (
        "rust/shop/new_till/Cargo.toml",
        "name = \"bakt_shop_new_till\"\nname = \"bakt-shop-new-till\"\nname = \"bakt_shop\"\n",
    ),
    ("cakes/bake.sh", "bakt-gate bakt-notes bakt_cakes\n"),
    (
        "docs/guide.md",
        "Run bakt-gate.\n> Call it bakt, they said.\n",
    ),
    ("docs/a/history.md", "bakt-gate was slow\n"),
    ("docs/a/history/1.md", "bakt-gate was slow\n"),
    ("tools/history/tests.rs", "use bakt_os;\n"),
    ("specs/x.md", "bakt-gate\n"),
    ("specs/page.bakt.md", "bakt-gate\n"),
    ("tools/sizes.jsonl", "specs/page.bakt.md bakt-gate\n"),
    (
        "docs/audits/a.md",
        "covers: script tools/bakt-gate.sh\nbakt-gate was slow\n",
    ),
];

fn tree(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new("split-rename");
    let root = dir.path();
    for (path, text) in files {
        let at = root.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    std::os::unix::fs::symlink("bakt-gate.sh", root.join("tools/gate")).unwrap();
    std::fs::write(root.join("tools/photo"), [0xff, b'b', b'a', b'k', b't']).unwrap();
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(root, &[&who[..], &["commit", "-qm", "all"]].concat());
    dir
}

fn run(words: &[&str], root: &Path) -> (i32, String) {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli(&args, root);
    (r.code, r.stdout + &r.stderr)
}

// Asserts MAP_DECISIONS_MARKED_APART.names_renamed_by_program.
// Would catch a program of the project's that the launcher no longer finds, a record rewritten, the name of a file that stays changed where it is named, a script that no audit entry covers any more, a file left under its old name, a link that leads nowhere, and a run over work not committed.
#[test]
fn a_tree_is_renamed_but_for_its_records_and_quotations() {
    let dir = tree(FILES);
    let (root, into) = (dir.path(), dir.path().display().to_string());
    let done = "9 names renamed in 8 files, and 1 files renamed\n".to_owned();
    assert_eq!(run(&[&into], root), (0, done));
    let text = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    assert_eq!(
        text("tools/tiller-gate.sh"),
        "exec tiller-gate # bakt_cakes\n"
    );
    assert_eq!(text("tools/gate"), text("tools/tiller-gate.sh"));
    assert_eq!(text("tools/own.rs"), "bakt\n");
    assert_eq!(text("tools/Cargo.lock"), "tiller_gate\n");
    assert_eq!(text("cakes/bake.sh"), "tiller-gate bakt-notes bakt_cakes\n");
    assert_eq!(
        text("rust/shop/new_till/Cargo.toml"),
        "name = \"tiller_shop_new_till\"\nname = \"tiller-shop-new-till\"\nname = \"bakt_shop\"\n"
    );
    assert_eq!(
        text("docs/guide.md"),
        "Run tiller-gate.\n> Call it bakt, they said.\n"
    );
    assert_eq!(text("docs/a/history.md"), "bakt-gate was slow\n");
    assert_eq!(text("docs/a/history/1.md"), "bakt-gate was slow\n");
    assert_eq!(text("tools/history/tests.rs"), "use tiller_os;\n");
    assert_eq!(text("specs/x.md"), "bakt-gate\n");
    assert_eq!(text("specs/page.bakt.md"), "bakt-gate\n");
    assert_eq!(
        text("tools/sizes.jsonl"),
        "specs/page.bakt.md tiller-gate\n"
    );
    assert_eq!(
        text("docs/audits/a.md"),
        "covers: script tools/tiller-gate.sh\nbakt-gate was slow\n"
    );
    let (code, why) = run(&[&into], root);
    assert_eq!(code, 1);
    assert!(why.contains("changes not committed"), "{why}");
}

// Asserts MAP_DECISIONS_MARKED_APART.names_renamed_by_program.
// Would catch one file written over another.
#[test]
fn two_files_that_would_be_one_are_refused_before_anything_is_written() {
    let mut files = FILES.to_vec();
    files.push(("tools/tiller-gate.sh", "bakt\n"));
    let dir = tree(&files);
    let why =
        "split-rename: tools/bakt-gate.sh would be tools/tiller-gate.sh, which another file is\n";
    let said = run(&[&dir.path().display().to_string()], dir.path());
    assert_eq!(said, (1, why.to_owned()));
    assert_eq!(git(dir.path(), &["status", "--porcelain"]), "");
}

// Asserts MAP_DECISIONS_MARKED_APART.names_renamed_by_program.
// Would catch a look that changes something, a ref lost, and a folder that stands taken over.
#[test]
fn live_folders_and_refs_are_told_first_and_renamed_when_asked() {
    let dir = tree(FILES);
    let root = dir.path();
    let common = root.join(".git");
    std::fs::create_dir(common.join("bakt-lane")).unwrap();
    git(root, &["update-ref", "refs/bakt/done/1-T1", "HEAD"]);
    let head = git(root, &["rev-parse", "HEAD"]);
    let live = common.display().to_string();
    let rows = "bakt-lane -> tiller-lane\nrefs/bakt/done/1-T1 -> refs/tiller/done/1-T1\n1 files and folders and 1 refs ";
    let told = (0, format!("{rows}to be renamed; WRITE=1 does it\n"));
    assert_eq!(run(&["live", &live], root), told);
    assert!(common.join("bakt-lane").is_dir());
    assert_eq!(
        run(&["live", &live, "write"], root),
        (0, format!("{rows}renamed\n"))
    );
    assert!(common.join("tiller-lane").is_dir());
    let refs = git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/bakt",
            "refs/tiller",
        ],
    );
    assert_eq!(refs, "refs/tiller/done/1-T1\n");
    assert_eq!(git(root, &["rev-parse", "refs/tiller/done/1-T1"]), head);
    std::fs::create_dir(common.join("bakt-lane")).unwrap();
    let taken = "split-rename: bakt-lane would be tiller-lane, which stands already\n".to_owned();
    assert_eq!(run(&["live", &live, "write"], root), (1, taken));
    std::fs::remove_dir(common.join("bakt-lane")).unwrap();
    // a ref whose new name cannot be written: `refs/tiller/done` is a folder of refs
    git(root, &["update-ref", "refs/bakt/done", "HEAD"]);
    assert_eq!(run(&["live", &live, "write"], root).0, 1);
    assert_eq!(git(root, &["rev-parse", "refs/bakt/done"]), head);
    // a folder of a cache holds no refs
    let cache = TempDir::new("split-cache");
    std::fs::write(cache.path().join("bakt-stamp"), "").unwrap();
    let said = run(&["live", &cache.path().display().to_string()], root).1;
    assert!(said.contains("1 files and folders and 0 refs"), "{said}");
    assert_eq!(run(&["live", "/no/such/folder"], root).0, 1);
}

// Asserts MAP_DECISIONS_MARKED_APART.names_renamed_by_program.
#[test]
fn a_bad_call_or_list_is_refused() {
    let dir = tree(FILES);
    let root = dir.path();
    assert_eq!(run(&[], root).0, 2);
    assert_eq!(run(&[""], root).0, 2);
    let at = root.join(DIR).join("renaming.json");
    let cases = [
        ("x", "renaming.json: "),
        ("{}", "no name under `to`"),
        (r#"{"to": "tiller"}"#, "no name under `tooling`"),
        (
            r#"{"to": "a", "tooling": "b", "repository": "c"}"#,
            "no list `kept names`",
        ),
    ];
    for (text, why) in cases {
        std::fs::write(&at, text).unwrap();
        let (code, said) = run(&["live", "/no/such"], root);
        assert_eq!(code, 1);
        assert!(said.contains(why), "{said}");
    }
    std::fs::remove_file(&at).unwrap();
    assert!(run(&["live", "/no/such"], root).1.contains("renaming.json"));
    let none = TempDir::new("split-none");
    assert_eq!(run(&[&none.path().display().to_string()], root).0, 1);
}
