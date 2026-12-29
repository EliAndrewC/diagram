// Each form of a dependency on the guard refused, each form that is not one passed.

use super::keys::keys;
use super::{cli, guard_lines, shared_path, uncommented};

fn put(dir: &std::path::Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// Asserts GUARD_CRATE_NOT_DEPENDED_ON.no_dependent.
#[test]
fn every_form_of_a_dependency_on_the_guard_is_found() {
    for (text, lines) in [
        (
            "[dependencies]\nkaro_guard = { path = \"../guard\" }\n",
            vec![2],
        ),
        (
            "[dev-dependencies]\nkaro-guard = { path = \"../guard\" }\n",
            vec![2],
        ),
        (
            "[target.'cfg(target_os = \"a.b\")'.dependencies]\nkaro_guard.path = \"../guard\"\n",
            vec![2],
        ),
        (
            "[build-dependencies.karo_guard]\npath = \"../guard\"\n",
            vec![1],
        ),
        (
            "[dependencies]\nhooks = { package = \"karo_guard\", path = \"../guard\" }\n",
            vec![2],
        ),
        (
            "[dependencies.hooks]\npackage = 'karo_guard'\npath = \"../guard\"\n",
            vec![2],
        ),
        (
            "[workspace.dependencies]\n\"karo_guard\" = { path = \"guard\" }\n",
            vec![2],
        ),
        (
            "[dependencies]\nkaro_guard = { path = \"../gu#ard\" } # kept\n",
            vec![2],
        ),
        // a family of the guard's: a hook edit rebuilds a dependent of one as it would a dependent of the whole guard
        (
            "[dependencies]\nkaro_guard_session = { path = \"../guard/session\" }\n",
            vec![2],
        ),
        (
            "[dependencies]\nhooks = { package = \"karo-guard-run-state\", path = \"../guard/run_state\" }\n",
            vec![2],
        ),
        (
            "[dependencies]\nkaro_guard_upkeep = { path = \"../guard/upkeep\" }\n",
            vec![2],
        ),
        (
            "[dependencies]\nhooks = { package = \"karo-guard-command-rules\", path = \"../guard/command_rules\" }\n",
            vec![2],
        ),
        (
            "[dependencies]\nkaro_guard_builders = { path = \"../guard/builders\" }\n",
            vec![2],
        ),
        (
            "[dependencies]\nhooks = { package = \"karo-guard-questions\", path = \"../guard/questions\" }\n",
            vec![2],
        ),
        // a dotted key outside its table's header
        (
            "dependencies.karo_guard = { path = \"../guard\" }\n",
            vec![1],
        ),
        (
            "dev-dependencies.karo_guard.path = \"../guard\"\ndev-dependencies.karo_guard.optional = true\n",
            vec![1],
        ),
        (
            "[workspace]\ndependencies.hooks.package = \"karo-guard\"\n",
            vec![2],
        ),
        (
            "[target.'cfg(unix)']\ndependencies.karo_guard_session.path = \"../guard/session\"\n",
            vec![2],
        ),
        // an inline table, on one line and over several
        (
            "dependencies = { serde = \"1\", karo_guard = { path = \"../guard\" }, h = { package = \"karo_guard\" } }\n",
            vec![1],
        ),
        (
            "build-dependencies = {\n  serde = \"1\", # one\n  hooks = { path = \"../guard\", package = \"karo_guard\" },\n}\n",
            vec![3],
        ),
        (
            "target = { 'cfg(unix)' = { dependencies = { karo_guard = { path = \"../guard\" } } } }\n",
            vec![1],
        ),
        // a quoted `package`, and a dependency's table over several lines
        (
            "[dependencies]\nhooks = { \"package\" = \"karo_guard\", path = \"../guard\" }\n",
            vec![2],
        ),
        (
            "[dependencies.hooks]\npath = \"../guard\"\n'package' = \"karo_guard\"\n",
            vec![3],
        ),
        (
            "[dependencies]\nhooks = { features = [\n  \"a\",\n], package = \"\"\"karo_guard\"\"\" }\n",
            vec![4],
        ),
    ] {
        assert_eq!(guard_lines(text), lines, "{text}");
    }
}

// Asserts GUARD_CRATE_NOT_DEPENDED_ON.no_dependent.
#[test]
fn a_name_a_comment_a_feature_or_another_crate_is_no_dependency() {
    for text in [
        "[package]\nname = \"karo_guard\"\n\n[lib]\nname = \"karo_guard\"\n\n[[bin]]\nname = \"karo-guard\"\n",
        "# the guard (`karo-guard`) depends on it\n[dependencies]\n# karo_guard = { path = \"../guard\" }\nserde = \"1\" # not karo_guard\n",
        "[features]\nkaro_guard = []\n",
        "[dependencies]\nkaro_base = { path = \"../guard/shared/base\" }\n\n[dependencies.serde]\nversion = \"1\"\n",
        "[dependencies]\nnote = \"a#b\"\n",
        "[package]\ndescription = \"\"\"\n[dependencies]\nkaro_guard = 1\n\"\"\"\n",
        "[features]\nx = [\"karo_guard\"]\n[package.metadata]\npackage = \"karo_guard\"\n",
    ] {
        assert!(guard_lines(text).is_empty(), "{text}");
    }
}

#[test]
fn a_header_opens_its_section_and_a_comment_stops_outside_a_string() {
    let read = |text: &str| {
        let of = |k: super::keys::Key| (k.path.join("/"), k.value, k.line);
        keys(text).into_iter().map(of).collect::<Vec<_>>()
    };
    let key = |path: &str, value: &str, line| (path.to_owned(), value.to_owned(), line);
    assert_eq!(
        read("top = 1 # [no]\n[[bin]] # one\nname = \"a\\\"#b\"\n[ a . 'b.c' ]\nd = ''\ne = [{ f = 'g\\' }, 2]\n"),
        [
            key("top", "", 1),
            key("bin", "", 2),
            key("bin/name", "a\\\"#b", 3),
            key("a/b.c", "", 4),
            key("a/b.c/d", "", 5),
            key("a/b.c/e", "", 6),
            key("a/b.c/e/f", "g\\", 6),
        ]
    );
    // no TOML: read to its end all the same
    for text in [
        "= }", "]]", "a = [", "a = { b", "a = \"b", "[a", "}\n}", "a = ]", "a = [}",
    ] {
        assert!(!read(text).is_empty(), "{text}");
    }
    assert_eq!(uncommented("a = 'b#c' # d"), "a = 'b#c' ");
    assert_eq!(uncommented("a = \"b\""), "a = \"b\"");
}

// Asserts GUARD_CRATE_NOT_DEPENDED_ON.shared_crate_instead.
#[test]
fn the_shared_path_is_named_from_the_crate() {
    assert_eq!(
        shared_path(std::path::Path::new("rust/gate/crates/x/Cargo.toml")),
        "../../../guard/shared"
    );
    assert_eq!(
        shared_path(std::path::Path::new("rust/building_maps/Cargo.toml")),
        "../guard/shared"
    );
    assert_eq!(
        shared_path(std::path::Path::new("rust/Cargo.toml")),
        "guard/shared"
    );
}

// Asserts GUARD_CRATE_NOT_DEPENDED_ON.guard_exempt.
// Asserts GUARD_CRATE_NOT_DEPENDED_ON.every_manifest_read.
// Asserts GUARD_CRATE_NOT_DEPENDED_ON.no_dependent.
#[test]
fn the_guard_itself_a_target_and_a_hidden_directory_are_passed_and_the_root_defaults() {
    let empty = super::super::scratch("guard-deps-empty");
    assert!(cli(&[], &empty).stdout.contains("(0 manifests read)"));
    let tree = super::super::scratch("guard-deps-walk");
    let named = "[dev-dependencies]\nkaro_guard = { path = \".\", features = [\"x\"] }\n";
    put(&tree, "rust/guard/Cargo.toml", named);
    // the guard's own families build on each other, and the guard on them
    let family = "[dependencies]\nkaro_guard_run_state = { path = \"../run_state\" }\n";
    put(&tree, "rust/guard/session/Cargo.toml", family);
    put(&tree, "rust/guard/command_rules/Cargo.toml", family);
    put(&tree, "rust/guard/builders/Cargo.toml", family);
    put(&tree, "rust/target/debug/x/Cargo.toml", named);
    put(&tree, "rust/.hidden/Cargo.toml", named);
    put(
        &tree,
        "rust/building_maps/Cargo.toml",
        "[package]\nname = \"l7r_building_maps\"\n",
    );
    put(&tree, "rust/building_maps/notes.txt", "karo_guard = 1\n");
    let passed = cli(&[], &tree);
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    assert!(
        passed.stdout.contains("(5 manifests read)"),
        "{}",
        passed.stdout
    );
    put(
        &tree,
        "rust/Cargo.toml",
        "[workspace.dependencies]\nkaro_guard = { path = \"guard\" }\n",
    );
    let refused = cli(&[], &tree);
    assert!(
        refused.code == 1
            && refused
                .stderr
                .contains("rust/Cargo.toml:2: names karo_guard")
            && refused.stderr.contains("path = \"guard/shared/base\""),
        "{}",
        refused.stderr
    );
}
