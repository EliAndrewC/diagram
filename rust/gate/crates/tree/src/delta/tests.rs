// The delta's rules on fixture repositories; its answers against the Python over recorded commits are `m:t063-slice2`.

use std::path::Path;
use std::process::Command;

use super::{cat_blobs, cli, compute, engine_key, engine_key_worktree, is_engine, worktree_key};

fn git(dir: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(done.status.success(), "{args:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

// A repository with one engine module and a branch `base` at its first commit.
fn repo(tag: &str) -> l7r_shared::tempdir::TempDir {
    let dir = l7r_shared::tempdir::TempDir::new(&format!("gate-delta-{tag}"));
    // the repository `git init -b main` and the two settings make, written as git writes them, and `base` below as `git branch` writes
    // it: four processes saved a test (feature 449 T167, each test under FR-008's tenth of a second)
    put(&dir, ".git/HEAD", "ref: refs/heads/main\n");
    // `maintenance.auto` off: each commit started `git maintenance run --auto`, a process more (feature 449 T167)
    put(&dir, ".git/config", "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n[user]\n\temail = t@t\n\tname = t\n[commit]\n\tgpgsign = false\n[maintenance]\n\tauto = false\n");
    for sub in ["objects", "refs/heads", "refs/tags"] {
        std::fs::create_dir_all(dir.join(".git").join(sub)).unwrap();
    }
    put(&dir, "rust/phases/m.rs", "fn f() -> u8 {\n    1\n}\n");
    put(&dir, "docs/a.md", "a\n");
    commit(&dir);
    let head = std::fs::read_to_string(dir.join(".git/refs/heads/main")).unwrap();
    put(&dir, ".git/refs/heads/base", &head);
    dir
}

fn delta(dir: &Path) -> serde_json::Value {
    serde_json::from_str(&compute(dir, "base").unwrap()).unwrap()
}

#[test]
fn every_path_kind_is_pinned() {
    for path in [
        "pool/hamlets/i/i.spec.json",
        "pool/hamlets/i/i.json",
        // a hand-drawn sheet the pool sweep judges, and a generated sheet's program (449 T218: an edit to either landed DIRECT,
        // judged by no sweep, while only the generators and .json counted)
        "pool/magistracies/ubame-magistracy/ubame-magistracy.svg",
        "pool/country-shrines/hoshigaoka-shrine/hoshigaoka-shrine.compound.json",
        // a pool sheet's notes, which the pool sweep reads - a hand sheet's typed counts and map declaration, a hamlet's census
        // block (449 T223: a notes-only edit landed DIRECT, judged by no sweep)
        "pool/magistracies/ubame-magistracy/ubame-magistracy.notes.md",
        "pool/hamlets/i/i.notes.md",
        "legacy-hand-authored-pool/villages/x/x.json",
        "rust/phases/src/field.rs",
        "rust/phases/Cargo.toml",
        "rust/phases/Cargo.lock",
        // the building types' declaration, which the Mode A engine draws every compound from and the pool walk classifies every sheet's
        // tier by (449 T231: an edit to it landed DIRECT, judged by no `make done` and no sweep, its drawings left not current)
        "l7r/diagram/buildings/types.json",
    ] {
        assert!(is_engine(path), "{path}");
    }
    for path in [
        // no `.py` is engine (477 T697): none is tracked under `l7r/` since feature 444 T39 deleted the Python engine
        "l7r/diagram/pipeline/gencache.py",
        "l7r/diagram/ci/dispatch.py",
        "tests/pipeline/t.py",
        // the frozen exhibits' notes: no sweep reads them, their reason - documentation (the GM 2026-08-25) - still holds
        "legacy-hand-authored-pool/hamlets/honda/honda.notes.md",
        "pool/hamlets/i/i.md",
        "pool/hamlets/i/i.py",
        // no map is drawn by a generator since feature 449 T221
        "pool/hamlets/i/i.gen.py",
        "Makefile",
        "pyproject.toml",
        "scripts/gates/a.py",
        "l7r/diagram/interactive/assets/page.js",
        // what only the PAGE reads - its modal texts, its assets, the knobs - is the page's, not the route's (feature 188, the GM
        // 2026-09-05: "there's no actual reason to rerun all the tests for style sheet changes")
        "l7r/diagram/interactive/assets/modals/sheet/torii.md",
        "l7r/diagram/interactive/assets/glossary.json",
        "l7r/diagram/knobs.json",
        "l7r/diagram/buildings/types.json.bak",
        "docs/a.md",
        "rust/phases/README.md",
    ] {
        assert!(!is_engine(path), "{path}");
    }
}

#[test]
fn the_delta_is_our_commits_and_what_they_changed_in_what_runs() {
    let dir = repo("delta");
    assert_eq!(delta(&dir)["files"], serde_json::json!([]));
    put(&dir, "docs/a.md", "b\n");
    commit(&dir);
    assert_eq!(delta(&dir)["engine"], serde_json::json!([]));
    // a non-Rust engine file's id is its blob id (feature 449 T247), so any edit of its bytes is engine
    put(&dir, "l7r/diagram/buildings/types.json", "{}\n");
    commit(&dir);
    put(&dir, "l7r/diagram/buildings/types.json", "{\"a\": 1}\n");
    commit(&dir);
    let wording = delta(&dir);
    let files = serde_json::json!(["docs/a.md", "l7r/diagram/buildings/types.json"]);
    assert_eq!(wording["files"], files);
    let engine = serde_json::json!(["l7r/diagram/buildings/types.json"]);
    assert_eq!(wording["engine"], engine);
}

// The second half of the delta's test, on a repository of its own (feature 449 T167: the two halves read nothing of each other's, and
// together they took over FR-008's tenth of a second).
#[test]
fn the_delta_names_each_engine_path_that_changed_and_its_base() {
    let dir = repo("delta-engine");
    put(&dir, "rust/phases/m.rs", "fn f() -> u8 {\n    2\n}\n");
    put(&dir, "l7r/diagram/buildings/types.json", "{}\n");
    put(&dir, "pool/a.json", "{}\n");
    commit(&dir);
    let engine = serde_json::json!([
        "l7r/diagram/buildings/types.json",
        "pool/a.json",
        "rust/phases/m.rs"
    ]);
    assert_eq!(delta(&dir)["engine"], engine);
    assert_eq!(delta(&dir)["base"], git(&dir, &["rev-parse", "base"]));
}

#[test]
fn the_key_moves_with_what_runs_and_the_worktree_key_equals_the_tree_key() {
    let dir = repo("key");
    let head = engine_key(&dir, "HEAD").unwrap();
    assert_eq!(engine_key_worktree(&dir).unwrap(), head);
    put(&dir, "docs/a.md", "b\n");
    commit(&dir);
    assert_eq!(engine_key(&dir, "HEAD").unwrap(), head,);
}

// The second part of the key's test, on a repository of its own (feature 449 T167: it reads nothing the first part wrote).
#[test]
fn a_comment_alone_keeps_the_worktree_key() {
    let dir = repo("key-comment");
    let head = engine_key(&dir, "HEAD").unwrap();
    put(
        &dir,
        "rust/phases/m.rs",
        "/// a comment\nfn f() -> u8 {\n    1 // and one more\n}\n",
    );
    assert_eq!(engine_key_worktree(&dir).unwrap(), head);
    // a non-Rust engine file is its bytes since feature 449 T247, so any edit of it moves the key
    put(&dir, "l7r/diagram/buildings/types.json", "{}\n");
    let with_json = engine_key_worktree(&dir).unwrap();
    put(&dir, "l7r/diagram/buildings/types.json", "{\"a\": 1}\n");
    assert_ne!(engine_key_worktree(&dir).unwrap(), with_json);
}

// The last part of the key's test, on a repository of its own (feature 449 T167, as above).
#[test]
fn an_untracked_engine_file_moves_the_key_and_its_commit_keeps_it() {
    let dir = repo("key-moved");
    let head = engine_key(&dir, "HEAD").unwrap();
    put(&dir, "rust/phases/a.rs", "fn f() {} // c\n");
    put(&dir, "pool/a.json", "{}\n");
    let moved = engine_key_worktree(&dir).unwrap();
    assert_ne!(moved, head, "an untracked engine file counts");
    commit(&dir);
    assert_eq!(engine_key(&dir, "HEAD").unwrap(), moved);
    assert_eq!(engine_key_worktree(&dir).unwrap(), moved,);
    assert_eq!(engine_key(&dir, "HEAD").unwrap(), moved);
    assert!(engine_key(&dir, "no-such-tree").is_err());
}

// A tool's own key (feature 449 T224, the work-budget review's kept counts): it moves with a file under its paths, never with one
// outside them.
#[test]
fn a_key_over_some_paths_moves_with_them_alone() {
    let dir = repo("key-some");
    let key = |d: &Path| {
        worktree_key(d, &["rust/phases/", "pool/"], &|p| {
            Path::new(p).extension().is_none_or(|e| e != "md")
        })
        .unwrap()
    };
    let before = key(&dir);
    put(&dir, "rust/mode_a/b.rs", "fn g() {}\n");
    put(&dir, "pool/t/a.notes.md", "kept out\n");
    assert_eq!(key(&dir), before);
    put(&dir, "pool/t/a.json", "{}\n");
    assert_ne!(key(&dir), before);
}

#[test]
fn a_tree_with_no_engine_keys_on_nothing() {
    let dir = l7r_shared::tempdir::TempDir::new("gate-delta-empty");
    git(&dir, &["init", "-q"]);
    assert_eq!(
        engine_key_worktree(&dir).unwrap(),
        l7r_shared::sha256::hex(b"")
    );
}

#[test]
fn a_blob_git_cannot_find_is_none_and_others_are_whole() {
    let dir = repo("blobs");
    let names = [
        "HEAD:docs/a.md".to_owned(),
        "HEAD:no-such".to_owned(),
        "HEAD:docs/a.md".to_owned(),
    ];
    assert_eq!(
        cat_blobs(&dir, &names).unwrap(),
        [Some(b"a\n".to_vec()), None, Some(b"a\n".to_vec())]
    );
    assert_eq!(cat_blobs(&dir, &[]).unwrap(), Vec::<Option<Vec<u8>>>::new());
    assert!(super::git_fed(&dir, &["no-such-verb"], String::new()).is_err());
}

#[test]
fn the_command_line_answers_and_refuses() {
    let dir = repo("cli");
    let ask = |args: &[&str]| {
        cli(
            &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            &dir,
            &mut "pool/a.json
docs/b.md
"
            .as_bytes(),
        )
    };
    assert_eq!(ask(&["key"]).stdout.trim().len(), 64);
    assert_eq!(
        ask(&["key", "worktree"]).stdout,
        ask(&["key", "HEAD"]).stdout
    );
    assert_eq!(ask(&["compute", "base"]).code, 0);
    assert_eq!(ask(&["engine-paths"]).stdout, "pool/a.json\n");
    assert_eq!(ask(&["nonsense"]).code, 2);
    let bad = ask(&["compute", "no-such-ref"]);
    assert_eq!(bad.code, 1);
    assert!(bad.stderr.contains("l7r-gate delta: git merge-base"));
}

#[test]
fn the_route_and_its_reason() {
    use super::Delta;
    let files: Vec<String> = (0..6).map(|n| format!("l7r/{n}.py")).collect();
    let d = Delta {
        base: String::new(),
        files: files.clone(),
        engine: files,
    };
    assert_eq!(d.route(), "GATED");
    assert!(
        d.reason()
            .starts_with("6 engine path(s) in our delta: l7r/0.py, ")
            && d.reason().ends_with("(+2 more)")
    );
    assert_eq!(Delta::default().route(), "DIRECT");
    assert!(Delta::default().reason().contains("nothing to push"));
    let docs = Delta {
        files: vec!["a.md".to_owned()],
        ..Delta::default()
    };
    assert!(docs.reason().contains("none of them diagram engine code"));
}

#[test]
fn a_short_engine_list_names_every_path_and_no_more() {
    let d = super::Delta {
        base: "b".to_owned(),
        files: vec!["l7r/a.py".to_owned()],
        engine: vec!["l7r/a.py".to_owned()],
    };
    assert_eq!(d.reason(), "1 engine path(s) in our delta: l7r/a.py");
}
