// Which manifests are refused for naming the tests' git in memory, and what they are told.

use super::super::cli;
use super::lines;

// Catches a library that names it unseen, by an optional dependency, a rename or a build's, and a test's own naming refused.
// Asserts CRATE_SPLIT_BY_ITS_USERS.answers_named_by_tests.
#[test]
fn a_library_s_dependency_is_found_and_a_test_s_is_passed() {
    for (text, want) in [
        (
            "[dependencies]\nkaro_held_git = { path = \"../held_git\", optional = true }\n",
            vec![2],
        ),
        (
            "[dependencies.git]\npath = \"../held_git\"\npackage = \"karo-held-git\"\n",
            vec![3],
        ),
        (
            "[build-dependencies]\nkaro_held_git.path = \"../held_git\"\n",
            vec![2],
        ),
        (
            "[target.'cfg(unix)'.dependencies]\nkaro_held_git.path = \"../held_git\"\n",
            vec![2],
        ),
        (
            "[dev-dependencies]\nkaro_held_git = { path = \"../held_git\" }\n",
            vec![],
        ),
        (
            "[target.'cfg(unix)'.dev-dependencies]\nkaro_held_git.path = \"../held_git\"\n",
            vec![],
        ),
        (
            "[dependencies]\nkaro_git_seam = { path = \"../git_seam\" }\n",
            vec![],
        ),
        ("[package]\nname = \"karo_held_git\"\n", vec![]),
    ] {
        assert_eq!(lines(text), want, "{text}");
    }
}

// Catches a refusal that leaves out the line or what to name instead, one that hides the guard's own beside it, and a clean tree refused.
// Asserts CRATE_SPLIT_BY_ITS_USERS.answers_named_by_tests.
#[test]
fn a_tree_is_refused_by_its_line_and_told_the_seam() {
    let dir = karo_os::tempdir::TempDir::new("held-git-deps");
    let at = dir.path().join("rust/os");
    std::fs::create_dir_all(&at).unwrap();
    let put = |text: &str| std::fs::write(at.join("Cargo.toml"), text).unwrap();
    let ask = || cli(&[], dir.path());
    put("[dev-dependencies]\nkaro_held_git = { path = \"../held_git\" }\n");
    let said = ask();
    assert_eq!(said.code, 0);
    assert!(said
        .stdout
        .contains("no library on karo_held_git (1 manifests read)"));
    put("[dependencies]\nkaro_held_git = { path = \"../held_git\" }\n");
    let said = ask();
    assert_ne!(said.code, 0);
    let want = "guard-deps: rust/os/Cargo.toml:2: a library names karo_held_git";
    assert!(said.stderr.starts_with(want) && said.stderr.contains("name karo_git_seam here"));
    put("[dependencies]\nkaro_held_git.path = \"../held_git\"\nkaro_guard.path = \"../guard\"\n");
    let said = ask();
    assert!(
        said.stderr.starts_with(want) && said.stderr.contains("names karo_guard as a dependency")
    );
}
