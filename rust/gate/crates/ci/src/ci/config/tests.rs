//! The constants pinned, and where the secrets come from.

use super::super::fixtures::{put, scratch};
use std::path::{Path, PathBuf};

use super::{candidates, ini, load_from, load_secrets};

#[test]
fn the_ini_form_is_read_as_configparser_reads_it() {
    let parsed = ini("# a comment\n; another\n\n[aws]\nRegion = eu\nkey: v = w\nnot a pair\n");
    assert_eq!(parsed["aws"]["region"], "eu");
    assert_eq!(parsed["aws"]["key"], "v = w");
}

#[test]
fn the_tree_s_file_is_read_with_defaults_and_a_missing_one_names_every_place() {
    let dir = scratch("secrets");
    let place = [dir.join("development-secrets.ini")];
    let refused = load_from(&place).unwrap_err();
    assert!(
        refused.contains(&dir.display().to_string())
            && refused.contains("copy development-secrets.ini.example")
    );
    put(
        &dir,
        "development-secrets.ini",
        "[aws]\naccess_key_id = AK\n[github]\ncodebuild_pat = P\n",
    );
    assert_eq!(super::github_token(&dir).stdout, "P\n");
    assert_eq!(load_from(&place).unwrap().github_pat, "P");
}

#[test]
fn the_environment_s_file_comes_first_and_an_empty_one_is_none() {
    let dir = scratch("env");
    assert_eq!(
        candidates(&dir, Some(PathBuf::from("/x")))[0],
        PathBuf::from("/x")
    );
    assert_eq!(
        candidates(&dir, Some(PathBuf::new()))[0],
        dir.join("development-secrets.ini")
    );
}

#[test]
fn a_clone_finds_the_main_tree_s_file() {
    let main = scratch("main");
    put(
        &main,
        "development-secrets.ini",
        "[github]\ncodebuild_pat = main-token\n",
    );
    let clone = main.join(".clones/c");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    assert_eq!(load_secrets(&clone).unwrap().github_pat, "main-token");
    // a tree beside the clone (`<clone>-b1`) is its worktree, and finds the same file (463 T044)
    let b1 = main.join(".clones/c-b1");
    worktree(&clone.join(".git"), &b1, "c-b1");
    assert_eq!(load_secrets(&b1).unwrap().github_pat, "main-token");
}

/// A worktree at `tree` of the repository whose common directory is `common`, from the files alone, as git writes it.
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

/// 463 T044 (FR-008): in the develop branch layout every tree is `<checkout>/.worktrees/<role>`, and each finds the checkout's
/// file through the layout resolver, as a clone finds the mirror's today.
#[test]
fn a_worktree_of_the_develop_branch_layout_finds_the_checkout_s_file() {
    let dir = scratch("layout");
    let checkout = std::fs::canonicalize(&*dir).unwrap().join("diagram");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    put(
        &checkout,
        "development-secrets.ini",
        "[github]\ncodebuild_pat = checkout-token\n",
    );
    let coordinator = checkout.join(".worktrees/coordinator");
    worktree(&common, &coordinator, "coordinator");
    let entry = l7r_shared::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![l7r_shared::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_shared::builder_pool::write(&common, &[entry]).unwrap();
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    for tree in [&coordinator, &b1] {
        assert_eq!(load_secrets(tree).unwrap().github_pat, "checkout-token");
    }
    // the checkout itself looks in its own place once, not twice
    let places = candidates(&checkout, None);
    assert_eq!(
        places
            .iter()
            .filter(|p| **p == checkout.join("development-secrets.ini"))
            .count(),
        1
    );
}

#[test]
fn no_secrets_is_a_failure_with_its_reason() {
    assert_eq!(super::token_reply(Err("why".to_owned())).code, 1);
}

#[test]
fn a_file_with_neither_section_loads_empty_and_the_environment_comes_first_over_the_tree() {
    let dir = scratch("empty");
    put(&dir, "s.ini", "# nothing\n");
    let places = [dir.join("s.ini")];
    let s = load_from(&places).unwrap();
    assert_eq!(s.github_pat, "");
    put(
        &dir,
        "development-secrets.ini",
        "[github]\ncodebuild_pat = tree\n",
    );
    put(&dir, "first.ini", "[github]\ncodebuild_pat = env\n");
    assert_eq!(
        load_from(&candidates(&dir, Some(dir.join("first.ini"))))
            .unwrap()
            .github_pat,
        "env"
    );
}
