// `make layout-move STEP=trees` and `make layout-restore STEP=trees` on a scratch world: the move refused, nothing written, while
// a precondition does not stand; on a ready world the move and then the restore, each tree made at `origin/main` and named free
// in the checkout's registry, then removed with its cache and its entry; each run's `layout` line; and the restore refused,
// nothing removed, over a tree not empty, a held entry or the cutover's.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_text::builder_pool::{self, Tree};

use super::super::tests::{files, has, ready};
use super::super::ROLES;
use crate::builder_tree::run;
use crate::told::world;
use crate::world::{env, words};

fn layout(root: &Path, dir: &Path, verb: &str, step: &str) -> karo_gate_core::Reply {
    run(&words(&["layout", verb, step]), root, &env(dir))
}

// The `layout` lines of the lane's log under `root`'s common directory.
fn layout_lines(root: &Path) -> Vec<serde_json::Value> {
    let text = std::fs::read_to_string(root.join(".git/karo-lane/lane.jsonl")).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["event"] == "layout")
        .collect()
}

fn worktrees(root: &Path) -> usize {
    git(root, &["worktree", "list", "--porcelain"])
        .lines()
        .filter(|l| l.starts_with("worktree "))
        .count()
}

#[test]
fn a_move_with_a_precondition_not_standing_is_refused_and_writes_nothing() {
    let (dir, root) = world("layout-move-bare");
    let before = files(&dir);
    let r = layout(&root, &dir, "move", "trees");
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &[
            "layout-move: refused - nothing written: step trees (463 step 7) waits on 3 preconditions",
            "  - origin/main's .gitignore has no `.worktrees/` line - 463 T069 (unit S1)",
            "  - 463 T013 (unit H3",
            "missing: coordinator, b1",
        ],
    );
    assert!(r.stdout.is_empty(), "{}", r.stdout);
    assert_eq!(files(&dir), before);
}

#[test]
fn the_move_and_its_restore_make_and_remove_the_trees_on_the_same_world() {
    let (dir, root) = world("layout-move-trip");
    ready(&root);
    let e = env(&dir);
    let common = root.join(".git");
    // a tree the registry names already (a builder's) - kept through both runs
    let other = Tree {
        tree: dir.join("repo-b1"),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, std::slice::from_ref(&other)).unwrap();
    let main = git(&root, &["rev-parse", "origin/main"]);
    let main = main.trim();

    let r = layout(&root, &dir, "move", "trees");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    assert!(r.stderr.is_empty(), "{}", r.stderr);
    for role in ROLES {
        let at = root.join(".worktrees").join(role);
        assert_eq!(git(&at, &["rev-parse", "HEAD"]).trim(), main, "{role}");
        // detached: no branch checked out
        assert!(git(&at, &["branch", "--show-current"]).trim().is_empty());
        let made = format!(
            "layout-move: made {}, detached at origin/main",
            at.display()
        );
        has(&r.stdout, &[&made]);
    }
    has(
        &r.stdout,
        &[
            "layout-move: 11 trees named FREE in",
            "a `layout` line written on the lane's log",
        ],
    );
    let trees = builder_pool::read_all(&common);
    assert_eq!(trees.len(), 12);
    assert_eq!(trees[0], other);
    for t in &trees[1..] {
        // free, with no reserved holder; a tree with a tool's role is reserved by its name alone, a builder's `b<N>` is not
        let builder = t
            .tree
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with('b');
        assert!(t.free() && t.reserved() != builder, "{t:?}");
        assert_eq!(t.since, e.now);
    }
    // the tools still read the old layout: no coordinator entry
    assert!(!trees.iter().any(Tree::coordinator));
    let lines = layout_lines(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["verb"], "move");
    assert_eq!(lines[0]["step"], "trees");
    assert_eq!(lines[0]["made"].as_array().unwrap().len(), 11);
    // the check is clean after the move, each tree left
    let check = layout(&root, &dir, "check", "trees");
    assert_eq!(check.code, 0, "{}", check.stdout);

    // again: every tree left, nothing named twice
    let again = layout(&root, &dir, "move", "");
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
    has(
        &again.stdout,
        &[
            "stands already - left as it is",
            "layout-move: 0 trees named FREE",
        ],
    );
    assert_eq!(builder_pool::read_all(&common).len(), 12);
    assert_eq!(layout_lines(&root).len(), 2);

    // a warmed cache of one tree, a link to the external drive, removed with it and its folder there; another tree's cache kept
    // Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
    let outside = dir.join("ext/builds/b1");
    std::fs::create_dir_all(outside.join("debug")).unwrap();
    std::fs::create_dir_all(&e.cache).unwrap();
    std::os::unix::fs::symlink(&outside, e.cache.join("b1")).unwrap();
    std::fs::create_dir_all(e.cache.join("repo-b1")).unwrap();
    let back = layout(&root, &dir, "restore", "trees");
    assert_eq!(back.code, 0, "{}{}", back.stdout, back.stderr);
    assert!(back.stderr.is_empty(), "{}", back.stderr);
    for role in ROLES {
        assert!(!root.join(".worktrees").join(role).exists(), "{role}");
    }
    assert_eq!(worktrees(&root), 1);
    assert!(!e.cache.join("b1").is_symlink() && !outside.exists());
    assert!(e.cache.join("repo-b1").exists());
    has(
        &back.stdout,
        &[
            "layout-restore: removed its build cache",
            "layout-restore: 11 entries dropped from",
        ],
    );
    assert_eq!(builder_pool::read_all(&common), vec![other]);
    let lines = layout_lines(&root);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[2]["verb"], "restore");
    assert_eq!(lines[2]["removed"].as_array().unwrap().len(), 11);
}

#[test]
fn a_restore_is_refused_and_removes_nothing_over_a_tree_not_empty_or_a_held_entry() {
    let (dir, root) = world("layout-restore-held");
    ready(&root);
    let common = root.join(".git");
    assert_eq!(layout(&root, &dir, "move", "trees").code, 0);
    let b2 = root.join(".worktrees/b2");
    put(&b2, "work.txt", "a builder's\n");
    let mut trees = builder_pool::read_all(&common);
    let b3 = root.join(".worktrees/b3");
    let entry = trees.iter_mut().find(|t| t.tree == b3).unwrap();
    entry.feature = "9001".to_owned();
    entry.tasks = vec!["T02".to_owned()];
    builder_pool::write(&common, &trees).unwrap();
    let before = files(&dir);
    let r = layout(&root, &dir, "restore", "trees");
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    let dirty = format!("{} holds 1 path (git status --porcelain)", b2.display());
    let held = format!("{} is held by 9001 T02", b3.display());
    has(
        &r.stderr,
        &[
            "layout-restore: refused - nothing removed: 2 grounds hold",
            &dirty,
            &held,
        ],
    );
    assert_eq!(files(&dir), before);
    assert_eq!(worktrees(&root), 12);
}

#[test]
fn a_restore_after_the_cutover_is_refused() {
    let (dir, root) = world("layout-restore-cutover");
    let common = root.join(".git");
    let coordinator = Tree {
        tree: root.join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[coordinator]).unwrap();
    let r = layout(&root, &dir, "restore", "trees");
    assert_eq!(r.code, 2, "{}", r.stderr);
    has(
        &r.stderr,
        &[
            "2 grounds hold",
            "holds the coordinator's entry",
            "the cutover (step 8) has run - undo it first",
            "is held by coordinator",
        ],
    );
}

#[test]
fn a_restore_of_a_world_never_moved_removes_nothing_and_leaves_a_stranger() {
    let (dir, root) = world("layout-restore-none");
    let stranger = root.join(".worktrees/b4");
    std::fs::create_dir_all(&stranger).unwrap();
    // the stranger's namesake cache, and one of another registry entry's tree named like a role: no cache of the move's, both kept
    let e = env(&dir);
    std::fs::create_dir_all(e.cache.join("b4/debug")).unwrap();
    std::fs::create_dir_all(e.cache.join("check/debug")).unwrap();
    let theirs = Tree {
        tree: dir.join("elsewhere/check"),
        feature: "9001".to_owned(),
        tasks: vec!["T03".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&root.join(".git"), std::slice::from_ref(&theirs)).unwrap();
    let r = layout(&root, &dir, "restore", "trees");
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let left = format!("{} is no worktree of", stranger.display());
    has(&r.stdout, &[&left, "0 entries dropped"]);
    assert!(stranger.exists());
    assert!(e.cache.join("b4/debug").is_dir(), "{}", r.stdout);
    assert!(e.cache.join("check/debug").is_dir(), "{}", r.stdout);
    assert_eq!(builder_pool::read_all(&root.join(".git")), vec![theirs]);
    assert_eq!(layout_lines(&root)[0]["left"].as_array().unwrap().len(), 1);
}

#[test]
fn a_step_not_built_is_refused_by_the_move_and_the_restore() {
    let (dir, root) = world("layout-move-words");
    let cutover = layout(&root, &dir, "restore", "cutover");
    assert_eq!(cutover.code, 2);
    has(
        &cutover.stderr,
        &[
            "layout-restore: refused - nothing written",
            "names no cutover's clone",
        ],
    );
    let park = layout(&root, &dir, "restore", "park");
    assert_eq!(park.code, 2);
    has(
        &park.stderr,
        &[
            "layout-restore: refused - nothing written",
            "names no cutover's clone",
        ],
    );
    let odd = layout(&root, &dir, "restore", "sideways");
    assert_eq!(odd.code, 2);
    has(
        &odd.stderr,
        &["usage: karo-gate builder-tree layout check|move|restore"],
    );
}

#[test]
fn a_tree_git_cannot_make_stops_the_move_naming_the_restore() {
    let (dir, root) = world("layout-move-stops");
    ready(&root);
    // the coordinator's tree made already, then a dangling link at b1's place - no path to the check (`exists` follows it), one
    // to git: git cannot make b1 there, as root too, where a read-only directory would not stop it
    let parent = root.join(".worktrees");
    std::fs::create_dir_all(&parent).unwrap();
    git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &parent.join("coordinator").to_string_lossy(),
            "HEAD",
        ],
    );
    std::os::unix::fs::symlink(dir.join("nowhere"), parent.join("b1")).unwrap();
    let r = layout(&root, &dir, "move", "trees");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &[
            "layout-move: STOPPED - git worktree add could not make",
            "make layout-restore STEP=trees removes them",
        ],
    );
    has(
        &r.stdout,
        &[
            "coordinator stands already - left as it is",
            "1 tree named FREE",
        ],
    );
    let line = &layout_lines(&root)[0];
    assert!(line["failed"].is_string(), "{line}");
}

#[test]
fn a_move_whose_registry_and_log_cannot_be_written_says_so_and_fails() {
    let (dir, root) = world("layout-move-unwritten");
    ready(&root);
    let common = root.join(".git");
    // a directory where the registry's temporary file goes, and the lane's directory a file: neither written, as root too
    std::fs::create_dir_all(common.join(format!("{}.tmp", builder_pool::FILE))).unwrap();
    std::fs::write(common.join("karo-lane"), "not a directory\n").unwrap();
    let r = layout(&root, &dir, "move", "trees");
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    has(
        &r.stderr,
        &["layout-move: the registry could NOT be written"],
    );
    has(&r.stdout, &["the `layout` line could NOT be written"]);
    let park = layout(&root, &dir, "move", "park");
    assert_eq!(park.code, 2);
    has(
        &park.stderr,
        &[
            "layout-move: refused - nothing written",
            "step park (463 step 12)",
            "names no cutover's clone",
        ],
    );
}

#[test]
fn a_restore_is_refused_over_a_tree_git_cannot_read() {
    let (dir, root) = world("layout-restore-unread");
    ready(&root);
    assert_eq!(layout(&root, &dir, "move", "trees").code, 0);
    let b2 = root.join(".worktrees/b2");
    std::fs::write(b2.join(".git"), "gitdir: /nowhere/at/all\n").unwrap();
    let r = layout(&root, &dir, "restore", "trees");
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    let unread = format!("{}: git status could not read it", b2.display());
    has(
        &r.stderr,
        &["layout-restore: refused - nothing removed", &unread],
    );
}

#[test]
fn a_restore_git_cannot_finish_says_each_failure_and_removes_the_rest() {
    use std::os::unix::fs::PermissionsExt as _;
    let (dir, root) = world("layout-restore-fails");
    ready(&root);
    let e = env(&dir);
    let common = root.join(".git");
    assert_eq!(layout(&root, &dir, "move", "trees").code, 0);
    // b1 locked: git worktree remove, unforced, refuses it
    let b1 = root.join(".worktrees/b1");
    git(&root, &["worktree", "lock", &b1.to_string_lossy()]);
    // b2's cache holds a directory it may not empty (a permission: root would remove it)
    let sealed = e.cache.join("b2/sealed");
    put(&sealed, "x", "cached\n");
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o555)).unwrap();
    std::fs::create_dir_all(common.join(format!("{}.tmp", builder_pool::FILE))).unwrap();
    let r = layout(&root, &dir, "restore", "trees");
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
    let locked = format!(
        "layout-restore: git worktree remove {} failed: ",
        b1.display()
    );
    has(
        &r.stderr,
        &[&locked, "layout-restore: the registry could NOT be written"],
    );
    assert!(b1.exists() && !root.join(".worktrees/b2").exists());
    let root_uid = std::fs::metadata("/proc/self")
        .map(|m| std::os::unix::fs::MetadataExt::uid(&m) == 0)
        .unwrap_or(false);
    if !root_uid {
        let cache = format!(
            "layout-restore: its build cache {}: ",
            e.cache.join("b2").display()
        );
        has(&r.stderr, &[&cache]);
    }
}
