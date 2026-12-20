// The root's helpers, a scratch tree's removal, a filing's lost ids and the fixtures' own registry and hook, each by this crate's
// tests (497 T92 r672: the split left them reached only from the crates above).

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use crate::testkit::{coordinator, has, hook, repo, TASKS};

const TASKS_MD: &str = "specs/451-x/tasks.md";

// Catches a helper that loses a failure's words or the landing's default target.
#[test]
fn the_root_s_helpers_say_what_git_said_and_the_default_target() {
    let (_dir, root) = repo("base-helpers");
    assert_eq!(crate::io("no such file"), "no such file");
    assert_eq!(crate::name_of(&root), "repo");
    assert_eq!(crate::name_of(Path::new("/")), "");
    assert_eq!(
        crate::run_target(Path::new("/no/such/proc"), 1),
        crate::LAND
    );
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(crate::must(&root, &["rev-parse", "HEAD"]), Ok(head));
    let bad = crate::must(&root, &["rev-parse", "--verify", "no-such-ref"]).unwrap_err();
    has(&bad, "git rev-parse --verify no-such-ref failed in ");
    let common = crate::common_dir(&root).unwrap();
    assert_eq!(common, std::fs::canonicalize(root.join(".git")).unwrap());
    let outside = root.parent().unwrap().join("plain");
    std::fs::create_dir_all(&outside).unwrap();
    has(
        &crate::common_dir(&outside).unwrap_err(),
        "is no git tree: ",
    );
}

// Catches a scratch tree removed without its build directory, or left standing.
#[test]
fn a_scratch_tree_goes_with_its_build_directory() {
    let (dir, root) = repo("base-scratch");
    let at = dir.join(format!("l7r-scratch-t92-{}", std::process::id()));
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &at.to_string_lossy()],
    );
    let bin = l7r_base::tool::gate_binary_in(&at.join("scripts/gates/l7r-gate.sh"), None).unwrap();
    let target = bin.parent().and_then(Path::parent).unwrap().to_path_buf();
    std::fs::create_dir_all(target.join("tool")).unwrap();
    crate::scratch_tree::gone(&root, &at);
    assert!(!at.exists());
    assert!(!target.exists());
    let listed = git(&root, &["worktree", "list"]);
    assert!(!listed.contains("l7r-scratch-t92"), "{listed}");
}

// Catches a filing's lay that takes off a task line both `develop` and the held filing hold unnamed, or one named that stays.
#[test]
fn a_task_line_both_sides_hold_and_the_lay_drops_is_named() {
    let (_dir, root) = repo("base-lost");
    let from = git(&root, &["rev-parse", "HEAD"]);
    put(&root, TASKS_MD, &TASKS.replace("- [ ] T9 nine\n", ""));
    git(&root, &["commit", "-qam", "T9 gone"]);
    let to = git(&root, &["rev-parse", "HEAD"]);
    let lost = crate::taken_ids::lost(&root, &from, &from, &to).unwrap();
    assert_eq!(lost, ["specs/451-x T9"]);
    // the held side lacking it, it is no loss
    assert!(crate::taken_ids::lost(&root, &from, &to, &to)
        .unwrap()
        .is_empty());
}

// Catches a spared staged path still counted as a commit somebody began, or every git a step asks not recorded.
#[test]
fn a_spared_staged_path_is_no_begun_commit_and_every_git_is_recorded() {
    let (_dir, root) = repo("base-sparing");
    put(&root, "rust/new.rs", "fn n() {}\n");
    git(&root, &["add", "rust/new.rs"]);
    let (all, asked) = crate::unfinished::asked(|| crate::unfinished::refusals(&root).unwrap());
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(!asked.is_empty());
    let spared = crate::unfinished::refusals_sparing(&root, &|p| p == "rust/new.rs").unwrap();
    assert!(spared.is_empty(), "{spared:?}");
}

// Catches the fixture's registry losing an entry it holds, or growing a second coordinator; and a hook that acts more than once.
#[test]
fn the_fixtures_registry_keeps_one_coordinator_and_a_hook_acts_once() {
    let (_dir, root) = repo("base-fixtures");
    coordinator(&root);
    coordinator(&root);
    let pool = l7r_base::builder_pool::read_all(&root.join(".git"));
    assert_eq!(pool.iter().filter(|t| t.coordinator()).count(), 1);
    hook(
        &root,
        "post-commit",
        "once",
        "echo acted >> \"$(git rev-parse --git-common-dir)/acted\"",
    );
    std::fs::write(root.join(".git/once"), "").unwrap();
    git(&root, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let acted = std::fs::read_to_string(root.join(".git/acted")).unwrap();
    assert_eq!(acted, "acted\n");
}
