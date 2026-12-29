// The delta's rules on fixture repositories.

use std::path::Path;

use super::{
    cat_blobs, cli, compute, engine_key, engine_key_worktree, is_engine, prefixes, worktree_key,
};

fn git(dir: &Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out.trim().to_owned()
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
fn repo(tag: &str) -> karo_os::tempdir::TempDir {
    let dir = karo_os::tempdir::TempDir::new(&format!("gate-delta-{tag}"));
    git(&dir, &["init", "-q", "-b", "main"]);
    put(&dir, "rust/phases/m.rs", "fn f() -> u8 {\n    1\n}\n");
    put(&dir, "docs/a.md", "a\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    dir
}

fn delta(dir: &Path) -> serde_json::Value {
    serde_json::from_str(&compute(dir, "base").unwrap()).unwrap()
}

#[test]
fn every_path_kind_is_pinned() {
    karo_project::testkit::shop();
    // Asserts PAID_CI_RUN_CONDITIONS.engine_listed.
    for path in [
        "pool/hamlets/i/i.spec.json",
        "pool/hamlets/i/i.json",
        // a hand-drawn sheet, which the pool sweep judges, and a generated sheet's program
        "pool/magistracies/ubame-magistracy/ubame-magistracy.svg",
        "pool/country-shrines/hoshigaoka-shrine/hoshigaoka-shrine.compound.json",
        // a pool sheet's notes, which the pool sweep reads: a hand sheet's typed counts and map declaration, a hamlet's census block
        "pool/magistracies/ubame-magistracy/ubame-magistracy.notes.md",
        "pool/hamlets/i/i.notes.md",
        "pool/legacy/villages/x/x.json",
        "rust/phases/src/field.rs",
        "rust/phases/Cargo.toml",
        "rust/phases/Cargo.lock",
        // the building types' declaration, which the building-map engine draws every compound from and the pool walk tells every
        // sheet's tier by
        "ledgers/buildings/types.json",
    ] {
        assert!(is_engine(path), "{path}");
    }
    for path in [
        // no `.py` is engine
        "ledgers/pipeline/gencache.py",
        "ledgers/ci/dispatch.py",
        "tests/pipeline/t.py",
        // the frozen maps' notes are documentation: no sweep reads them
        "pool/legacy/hamlets/honda/honda.notes.md",
        "pool/legacy/hamlets/honda/honda.svg",
        "pool/hamlets/i/i.md",
        "pool/hamlets/i/i.py",
        // no map is drawn by a program of its own
        "pool/hamlets/i/i.gen.py",
        "Makefile",
        "pyproject.toml",
        "scripts/gates/a.py",
        "ledgers/interactive/assets/page.js",
        // what only the page reads - its modal texts, its assets, the choices table - owes no gate: a change of style is no reason to run
        // every test again
        "ledgers/interactive/assets/texts/torii.md",
        "ledgers/interactive/assets/words.json",
        "ledgers/interactive/assets/choices.json",
        "ledgers/buildings/types.json.bak",
        "docs/a.md",
        "rust/phases/README.md",
    ] {
        assert!(!is_engine(path), "{path}");
    }
}

#[test]
fn the_delta_is_our_commits_and_what_they_changed_in_what_runs() {
    karo_project::testkit::shop();
    // Asserts PAID_CI_RUN_CONDITIONS.engine_listed.
    let dir = repo("delta");
    assert_eq!(delta(&dir)["files"], serde_json::json!([]));
    put(&dir, "docs/a.md", "b\n");
    commit(&dir);
    assert_eq!(delta(&dir)["engine"], serde_json::json!([]));
    // an engine file that is not Rust: any edit of its bytes counts
    put(&dir, "ledgers/buildings/types.json", "{}\n");
    commit(&dir);
    put(&dir, "ledgers/buildings/types.json", "{\"a\": 1}\n");
    commit(&dir);
    let wording = delta(&dir);
    let files = serde_json::json!(["docs/a.md", "ledgers/buildings/types.json"]);
    assert_eq!(wording["files"], files);
    let engine = serde_json::json!(["ledgers/buildings/types.json"]);
    assert_eq!(wording["engine"], engine);
}

// The second half of the delta's test, on a repository of its own: neither half reads what the other wrote, and together they take
// longer than the tenth of a second a test may take.
#[test]
fn the_delta_names_each_engine_path_that_changed_and_its_base() {
    karo_project::testkit::shop();
    // Asserts PAID_CI_RUN_CONDITIONS.engine_listed.
    let dir = repo("delta-engine");
    put(&dir, "rust/phases/m.rs", "fn f() -> u8 {\n    2\n}\n");
    put(&dir, "ledgers/buildings/types.json", "{}\n");
    put(&dir, "pool/a.json", "{}\n");
    commit(&dir);
    let engine = serde_json::json!([
        "ledgers/buildings/types.json",
        "pool/a.json",
        "rust/phases/m.rs"
    ]);
    assert_eq!(delta(&dir)["engine"], engine);
    assert_eq!(delta(&dir)["base"], git(&dir, &["rev-parse", "base"]));
}

#[test]
fn the_key_moves_with_what_runs_and_the_worktree_key_equals_the_tree_key() {
    karo_project::testkit::shop();
    let dir = repo("key");
    let head = engine_key(&dir, "HEAD").unwrap();
    assert_eq!(engine_key_worktree(&dir).unwrap(), head);
    put(&dir, "docs/a.md", "b\n");
    commit(&dir);
    assert_eq!(engine_key(&dir, "HEAD").unwrap(), head,);
}

// Catches a project with no data folder whose key asks git for `/`, which it refuses.
#[test]
fn a_project_with_no_data_folder_is_keyed_by_its_other_directories() {
    let dirs = [("rust/", &[".rs"][..]), ("/", &[]), ("a/", &[])];
    assert_eq!(prefixes(&dirs), ["a/", "rust/"]);
}

// The second part of the key's test, on a repository of its own, since it reads nothing that the first part wrote.
#[test]
fn a_comment_alone_keeps_the_worktree_key() {
    karo_project::testkit::shop();
    let dir = repo("key-comment");
    let head = engine_key(&dir, "HEAD").unwrap();
    put(
        &dir,
        "rust/phases/m.rs",
        "/// a comment\nfn f() -> u8 {\n    1 // and one more\n}\n",
    );
    assert_eq!(engine_key_worktree(&dir).unwrap(), head);
    // an engine file that is not Rust is keyed by its bytes, so any edit of it moves the key
    put(&dir, "ledgers/buildings/types.json", "{}\n");
    let with_json = engine_key_worktree(&dir).unwrap();
    put(&dir, "ledgers/buildings/types.json", "{\"a\": 1}\n");
    assert_ne!(engine_key_worktree(&dir).unwrap(), with_json);
}

// The last part of the key's test, likewise on a repository of its own.
#[test]
fn an_untracked_engine_file_moves_the_key_and_its_commit_keeps_it() {
    karo_project::testkit::shop();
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

// A tool's own key moves with a file under its paths that it keeps, never with any other.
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
    put(&dir, "rust/building_maps/b.rs", "fn g() {}\n");
    put(&dir, "pool/t/a.notes.md", "kept out\n");
    assert_eq!(key(&dir), before);
    put(&dir, "pool/t/a.json", "{}\n");
    assert_ne!(key(&dir), before);
}

#[test]
fn a_tree_with_no_engine_keys_on_nothing() {
    let dir = karo_os::tempdir::TempDir::new("gate-delta-empty");
    git(&dir, &["init", "-q"]);
    assert_eq!(
        engine_key_worktree(&dir).unwrap(),
        karo_base::sha256::hex(b"")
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
    karo_project::testkit::shop();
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
    assert!(bad.stderr.contains("karo-gate delta: git merge-base"));
}

#[test]
fn the_route_and_its_reason() {
    // Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
    use super::Delta;
    let files: Vec<String> = (0..6).map(|n| format!("karo/{n}.py")).collect();
    let d = Delta {
        base: String::new(),
        files: files.clone(),
        engine: files,
    };
    assert_eq!(d.route(), "GATED");
    assert!(
        d.reason()
            .starts_with("6 engine path(s) in our delta: karo/0.py, ")
            && d.reason().ends_with("(+2 more)")
    );
    assert_eq!(Delta::default().route(), "DIRECT");
    assert!(Delta::default().reason().contains("nothing to push"));
    let docs = Delta {
        files: vec!["a.md".to_owned()],
        ..Delta::default()
    };
    assert!(docs.reason().contains("none of them karo engine code"));
}

#[test]
fn a_short_engine_list_names_every_path_and_no_more() {
    let d = super::Delta {
        base: "b".to_owned(),
        files: vec!["karo/a.py".to_owned()],
        engine: vec!["karo/a.py".to_owned()],
    };
    assert_eq!(d.reason(), "1 engine path(s) in our delta: karo/a.py");
}

// An engine file moved out of the engine's directories is in the delta by both its paths, whatever the user's `diff.renames` says:
// listed by its new path alone, the push would take the DIRECT route and land with no gate.
#[test]
fn an_engine_file_moved_out_of_the_engine_takes_the_gated_route() {
    // Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
    let dir = repo("delta-moved");
    git(&dir, &["config", "diff.renames", "true"]);
    put(&dir, "specs/.keep", "");
    git(&dir, &["mv", "rust/phases/m.rs", "specs/m.rs"]);
    commit(&dir);
    let moved = super::compute_delta(&dir, "base").unwrap();
    assert_eq!(moved.engine, ["rust/phases/m.rs"]);
    assert!(moved.files.contains(&"specs/m.rs".to_owned()));
    assert_eq!(moved.route(), "GATED");
}
