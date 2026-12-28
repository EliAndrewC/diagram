// The crates a `--own` run tests though none of their files changed: those naming a public item the change altered (`changed/callers.rs`).

use super::*;

// `a`'s items as the base holds them: a function, a type with a field, a method, a constant, and a function nobody names.
const BASE: &str = "pub fn closes(x: u8) -> bool {\n    x > 1\n}\n\npub struct Ask {\n    pub tree: u8,\n}\n\nimpl Ask {\n    pub fn told(&self) -> u8 {\n        1\n    }\n}\n\npub const CAP: u8 = 3;\n\npub fn lonely() {}\n";

// The crates tested once `a` turns from [`BASE`] to `now`, `b` holding `caller`.
fn tested(caller: &str, now: &str) -> (Vec<String>, String) {
    let (root, world) = based("callers");
    std::fs::write(root.join("rust/a/src/lib.rs"), BASE).unwrap();
    std::fs::write(root.join("rust/b/src/lib.rs"), caller).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "items"]);
    git(&root, &["branch", "-f", "base"]);
    std::fs::write(root.join("rust/a/src/lib.rs"), now).unwrap();
    git(&root, &["commit", "-qam", "a moved"]);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    (ran(&world, 0), done.stdout)
}

// The breaks of 2026-12-26 in small: a function whose body moved (r733, r734), a type that lost a field (r731) or won one (check-4183).
// Catches a caller left to whichever later change touches it.
// Asserts CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion.
#[test]
fn a_crate_naming_an_altered_item_is_tested_with_the_change() {
    for (caller, from, to) in [
        ("fn f() { pkg_a::closes(2); }\n", "x > 1", "x > 2"),
        ("use pkg_a::{closes, CAP};\n", "x > 1", "x > 2"),
        ("use pkg_a::{closes, CAP};\n", "u8 = 3", "u8 = 4"),
        ("fn f(x: pkg_a::Ask) {}\n", "    pub tree: u8,\n", ""),
        (
            "fn f(x: pkg_a::Ask) {}\n",
            "tree: u8,",
            "tree: u8, pub rule: u8,",
        ),
        ("fn f() { Ask::told(x); }\n", "        1\n", "        2\n"),
        // a method by a value, its signature moved, in a file naming its type
        (
            "fn f(x: &Ask) { x.told(); }\n",
            "told(&self)",
            "told(&self, y: u8)",
        ),
        ("fn f() { pkg_a::lonely(); }\n", "pub fn lonely() {}\n", ""),
    ] {
        assert!(BASE.contains(from), "{from}");
        let (ran, said) = tested(caller, &BASE.replacen(from, to, 1));
        assert_eq!(ran, ["a", "b"], "{caller}{said}");
        assert!(said.contains("rust-checks: test RUST_OWN=base: 1 crate(s) built on them name a public item the change altered and are tested too (S1991) - rust/b\n"), "{said}");
    }
}

// Catches a pick so wide that a promotion tests every crate built on a changed one again.
// Asserts CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn a_crate_naming_nothing_altered_waits_for_validation() {
    for (caller, from, to) in [
        // another item moved
        ("fn f() { pkg_a::closes(2); }\n", "u8 = 3", "u8 = 4"),
        // its own function of that name, a word in a string or a comment, another crate's import
        ("fn closes() {}\nfn f() { closes(); }\n", "x > 1", "x > 2"),
        (
            "// pkg_a::closes\nconst S: &str = \"pkg_a::closes\";\n",
            "x > 1",
            "x > 2",
        ),
        ("use other::closes;\n", "x > 1", "x > 2"),
        // a method's body alone, met by a value
        (
            "fn f(x: &Ask) { x.told(); }\n",
            "        1\n",
            "        2\n",
        ),
        // a comment inside the item, and an item that is new
        (
            "fn f() { pkg_a::closes(2); }\n",
            "    x > 1",
            "    // why\n    x > 1",
        ),
        (
            "fn f() { pkg_a::closes(2); }\n",
            "pub fn lonely",
            "pub fn fresh() {}\n\npub fn lonely",
        ),
    ] {
        assert!(BASE.contains(from), "{from}");
        let (ran, said) = tested(caller, &BASE.replacen(from, to, 1));
        assert!(!ran.contains(&"b".to_owned()), "{caller}{said}");
        assert!(!said.contains("tested too"), "{said}");
    }
}

// A module's file is named by its own name, a folder's `mod.rs` by its folder's, and a test module's items by nobody.
// Asserts CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion.
#[test]
fn an_item_is_named_through_the_module_that_holds_it() {
    for (file, named, tested) in [
        ("closing.rs", "mod closing;", true),
        ("closing/mod.rs", "mod closing;", true),
        (
            "closing/tests.rs",
            "mod closing {\n    mod tests;\n}",
            false,
        ),
        ("other.rs", "mod other;", false),
    ] {
        let (root, world) = based("callers-module");
        let path = root.join("rust/a/src").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "pub fn held() -> u8 {\n    1\n}\n").unwrap();
        let lib = root.join("rust/a/src/lib.rs");
        let was = std::fs::read_to_string(&lib).unwrap();
        std::fs::write(&lib, format!("{was}{named}\n")).unwrap();
        std::fs::write(
            root.join("rust/b/src/lib.rs"),
            "fn f() { closing::held(); }\n",
        )
        .unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "module"]);
        git(&root, &["branch", "-f", "base"]);
        std::fs::write(&path, "pub fn held() -> u8 {\n    2\n}\n").unwrap();
        let done = answer(&world, "test", &[], false);
        assert_eq!(done.code, 0, "{}", done.stderr);
        assert_eq!(
            ran(&world, 0).contains(&"b".to_owned()),
            tested,
            "{file}: {}",
            done.stdout
        );
    }
}
