// The derivation over fixture trees; what it must say of the real one is `check.rs`'s to ask. The failure that matters is UNDER-running, so every assertion is written in that direction.

use std::path::Path;

use super::{answer, cli, Tree};

fn put(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn tree(tag: &str) -> karo_os::tempdir::TempDir {
    let root = karo_os::tempdir::TempDir::new(&format!("guard-deps-{tag}"));
    for (file, text) in [
        (
            "scripts/hooks/a-hooks.sh",
            ". \"$X/lib/guardlog.sh\"\n# detection lives in hm_mention.py\n",
        ),
        (
            "scripts/hooks/lib/guardlog.sh",
            "python3 \"$H/hm_escape.py\" reason  # and not_this.py\n",
        ),
        (
            "scripts/hooks/lib/hm_escape.py",
            "\"\"\"Split out of hm_mention.py.\"\"\"\nfrom hm_shape import strip\n",
        ),
        ("scripts/hooks/lib/hm_shape.py", "X = 1\n"),
        ("scripts/hooks/lib/hm_mention.py", "Y = 1\n"),
        ("scripts/hooks/lib/__pycache__/hm_shape.py", "stale\n"),
        (
            "scripts/gates/gate-stamp.py",
            "ROOTS = {\"hooks\": (\"scripts\", (\"*.sh\", \"*.py\"))}\n",
        ),
        (
            "scripts/gates/prose.py",
            "\"\"\"globs scripts/*.sh in prose only\"\"\"\nX = 1\n",
        ),
        ("scripts/notes.md", "no\n"),
        ("scripts/sync-with-main.sh", "echo\n"),
        (
            "tests/hooks/test-a-hooks.sh",
            "\"$HERE/a-hooks.sh\" pretool\n",
        ),
        ("tests/hooks/hookrun.sh", "echo\n"),
        ("tests/hooks/fixtures/deep.sh", "echo\n"),
        (
            "tests/hooks/rusty-hooks.sh",
            "exec karo-guard --only rusty\n",
        ),
        ("scripts/hooks/lib/commented-hooks.sh", "# only comments\n"),
        ("tests/hooks/dup-hooks.sh", "echo link\n"),
        ("scripts/hooks/dup-hooks.sh", "echo forwarder\n"),
        ("rust/Cargo.toml", "[workspace]\n"),
        ("rust/guard/src/a.rs", "fn a() {}\n"),
        ("Makefile", "land:\n\techo\n"),
        (
            "tests/hooks/test-make-hooks.sh",
            "make -f \"$ROOT/Makefile\" land\n",
        ),
        ("scripts/hooks/make-hooks.sh", "echo\n"),
    ] {
        put(&root, file, text);
    }
    root
}

fn names(deps: &[String], wanted: &str) -> bool {
    deps.iter().any(|d| d == wanted)
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.derived_from_code.
#[test]
fn a_dependency_reached_only_through_another_helper_still_counts() {
    let root = tree("transitive");
    let deps = Tree::at(&root).deps_for("a-hooks.sh");
    assert!(names(&deps, "a-hooks.sh") && names(&deps, "test-a-hooks.sh"));
    assert!(names(&deps, "guardlog.sh"));
    assert!(names(&deps, "hm_escape.py"));
    assert!(names(&deps, "hm_shape.py"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.derived_from_code.
#[test]
fn a_mention_in_a_comment_or_a_docstring_is_not_a_dependency() {
    let root = tree("mention");
    let deps = Tree::at(&root).deps_for("a-hooks.sh");
    assert!(!names(&deps, "hm_mention.py"));
    assert!(!names(&deps, "not_this.py"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it.
#[test]
fn the_held_suite_and_a_suite_that_globs_the_tree_depend_on_all_of_it() {
    let root = tree("whole");
    let t = Tree::at(&root);
    let (held, globbing) = (t.deps_for("sync-with-main.sh"), t.deps_for("gate-stamp.py"));
    assert!(names(&held, "hm_mention.py") && names(&globbing, "hm_mention.py"));
    assert!(!names(&t.deps_for("prose.py"), "hm_mention.py"),);
    assert!(names(
        &t.deps_for("commented-hooks.sh"),
        "commented-hooks.sh"
    ));
    assert_eq!(
        t.deps_for("gate-stamp.py")
            .iter()
            .filter(|d| *d == "hm_shape.py")
            .count(),
        1,
    );
}

#[test]
fn a_python_guards_suite_is_its_shell_name() {
    assert_eq!(super::suite_of("gate-stamp.py"), "test-gate-stamp.sh");
    assert_eq!(super::suite_of("a-hooks.sh"), "test-a-hooks.sh");
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.affected_alone.
#[test]
fn the_key_moves_with_a_transitive_dependency_and_not_with_a_comment_free_stranger() {
    let root = tree("key");
    let before = Tree::at(&root).key_for("a-hooks.sh");
    put(&root, "scripts/hooks/lib/hm_mention.py", "Y = 2\n");
    assert_eq!(Tree::at(&root).key_for("a-hooks.sh"), before);
    put(&root, "scripts/hooks/lib/hm_shape.py", "X = 2\n");
    assert_ne!(Tree::at(&root).key_for("a-hooks.sh"), before);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.affected_alone.
#[test]
fn a_suite_that_names_the_makefile_goes_stale_when_the_makefile_changes() {
    let root = tree("makefile");
    let (make, other) = (
        Tree::at(&root).key_for("make-hooks.sh"),
        Tree::at(&root).key_for("a-hooks.sh"),
    );
    put(&root, "Makefile", "land:\n\techo changed\n");
    assert_ne!(Tree::at(&root).key_for("make-hooks.sh"), make);
    assert_eq!(Tree::at(&root).key_for("a-hooks.sh"), other);
    // a file the Makefile includes is reached through it (S1813)
    put(&root, "Makefile", "include $(MAKE_PARTS)x.mk\n");
    put(&root, "scripts/make/x.mk", "land:\n\techo\n");
    let make = Tree::at(&root).key_for("make-hooks.sh");
    put(&root, "scripts/make/x.mk", "land:\n\techo changed\n");
    assert_ne!(Tree::at(&root).key_for("make-hooks.sh"), make);
    assert_eq!(Tree::at(&root).key_for("a-hooks.sh"), other);
}

#[test]
fn a_name_kept_twice_is_one_entry_with_its_last_path() {
    let root = tree("dup");
    let t = Tree::at(&root);
    assert_eq!(
        t.index.iter().filter(|(n, _)| n == "dup-hooks.sh").count(),
        1
    );
    assert!(t.paths["dup-hooks.sh"].ends_with("tests/hooks/dup-hooks.sh"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.derived_from_code.
#[test]
fn a_suite_that_drives_the_rust_guard_is_keyed_by_its_sources() {
    karo_project::testkit::shop();
    let root = tree("rust");
    let t = Tree::at(&root);
    let inputs = t.rust_inputs("rusty-hooks.sh");
    assert!(
        inputs.iter().any(|q| q.ends_with("rust/Cargo.toml"))
            && inputs.iter().any(|q| q.ends_with("rust/guard/src/a.rs"))
    );
    assert!(t.rust_inputs("a-hooks.sh").is_empty());
    let before = t.key_for("rusty-hooks.sh");
    put(&root, "rust/guard/src/a.rs", "fn b() {}\n");
    let after = Tree::at(&root).key_for("rusty-hooks.sh");
    assert_ne!(after, before);
    // the project's own guards, a program that the guard starts, and each library they judge by
    let mut last = after;
    assert!(karo_paths::guard_files::own_folders().count() > 1);
    for own in karo_paths::guard_files::own_folders() {
        put(&root, &format!("{own}/src/a.rs"), "fn b() {}\n");
        let moved = Tree::at(&root).key_for("rusty-hooks.sh");
        assert_ne!(moved, last, "{own}");
        last = moved;
    }
}

#[test]
fn the_command_line() {
    let root = tree("cli");
    let t = Tree::at(&root);
    let ask = |words: &[&str]| answer(&t, &strings(words));
    let keys = ask(&["--keys", "a-hooks.sh", "gate-stamp.py"]).stdout;
    assert_eq!(keys.lines().count(), 2);
    assert!(keys.starts_with(&format!("a-hooks.sh {}\n", t.key_for("a-hooks.sh"))));
    assert!(ask(&["--all"]).stdout.contains("sync-with-main.sh "));
    assert!(ask(&["--all"]).stdout.starts_with("a-hooks.sh "));
    assert!(ask(&["--deps", "a-hooks.sh"])
        .stdout
        .contains("scripts/hooks/lib/guardlog.sh"));
    assert!(ask(&["--deps", "rusty-hooks.sh"])
        .stdout
        .contains("rust/Cargo.toml"));
    assert_eq!(ask(&["a-hooks.sh"]).stdout.trim(), t.key_for("a-hooks.sh"));
    assert_eq!(ask(&["--pydeps", "tests/test_a.py"]).code, 2);
    assert_eq!(ask(&["--bogus"]).code, 2);
    assert_eq!(ask(&[]).code, 2);
    assert_eq!(cli(&strings(&["--bogus"])).code, 2);
}

#[test]
fn a_tree_that_is_not_there_indexes_nothing() {
    let t = Tree::at(Path::new("/no/such/tree/at/all"));
    assert!(t.index.is_empty() && t.shared == ["hookrun.sh"]);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it.
#[test]
fn the_held_suite_is_held_to_the_scripts_and_the_makefile_not_to_other_suites() {
    // its suite copies scripts/ whole into its fixtures and the Makefile beside them, and reads no other suite, so an edit of another
    // suite must not move its key and leave it unrun at the correctness tier
    let root = tree("held");
    put(
        &root,
        "tests/hooks/test-sync-with-main.sh",
        ". \"$HERE/hookrun.sh\"\n",
    );
    let t = Tree::at(&root);
    let held = t.deps_for("sync-with-main.sh");
    assert!(
        names(&held, "hm_mention.py") && names(&held, "gate-stamp.py") && names(&held, "Makefile")
    );
    assert!(
        names(&held, "sync-with-main.sh")
            && names(&held, "test-sync-with-main.sh")
            && names(&held, "hookrun.sh")
    );
    assert!(!names(&held, "test-a-hooks.sh") && !names(&held, "rusty-hooks.sh"));
    let before = t.key_for("sync-with-main.sh");
    put(
        &root,
        "tests/hooks/test-a-hooks.sh",
        "\"$HERE/a-hooks.sh\" pretool again\n",
    );
    assert_eq!(Tree::at(&root).key_for("sync-with-main.sh"), before);
    put(&root, "scripts/notes.txt", "a scripts file\n");
    assert_ne!(Tree::at(&root).key_for("sync-with-main.sh"), before);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
#[test]
fn a_guards_key_paths_are_its_shell_sources_and_its_shards() {
    // the correctness tier selects a suite whose key's shell sources changed
    let root = tree("paths");
    put(
        &root,
        "tests/hooks/test-split.1.sh",
        "\"$HERE/../../scripts/hooks/lib/guardlog.sh\"\n",
    );
    put(&root, "tests/hooks/test-split.2.sh", "echo\n");
    put(&root, "scripts/hooks/split.sh", "echo\n");
    let t = Tree::at(&root);
    let paths = t.key_paths("split.sh");
    for p in [
        "scripts/hooks/split.sh",
        "tests/hooks/test-split.1.sh",
        "tests/hooks/test-split.2.sh",
        "scripts/hooks/lib/guardlog.sh",
        "scripts/hooks/lib/hm_shape.py",
    ] {
        assert!(paths.iter().any(|q| q == p), "{p}");
    }
    assert!(!paths.iter().any(|q| q.starts_with("rust/")));
    assert!(t
        .key_paths("a-hooks.sh")
        .iter()
        .any(|q| q == "scripts/hooks/lib/guardlog.sh"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.derived_from_code.
#[test]
fn a_file_of_the_real_tree_a_suite_reads_by_here_is_in_its_key() {
    // test-sync-with-main.sh copies `$HERE/../../.tooling/affects.json` into a fixture: outside the index, it must still move the key, or
    // an edit of it leaves the suite unrun (the suite reads git, so no trace holds it either)
    let root = tree("real-reads");
    put(
        &root,
        "tests/hooks/test-sync-with-main.sh",
        "cp \"$HERE/../../.tooling/affects.json\" .tooling/\ncp -r \"$HERE/../../scripts/.\" scripts/\n",
    );
    put(&root, ".tooling/affects.json", "{}\n");
    put(
        &root,
        "tests/hooks/test-a-hooks.sh",
        "\"$HERE/a-hooks.sh\" pretool\ncp \"$HERE/../../.claude/workflows/w.js\" x/\n# cp \"$HERE/../../docs/said.md\"\n",
    );
    put(&root, ".claude/workflows/w.js", "x\n");
    let t = Tree::at(&root);
    let held = t.deps_for("sync-with-main.sh");
    assert!(names(&held, ".tooling/affects.json") && !names(&held, "scripts"));
    let a = t.deps_for("a-hooks.sh");
    assert!(names(&a, ".claude/workflows/w.js") && !names(&a, "docs/said.md"));
    assert!(t
        .key_paths("sync-with-main.sh")
        .iter()
        .any(|p| p == ".tooling/affects.json"));
    let changed = strings(&[".tooling/affects.json"]);
    let selected = super::own::select(&t, &changed, &strings(&["sync-with-main.sh", "a-hooks.sh"]));
    assert_eq!(selected, ["sync-with-main.sh"]);
    let listed = answer(&t, &strings(&["--deps", "sync-with-main.sh"])).stdout;
    assert!(listed
        .split_whitespace()
        .any(|p| p == ".tooling/affects.json"));
    let before = t.key_for("sync-with-main.sh");
    put(&root, ".tooling/affects.json", "{\"hamlet\": 1}\n");
    assert_ne!(Tree::at(&root).key_for("sync-with-main.sh"), before);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.doubt_runs_it.
#[test]
fn the_held_suite_holds_every_file_of_the_scripts_it_copies() {
    // its suite copies scripts/ whole, and the gate it runs there reads rust/gate/crates/checks/tool-registry.json; the index holds only scripts' .sh,
    // .py and .txt files, so the registry and the extensionless hook launcher must be held besides
    let root = tree("held-all");
    put(&root, "rust/gate/crates/checks/tool-registry.json", "{}\n");
    put(&root, "scripts/hooks/karo-hook", "#!/bin/sh\n");
    put(&root, "scripts/hooks/lib/__pycache__/x.pyc", "stale\n");
    let t = Tree::at(&root);
    let held = t.deps_for("sync-with-main.sh");
    assert!(
        names(&held, "rust/gate/crates/checks/tool-registry.json")
            && names(&held, "scripts/hooks/karo-hook")
    );
    assert!(!held.iter().any(|d| d.contains("__pycache__")));
    assert!(!names(
        &t.deps_for("a-hooks.sh"),
        "rust/gate/crates/checks/tool-registry.json"
    ));
    let before = t.key_for("sync-with-main.sh");
    put(
        &root,
        "rust/gate/crates/checks/tool-registry.json",
        "{\"x\": 1}\n",
    );
    assert_ne!(Tree::at(&root).key_for("sync-with-main.sh"), before);
}

// Would catch a check that stayed green over a derivation that lost a suite's reads, or held a small suite to the whole tree.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.derivation_tested.
#[test]
fn the_check_is_green_on_a_tree_followed_as_it_is_read_and_names_each_rule_that_fails() {
    let check = |root: &Path| answer(&Tree::at(root), &strings(&["--check"]));
    let bare = karo_os::tempdir::TempDir::new("guard-deps-check-bare");
    let said = check(&bare);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    for part in [
        "sync-with-main.sh: its dependencies do not hold .tooling/affects.json",
        "sync-with-main.sh: it is held to 2 files",
        "claims-gate.sh: its dependencies do not hold guardlog.sh",
        "claims-gate.sh: it is held to 2 of the 0 files indexed",
        "test-karo-gate.6.sh: it is held to",
        "karo-guard.sh: its suite drives the guard and is keyed by none",
        "the most widely shared helper: 0 of the 0 suites reach it",
        "guardlog.sh: 0 of the 0 suites reach it",
    ] {
        assert!(said.stderr.contains(part), "{part}: {}", said.stderr);
    }
    let root = tree("check");
    for n in 0..20 {
        put(&root, &format!("scripts/pages/p{n}.sh"), "echo\n");
    }
    for (file, text) in [
        ("scripts/gates/karo-gate.sh", "echo\n"),
        ("rust/gate/crates/checks/tool-registry.json", "{}\n"),
        (".tooling/affects.json", "{}\n"),
        (
            "tests/hooks/test-sync-with-main.sh",
            "cp \"$HERE/../../.tooling/affects.json\" x/\n",
        ),
        ("scripts/gates/claims-gate.sh", ". \"$X/lib/guardlog.sh\"\n"),
        ("scripts/hooks/record-edit-hooks.sh", ". lib/guardlog.sh\n"),
        ("tests/hooks/test-record-edit-hooks.sh", "echo\n"),
        ("scripts/hooks/karo-guard.sh", "exec karo-guard \"$@\"\n"),
    ] {
        put(&root, file, text);
    }
    let said = check(&root);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(said.stdout.starts_with("deps --check: the "));
    // a file that no index names is a helper no suite is followed through
    let mut lost = Tree::at(&root);
    lost.shared.retain(|s| s != "guardlog.sh");
    let named = super::check::problems(&lost).join("\n");
    assert!(named.contains("scripts/hooks/lib/guardlog.sh: no helper"));
}

// Would catch a floor held over a roster of one guard, where a derivation that reaches almost no suite passes.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.derivation_tested.
#[test]
fn a_shared_helper_that_reaches_too_few_of_the_suites_is_named() {
    let floors = |root: &Path| {
        let mut said = super::check::problems(&Tree::at(root));
        said.retain(|p| p.contains("suites reach it"));
        said.join("\n")
    };
    // a-hooks and make-hooks have suites, and a-hooks alone reaches guardlog.sh
    let root = tree("floor");
    let said = floors(&root);
    let widest =
        "the most widely shared helper: 1 of the 2 suites reach it, under the floor of 75 in 100";
    assert!(said.starts_with(widest), "{said}");
    assert!(!said.contains("guardlog.sh: "), "{said}");
    // a suite that reaches it through another helper alone counts, and a split one counts once
    put(&root, "scripts/hooks/make-hooks.sh", ". guardlog.sh\n");
    put(&root, "scripts/hooks/lib/between.sh", ". guardlog.sh\n");
    put(&root, "tests/hooks/test-split-hooks.1.sh", ". between.sh\n");
    put(&root, "tests/hooks/test-split-hooks.2.sh", "echo\n");
    assert_eq!(floors(&root), "");
    // the same suites with that helper followed no further, among more that reach nothing
    put(&root, "scripts/hooks/lib/between.sh", "# guardlog.sh\n");
    for n in 0..4 {
        put(
            &root,
            &format!("tests/hooks/test-far{n}-hooks.sh"),
            "echo\n",
        );
    }
    let said = floors(&root);
    let log = "guardlog.sh: 2 of the 7 suites reach it, under the floor of 33 in 100";
    assert!(said.contains(log), "{said}");
}
