// The stamp's rules on fixture repositories.

use std::path::{Path, PathBuf};

use super::{
    answer, area_files, area_named, cli, coverage_sources, exclusions, hash_files, in_raw_area,
    listing, matches, record, selftest, selftest_in, selftest_reply, stamp_path, Rule, GATE_RECIPE,
};

// The coordinator's tree of a develop branch layout, with no file yet: a linked worktree of a main checkout whose registry names it, so
// that its stamps are in the common directory, as every tree's are.
fn repo(tag: &str) -> crate::layout_world::Checkout {
    crate::layout_world::checkout(&format!("gate-stamp-{tag}"))
}

// The git common directory of the repository holding `at`, where the stamps and the tool-usage log live.
fn common(at: &Path) -> PathBuf {
    crate::layout_world::common(at)
}

fn git(dir: &Path, args: &[&str]) -> String {
    let said = l7r_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out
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

fn call(dir: &Path, args: &[&str]) -> crate::Reply {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    cli(
        &owned,
        Some(dir),
        &mut "map-data/interactive/assets/page.js
map-data/ci/delta.py
"
        .as_bytes(),
    )
}

#[test]
fn a_star_crosses_a_slash_and_the_rest_is_literal() {
    assert!(matches("a/b/c.py", "*.py") && matches("c.py", "*.py"));
    assert!(matches("rust/x/Cargo.toml", "rust/*Cargo.toml"));
    assert!(matches("exact", "exact") && !matches("other", "exact"));
    assert!(!matches("x.py", "rust/*.py"));
    assert!(matches("a-b-c", "a*b*c") && !matches("a-c", "a*b*c"));
}

// Asserts PUSH_NEEDS_GREEN_GATE.ungated_owes_nothing.
#[test]
fn the_exclusions_are_derived_from_the_coverage_config_and_fail_closed() {
    l7r_project::testkit::shop();
    let dir = repo("config");
    assert_eq!(coverage_sources(&dir), ["ledgers/"],);
    let diagram = area_named("diagram").unwrap();
    assert_eq!(
        exclusions(diagram, &dir),
        [
            "tests/",
            "scripts/",
            "specs/",
            ".claude/",
            ".tooling/",
            ".clones/",
            "docs/",
            ".settings/"
        ]
    );
    put(&dir, "pyproject.toml", "[tool.x]\nsource = [\"no\"]\n\n[tool.coverage.run]\nbranch = true\nsource = [\"pool/\", 'scripts']\n\n[tool.y]\nz = 1\n");
    assert_eq!(coverage_sources(&dir), ["pool/", "scripts/"]);
    // what the coverage floor measures is hashed, though the area leaves it out
    assert!(!exclusions(diagram, &dir).contains(&"scripts/"));
    assert!(exclusions(diagram, &dir).contains(&"tests/"));
    assert!(exclusions(area_named("page").unwrap(), &dir).is_empty(),);
    put(&dir, "pyproject.toml", "[tool.coverage.run]\nsource = []\n");
    assert_eq!(coverage_sources(&dir), ["ledgers/"]);
}

// Asserts PUSH_NEEDS_GREEN_GATE.ungated_owes_nothing.
#[test]
fn an_area_holds_tracked_and_new_files_and_not_its_exclusions_or_what_is_ignored() {
    let dir = repo("area");
    put(&dir, ".gitignore", "pool/ignored.json\n");
    put(&dir, "pool/a.json", "{}\n");
    // no `.py` is in the area
    put(&dir, "tests/t.py", "x = 1\n");
    put(&dir, "pool/bett\u{14d}.json", "{}\n");
    put(&dir, "pool/ignored.json", "{}\n");
    put(&dir, "rust/a/b.rs", "fn f() {}\n");
    commit(&dir);
    put(&dir, "pool/new.json", "{}\n");
    let files = area_files(&dir, area_named("diagram").unwrap()).unwrap();
    assert_eq!(
        listing(&files, &dir),
        "pool/a.json\npool/bett\u{14d}.json\npool/new.json\nrust/a/b.rs\n"
    );
    assert_eq!(listing(&[PathBuf::from("/elsewhere/x")], &dir), "",);
}

// Every engine path (`delta::is_engine`, the one list) is in the diagram area, so a change the push routes GATED owes the `make done`
// that stamps it, and `make land` runs it. A change to a path left out would pass the stamp, so that the landing skipped `make done`
// and the push then refused it.
// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn every_engine_path_is_in_the_diagram_area() {
    l7r_project::testkit::shop();
    let dir = repo("engine-parity");
    let diagram = area_named("diagram").unwrap();
    let excluded = exclusions(diagram, &dir);
    // each engine path outside the area's patterns (none may be)
    let outside: Vec<String> = crate::delta::ENGINE_DIRS
        .iter()
        .flat_map(|(prefix, ends)| {
            ends.iter()
                .map(move |end| format!("{prefix}tier/map/map{end}"))
        })
        .filter(|path| {
            !(crate::delta::is_engine(path)
                && !excluded.iter().any(|e| path.starts_with(e))
                && super::listed(diagram).any(|p| matches(path, p)))
        })
        .collect();
    assert_eq!(outside, Vec::<String>::new());
}

// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn a_pool_only_change_owes_make_done_at_the_push() {
    let dir = repo("pool-only");
    put(&dir, ".gitignore", "*.png\n");
    put(&dir, "pool/t/m/m.compound.json", "{}\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    for (rel, text) in [
        ("pool/t/m/m.compound.json", "{\"a\": 1}\n"),
        ("pool/t/m/m.svg", "<svg/>\n"),
        ("pool/t/m/m.notes.md", "notes\n"),
        ("pool/legacy/x/x.json", "{}\n"),
        ("pool/legacy/x/x.notes.md", "notes\n"),
    ] {
        put(&dir, rel, text);
    }
    put(&dir, "pool/t/m/m.png", "ignored render\n");
    commit(&dir);
    let refused = call(&dir, &["--check", "base"]);
    assert!(
        refused
            .stderr
            .contains("diagram: no green gate has been recorded at all (make done stamps it)"),
        "{}",
        refused.stderr
    );
    assert_eq!(
        call(&dir, &["--list", "diagram"]).stdout,
        "pool/legacy/x/x.json\npool/t/m/m.compound.json\npool/t/m/m.notes.md\npool/t/m/m.svg\n"
    );
}

// A frozen map's notes are documentation, and owe no gate.
// Asserts PUSH_NEEDS_GREEN_GATE.ungated_owes_nothing.
#[test]
fn a_frozen_maps_notes_owe_no_gate() {
    let dir = repo("frozen-notes");
    put(&dir, "docs/a.md", "a\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    put(&dir, "pool/legacy/hamlets/h/h.notes.md", "notes\n");
    commit(&dir);
    let said = call(&dir, &["--check", "base"]);
    assert!(!said.stderr.contains("diagram:"), "{}", said.stderr);
}

// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn a_map_moved_out_of_the_pool_owes_make_done_at_the_push() {
    let dir = repo("pool-moved");
    put(&dir, "pool/t/m/m.json", "{\"a\": 1}\n");
    put(&dir, "docs/a.md", "a\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    git(&dir, &["mv", "pool/t/m/m.json", "docs/m.json"]);
    commit(&dir);
    let refused = call(&dir, &["--check", "base"]).stderr;
    assert!(refused.contains("diagram: no green gate"), "{refused}");
}

// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn the_hooks_area_holds_the_makefile_the_suites_drive() {
    let dir = repo("hooks-make");
    put(&dir, "Makefile", "land:\n");
    put(&dir, "scripts/a.sh", "echo\n");
    put(&dir, "rust/Makefile.rs", "fn f() {}\n");
    commit(&dir);
    let files = area_files(&dir, area_named("hooks").unwrap()).unwrap();
    assert_eq!(listing(&files, &dir), "Makefile\nscripts/a.sh\n");
}

// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn the_hooks_area_holds_the_guard_and_gate_rust_the_suites_run() {
    // the hooks and the suites run the `l7r-guard` and `l7r-gate` binaries, so a guard or gate module edited alone owes them; an engine
    // crate's Rust (building_maps, phases, browser, embed) is in neither binary and leaves the key where it was
    let dir = repo("hooks-rust");
    put(&dir, "Makefile", "land:\n");
    put(&dir, "rust/Cargo.toml", "[workspace]\n");
    put(&dir, "rust/Cargo.lock", "version = 4\n"); // it pins what both binaries build from
    put(&dir, "rust/guard/Cargo.toml", "[package]\n");
    put(&dir, "rust/guard/src/guards/x_hooks.rs", "fn f() {}\n");
    put(&dir, "rust/guard/shared/Cargo.toml", "[package]\n");
    put(&dir, "rust/guard/shared/src/lib.rs", "fn s() {}\n");
    put(&dir, "rust/gate/Cargo.toml", "[package]\n");
    put(&dir, "rust/gate/src/main.rs", "fn main() {}\n");
    put(&dir, "rust/gate/crates/land/Cargo.toml", "[package]\n");
    put(&dir, "rust/gate/crates/land_run/src/lib.rs", "fn l() {}\n");
    put(&dir, "rust/building_maps/Cargo.toml", "[package]\n");
    put(&dir, "rust/building_maps/src/lib.rs", "fn m() {}\n");
    put(&dir, "rust/phases/src/lib.rs", "fn p() {}\n");
    put(&dir, "rust/guard/CLAUDE.md", "notes\n");
    commit(&dir);
    let files = area_files(&dir, area_named("hooks").unwrap()).unwrap();
    assert_eq!(
        listing(&files, &dir),
        "Makefile\nrust/Cargo.lock\nrust/Cargo.toml\nrust/gate/Cargo.toml\nrust/gate/crates/land/Cargo.toml\nrust/gate/crates/land_run/src/lib.rs\n\
         rust/gate/src/main.rs\nrust/guard/Cargo.toml\nrust/guard/shared/Cargo.toml\nrust/guard/shared/src/lib.rs\n\
         rust/guard/src/guards/x_hooks.rs\n"
    );
    let key = |dir: &Path| call(dir, &["--key", "hooks"]).stdout;
    let before = key(&dir);
    put(
        &dir,
        "rust/building_maps/src/lib.rs",
        "fn m() { let _ = 1; }\n",
    );
    assert_eq!(key(&dir), before, "an engine crate's edit leaves the key");
    let guard = "rust/guard/src/guards/x_hooks.rs";
    put(&dir, guard, "// a comment\nfn f() {}\n");
    let commented = key(&dir);
    assert_eq!(commented, before, "a comment-only guard edit leaves it");
    put(&dir, guard, "fn f() { let _ = 1; }\n");
    assert_ne!(key(&dir), before, "a guard's code edit moves it");
}

// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn a_batch_touching_only_rust_gate_runs_hooks_test() {
    // most of the hook suites run l7r-gate or make targets, so a change to the gate alone can break one, and the push owes the hooks
    // stamp for it
    let dir = repo("hooks-gate");
    put(&dir, "Makefile", "land:\n");
    put(&dir, "rust/gate/crates/land_run/src/lib.rs", "fn l() {}\n");
    commit(&dir);
    assert_eq!(call(&dir, &["--write", "hooks"]).code, 0);
    git(&dir, &["update-ref", "refs/tags/base", "HEAD"]);
    put(
        &dir,
        "rust/gate/crates/land_run/src/lib.rs",
        "fn l() { let _ = 2; }\n",
    );
    let gate_only = call(&dir, &["--fresh", "hooks"]).code;
    assert_eq!(gate_only, 1, "a gate-only batch skipped hooks-test");
    commit(&dir);
    let refused = call(&dir, &["--check", "base"]);
    assert!(
        refused.code == 1
            && refused.stderr.contains("hooks:")
            && refused.stderr.contains("make hooks-test"),
        "{}",
        refused.stderr
    );
}

// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn validation_skips_hooks_test_when_no_hook_path_changed() {
    // once the hook suites are green at one hook content, a change outside the hook paths alone leaves `--fresh hooks` true, so `make
    // done` skips hooks-test and the landing's stamp check asks for none. Any hook path changed runs it whole again, the gate's Rust and
    // every file under scripts/ among them: the guard's hooks and many suites run l7r-gate, and the gate scripts read their data files
    let dir = repo("hooks-skip");
    let outside = [
        "map-data/sheet.rs",
        "pool/hamlets/a/a.json",
        "rust/building_maps/src/lib.rs",
        "research/x/a.md",
        "rust/gate/CLAUDE.md",
        "docs/process/process-decisions.md",
        "specs/468/tasks.md",
    ];
    let hooks = [
        "rust/gate/crates/land_run/src/lib.rs",
        "rust/gate/Cargo.toml",
        "scripts/statusline-segment",
        "rust/maps/landing/room-table.json",
        "rust/gate/crates/checks/tool-registry.json",
        "scripts/container/chromium.pin",
        "rust/gate/crates/archive/src/mimetypes.tsv",
        "Makefile",
        "rust/Cargo.toml",
        "rust/guard/Cargo.toml",
        "rust/guard/src/guards/x_hooks.rs",
        "rust/guard/shared/src/lib.rs",
        "scripts/hooks/l7r-hook",
        "scripts/hooks/x-hooks.sh",
        "scripts/sync-with-main.sh",
        "tests/hooks/test-x-hooks.sh",
        "tests/hooks/fixtures/x.json",
        ".claude/settings.json",
    ];
    for rel in outside.iter().chain(&hooks) {
        put(&dir, rel, "fn f() {}\n");
    }
    commit(&dir);
    assert_eq!(call(&dir, &["--write", "hooks"]).code, 0);
    git(&dir, &["update-ref", "refs/tags/green", "HEAD"]);
    let fresh = |dir: &Path| call(dir, &["--fresh", "hooks"]).code;
    for rel in outside {
        put(&dir, rel, "fn f() { let _ = 9; }\n");
    }
    commit(&dir);
    let outside_only = fresh(&dir);
    assert_eq!(outside_only, 0, "an outside batch reran hooks-test");
    let check = call(&dir, &["--check", "green"]);
    assert!(!check.stderr.contains("hooks:"), "{}", check.stderr);
    for rel in hooks {
        put(&dir, rel, "fn f() { let _ = 7; }\n");
        let changed = fresh(&dir);
        assert_eq!(changed, 1, "{rel} is a hook path");
        put(&dir, rel, "fn f() {}\n");
    }
    // each stood changed alone: with all of them put back, the stamp holds
    assert_eq!(fresh(&dir), 0, "the hook paths restored");
}

// Catches a landing that changes the project's own guards, or a library they judge by, alone and skips hooks-test: the folders are those
// the tree's names list, so the test gives them names no code holds.
// Asserts PUSH_NEEDS_GREEN_GATE.hooks_test_skipped.
#[test]
fn a_change_to_the_projects_own_guards_alone_owes_hooks_test() {
    let dir = repo("hooks-own");
    put(
        &dir,
        ".settings/project/names.toml",
        "[folders]\nguards = \"own/guards\"\n[lists]\nguard-libraries = [\"own/lib\", \"own/more\"]\n",
    );
    let held = [
        "own/guards/Cargo.toml",
        "own/guards/src/guards/x_hooks.rs",
        "own/lib/src/parked.rs",
        "own/more/Cargo.toml",
    ];
    let outside = ["own/guards/CLAUDE.md", "own/reviews/src/lib.rs"];
    for rel in held.iter().chain(&outside) {
        put(&dir, rel, "fn f() {}\n");
    }
    commit(&dir);
    let files = area_files(&dir, area_named("hooks").unwrap()).unwrap();
    assert_eq!(listing(&files, &dir), held.join("\n") + "\n");
    assert_eq!(call(&dir, &["--write", "hooks"]).code, 0);
    git(&dir, &["update-ref", "refs/tags/green", "HEAD"]);
    for rel in outside {
        put(&dir, rel, "fn f() { let _ = 9; }\n");
    }
    commit(&dir);
    assert_eq!(call(&dir, &["--fresh", "hooks"]).code, 0);
    assert_eq!(call(&dir, &["--check", "green"]).code, 0);
    for rel in held {
        put(&dir, rel, "fn f() { let _ = 7; }\n");
        assert_eq!(call(&dir, &["--fresh", "hooks"]).code, 1, "{rel}");
        put(&dir, rel, "fn f() {}\n");
    }
    put(&dir, held[2], "fn f() { let _ = 7; }\n");
    commit(&dir);
    let refused = call(&dir, &["--check", "green"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("make hooks-test"));
}

// Asserts PUSH_NEEDS_GREEN_GATE.one_hooks_stamp.
#[test]
fn the_hooks_key_is_one_for_every_tree_at_that_content() {
    // the correctness tier stamps hooks in its own tree and the lane's batch gate reads the stamp in another, so a key that named each
    // file by its absolute path would never match across them. The two trees here are one checkout's, the coordinator's and a builder's
    let one = repo("hooks-tree");
    put(&one, "Makefile", "land:\n");
    put(&one, "scripts/a.sh", "echo\n");
    commit(&one);
    let two = crate::layout_world::tree(&one, "b1");
    let at = git(&one, &["rev-parse", "HEAD"]);
    git(&two, &["checkout", "-q", "--detach", at.trim()]);
    let key = |dir: &Path| call(dir, &["--key", "hooks"]).stdout;
    assert_eq!(key(&one), key(&two));
    put(&two, "scripts/a.sh", "echo 2\n");
    assert_ne!(key(&one), key(&two), "an edit still moves the key");
    assert!(call(&one, &["--write", "hooks"]).code == 0);
    put(&two, "scripts/a.sh", "echo\n");
    let fresh = |dir: &Path| call(dir, &["--fresh", "hooks"]).code;
    // the trees share the common directory's stamp, so a key that one went green at is the other's too
    assert_eq!((fresh(&one), fresh(&two)), (0, 0));
    put(&two, "scripts/a.sh", "echo 3\n");
    assert_eq!(fresh(&two), 1);
}

// Asserts COVERAGE_FLOOR_FULL.older_standard_refused.
#[test]
fn the_hash_is_salted_with_the_gate_s_standard_and_keeps_a_gone_file() {
    let dir = repo("hash");
    let gone = [dir.join("gone.txt")];
    let hash = hash_files(&gone, &dir, false);
    let text = format!("{GATE_RECIPE}\0\0{}\0<missing>\0", gone[0].display());
    assert_eq!(hash, l7r_base::sha256::hex(text.as_bytes()));
    put(&dir, "a.txt", "1\n");
    let file = [dir.join("a.txt")];
    let semantic = hash_files(&file, &dir, false);
    let raw = hash_files(&file, &dir, true);
    assert_ne!(semantic, raw, "a blob id is not the sha of the bytes");
}

// Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn a_stamp_is_fresh_until_its_code_changes_and_says_so_at_the_push() {
    let dir = repo("flow");
    put(&dir, "pool/a.json", "x = 1\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    assert_eq!(call(&dir, &["--fresh", "diagram"]).code, 1,);
    put(&dir, "pool/a.json", "x = 2\n");
    commit(&dir);
    let refused = call(&dir, &["--check", "base"]);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("diagram: no green gate has been recorded at all (make done stamps it)")
            && refused.stderr.contains("GATE_STAMP_OK")
    );
    assert_eq!(call(&dir, &["--write", "diagram"]).code, 0);
    assert_eq!(call(&dir, &["--fresh", "diagram"]).code, 0);
    assert_eq!(call(&dir, &["--check", "base"]).code, 0);
    put(&dir, "pool/a.json", "x = 3\n");
    assert_eq!(call(&dir, &["--fresh", "diagram"]).code, 1);
    assert!(call(&dir, &["--check", "base"])
        .stderr
        .contains("diagram: the last green gate ran against DIFFERENT code"));
    let key = call(&dir, &["--key", "diagram"]);
    assert_eq!((key.code, key.stdout.trim().len()), (0, 64));
    assert_eq!(call(&dir, &["--list", "diagram"]).stdout, "pool/a.json\n");
    let usage: String = std::fs::read_to_string(common(&dir).join("tool-usage.jsonl")).unwrap();
    assert!(
        usage.contains("\"tool\": \"gate-stamp\", \"kind\": \"check\", \"outcome\": \"refused\"")
            && usage.contains("\"outcome\": \"passed\"")
    );
    assert_eq!(usage.lines().count(), 7,);
}

// Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
// 524 T92: `make hooks-test` keyed its suites as it started and hashed the tree as it ended, so a guard edited in between was stamped
// green with no suite run on it.
#[test]
fn a_gate_whose_files_changed_while_it_ran_stamps_neither_content() {
    let dir = repo("moved");
    put(&dir, "scripts/hooks/a-hooks.sh", "exit 0\n");
    commit(&dir);
    let start = call(&dir, &["--key", "hooks"]).stdout.trim().to_owned();
    put(&dir, "scripts/hooks/a-hooks.sh", "exit 1\n");
    let moved = call(&dir, &["--write", "hooks", &start]);
    assert_eq!(moved.code, 1);
    assert!(moved.stderr.contains("no hooks stamp written"));
    assert_eq!(call(&dir, &["--fresh", "hooks"]).code, 1);
    put(&dir, "scripts/hooks/a-hooks.sh", "exit 0\n");
    assert_eq!(call(&dir, &["--fresh", "hooks"]).code, 1);
    // a start key that could not be read vouches for nothing
    assert_eq!(call(&dir, &["--write", "hooks", ""]).code, 1);
    assert_eq!(call(&dir, &["--write", "hooks", &start]).code, 0);
    assert_eq!(call(&dir, &["--fresh", "hooks"]).code, 0);
}

// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn each_area_names_its_own_gate() {
    let dir = repo("areas");
    put(&dir, "f.txt", "1\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    put(&dir, "scripts/x.sh", "true\n");
    put(&dir, "map-data/interactive/assets/page.js", "1\n");
    commit(&dir);
    let refused = call(&dir, &["--check", "base"]);
    assert!(
        refused.stderr.contains("make hooks-test stamps it")
            && refused.stderr.contains("make page-check stamps it")
    );
    assert_eq!(
        call(&dir, &["--raw-match"]).stdout,
        "map-data/interactive/assets/page.js
"
    );
}

// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn what_git_cannot_answer_refuses_rather_than_passes() {
    let dir = repo("broken");
    let refused = call(&dir, &["--check", "no-such-base"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("git diff"));
    let not_a_repo = l7r_os::tempdir::TempDir::new("gate-stamp-none");
    std::fs::create_dir_all(&not_a_repo).unwrap();
    for args in [
        ["--key", "diagram"],
        ["--list", "diagram"],
        ["--write", "diagram"],
    ] {
        assert_eq!(call(&not_a_repo, &args).code, 1, "{args:?}");
    }
    record(&not_a_repo, "passed");
}

// Asserts PUSH_NEEDS_GREEN_GATE.comments_move_nothing.
#[test]
fn a_byte_hashed_area_is_a_pattern_and_keeps_the_old_answer_on_the_shared_root() {
    let dir = repo("raw");
    let bad = answer(
        &["--raw-match".to_owned()],
        Some(&dir),
        &mut &[0xff_u8][..],
        None,
    );
    assert_eq!(bad.code, 1);
    for path in [
        "map-data/interactive/assets/page.js",
        "map-data/interactive/assets/x.css",
    ] {
        assert!(in_raw_area(path), "{path}");
    }
    for path in [
        // no area hashes a research page
        concat!("research", "/anything.html"),
        "map-data/interactive/page.py",
        "map-data/interactive/page-drawing.md",
        "map-data/ci/delta.py",
        "docs/x.md",
        "tests/full/interactive/page_browser/test_x.py",
        "map-data/interactive/classes/a.txt",
    ] {
        assert!(!in_raw_area(path), "{path}");
    }
}

// A file that is not Rust is keyed by its bytes, so an edit of what might be a comment in it moves the key.
// Asserts PUSH_NEEDS_GREEN_GATE.comments_move_nothing.
#[test]
fn a_file_not_rust_is_keyed_by_its_bytes() {
    let dir = repo("py");
    put(&dir, "pool/a.json", "\"\"\"doc\"\"\"\n");
    let before = call(&dir, &["--key", "diagram"]).stdout;
    put(&dir, "pool/a.json", "\"\"\"words\"\"\"\n");
    let after = call(&dir, &["--key", "diagram"]).stdout;
    assert_ne!(before, after);
}

// Trees of different content that gate in turn keep each other's green keys; a stamp of one key would make each run its next gate again.
// Content whose key was pushed out gates again, and a stamp of one key with no newline is read as one.
// Asserts PUSH_NEEDS_GREEN_GATE.green_keys_kept.
#[test]
fn trees_of_different_content_keep_each_others_green_keys() {
    let dir = repo("two-trees");
    put(&dir, "pool/a.json", "x = 1\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    put(&dir, "pool/a.json", "x = 2\n");
    commit(&dir);
    let stamp = common(&dir).join("gate-green-diagram");
    let first = call(&dir, &["--key", "diagram"]).stdout.trim().to_owned();
    std::fs::write(&stamp, &first).unwrap();
    assert_eq!(call(&dir, &["--fresh", "diagram"]).code, 0);
    put(&dir, "pool/a.json", "x = 3\n");
    assert_eq!(call(&dir, &["--write", "diagram"]).code, 0);
    put(&dir, "pool/a.json", "x = 2\n");
    assert_eq!(call(&dir, &["--fresh", "diagram"]).code, 0);
    assert_eq!(call(&dir, &["--check", "base"]).code, 0);
    assert_eq!(call(&dir, &["--write", "diagram"]).code, 0);
    let kept = std::fs::read_to_string(&stamp).unwrap();
    assert_eq!(
        (kept.lines().count(), kept.lines().next()),
        (2, Some(first.as_str()))
    );
    for n in 4..=9 {
        put(&dir, "pool/a.json", &format!("x = {n}\n"));
        assert_eq!(call(&dir, &["--write", "diagram"]).code, 0);
    }
    assert_eq!(
        std::fs::read_to_string(&stamp).unwrap().lines().count(),
        super::STAMP_KEEP
    );
    put(&dir, "pool/a.json", "x = 2\n");
    assert_eq!(call(&dir, &["--fresh", "diagram"]).code, 1);
    assert!(!std::fs::read_dir(common(&dir))
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().ends_with(".tmp")));
}

#[test]
fn a_stamp_that_cannot_be_written_is_a_failure() {
    let dir = repo("unwritable");
    std::fs::create_dir_all(common(&dir).join("gate-green-hooks")).unwrap();
    assert!(call(&dir, &["--write", "hooks"])
        .stderr
        .contains("gate-green-hooks"));
}

// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn outside_a_repository_it_stands_aside_and_nothing_is_fresh() {
    let owned = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        cli(&owned(&["--write", "diagram"]), None, &mut &b""[..]).code,
        0
    );
    assert_eq!(cli(&owned(&["--check", "x"]), None, &mut &b""[..]).code, 0);
    assert_eq!(
        cli(&owned(&["--fresh", "diagram"]), None, &mut &b""[..]).code,
        1
    );
    assert_eq!(cli(&owned(&[]), None, &mut &b""[..]).code, 0);
    assert_eq!(
        answer(
            &owned(&["--nonsense"]),
            Some(Path::new(".")),
            &mut &b""[..],
            None
        )
        .code,
        2
    );
    assert_eq!(
        answer(
            &owned(&["--write", "no-area"]),
            Some(Path::new(".")),
            &mut &b""[..],
            None
        )
        .code,
        2
    );
}

// FR-008's one end-to-end test (ask:449-T167-realtree): the stamp's self-test over the real id, passing on it and failing on a row
// the id cannot satisfy (a code change said to keep the hash).
// Asserts PUSH_NEEDS_GREEN_GATE.hash_tested_first.
#[test]
fn the_self_test_passes_on_the_real_id_and_fails_on_a_wrong_row() {
    let dir = repo("self-real");
    assert_eq!(selftest(&dir), Ok(()));
    let scratch = dir.join("scratch");
    let rows = [
        ("a.rs", Some("const X: u8 = 1;\n"), Rule::Baseline, ""),
        ("a.rs", Some("const X: u8 = 2;\n"), Rule::Stays, "moved"),
    ];
    let failed = selftest_in(&scratch, &dir, &rows);
    assert_eq!(failed, Err("moved".to_owned()));
    let ok = answer(&["--selftest".to_owned()], Some(&dir), &mut &b""[..], None);
    assert_eq!(ok.code, 0);
    let refused = selftest_reply(Err("why".to_owned()));
    assert_eq!(
        (refused.code, refused.stderr.as_str()),
        (1, "gate-stamp selftest: why\n")
    );
}

// The develop branch layout from files alone: `<dir>/.git` the common directory, the registry naming `<dir>/.worktrees/coordinator` the
// coordinator's tree, and each role's tree a worktree whose `.git` FILE names its git directory, whose `commondir` names the common one.
// No git repository is behind it, so only a reader of the files finds the common directory.
fn layout_world(dir: &Path) -> PathBuf {
    let common = dir.join(".git");
    for role in ["coordinator", "b1"] {
        put(dir, &format!(".git/worktrees/{role}/commondir"), "../..\n");
        let gitdir = common.join("worktrees").join(role);
        put(
            dir,
            &format!(".worktrees/{role}/.git"),
            &format!("gitdir: {}\n", gitdir.display()),
        );
    }
    let coordinator = l7r_text::builder_pool::Tree {
        tree: dir.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: "2026-12-01T00:00:00Z".to_owned(),
    };
    l7r_text::builder_pool::write(&common, &[coordinator]).unwrap();
    std::fs::canonicalize(common).unwrap()
}

// In the develop branch layout every tree's green stamps are in the checkout's common directory, the coordinator's and a builder's
// alike. They are found from the files, as the resolver reads them, with no git asked; and a real checkout gives the same answer.
#[test]
fn in_the_new_layout_every_tree_keeps_its_stamps_in_the_checkout_s_common_directory() {
    let dir = l7r_os::tempdir::TempDir::new("gate-stamp-layout");
    let common = layout_world(&dir);
    let diagram = area_named("diagram").unwrap();
    let want = (
        Some(l7r_text::layout::Shape::Layout),
        Some(common.join("gate-green-diagram")),
    );
    for role in ["coordinator", "b1"] {
        let tree = dir.join(".worktrees").join(role);
        let shape = l7r_text::layout::Layout::of(&tree).map(|l| l.shape());
        let got = (shape, stamp_path(&tree, diagram));
        assert_eq!(got, want, "{role}");
    }
    let real = repo("stamp-real");
    assert_eq!(
        stamp_path(&real, diagram),
        Some(crate::layout_world::common(&real).join("gate-green-diagram"))
    );
}

// A green that left suites unrun on its content is read by the attempt that wrote it, so its landing's push goes; every other attempt,
// and a run of no attempt, gates again. A whole green of the content, written later, is read by all.
// Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn a_stamp_for_one_attempt_is_read_by_no_other() {
    let dir = repo("attempt");
    put(&dir, "pool/a.json", "x = 1\n");
    commit(&dir);
    git(&dir, &["branch", "base"]);
    put(&dir, "pool/a.json", "x = 2\n");
    commit(&dir);
    let at = |args: &[&str], attempt: Option<&str>| {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        answer(&owned, Some(&dir), &mut &b""[..], attempt)
    };
    let write = ["--write", "diagram", "--this-attempt"];
    let unnamed = at(&write, None);
    assert_eq!(unnamed.code, 1);
    assert!(unnamed.stderr.contains("L7R_LANE_ATTEMPT names no attempt"));
    let moved = at(
        &["--write", "diagram", "another", "--this-attempt"],
        Some("lane-1-2"),
    );
    assert_eq!(moved.code, 1);
    assert!(moved.stderr.contains("changed while the gate ran"));
    assert!(!common(&dir).join("gate-green-diagram").exists());

    assert_eq!(at(&write, Some("lane-1-2")).code, 0);
    let codes = |attempt: Option<&str>| {
        (
            at(&["--fresh", "diagram"], attempt).code,
            at(&["--check", "base"], attempt).code,
        )
    };
    assert_eq!(codes(Some("lane-1-2")), (0, 0));
    assert_eq!(codes(Some("lane-1-3")), (1, 1));
    assert_eq!(codes(None), (1, 1));

    put(&dir, "pool/a.json", "x = 3\n");
    assert_eq!(codes(Some("lane-1-2")), (1, 1));
    assert_eq!(at(&["--write", "diagram"], Some("lane-1-3")).code, 0);
    assert_eq!(codes(None), (0, 0));
}

// Catches an area that finds no file of the map data's folder, whose key an edit there would leave as it is.
// Asserts PUSH_NEEDS_GREEN_GATE.unstamped_refused.
#[test]
fn an_area_holds_the_map_data_s_files() {
    l7r_project::testkit::shop();
    let dir = repo("moved");
    let files = [
        "ledgers/buildings/types.json",
        "map-data/interactive/assets/x.css",
    ];
    for file in files {
        put(&dir, file, "{}\n");
    }
    commit(&dir);
    for (area, file) in [("diagram", files[0]), ("page", files[1])] {
        let held = area_files(&dir, area_named(area).unwrap()).unwrap();
        assert!(held.contains(&dir.join(file)), "{area}: {held:?}");
    }
}
