// A [blocking] hand-in of tooling only, `staging` moved to it, is landed on main at once by land-tooling's route in the
// coordinator's tree, its commit and files named, and a route that refuses leaves it in the queue, said. A hand-in not tagged, or
// not tooling only, never runs the route. The production route is run over a stand-in script.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::write_executable;
use l7r_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::direct::{route, Said, COMMIT, ROUTE, SEAM};
use super::{clear, commit, handed, handed_out, landed, pool, DONE};

type Calls = Rc<RefCell<Vec<(PathBuf, Vec<String>, String)>>>;

// The route's seam set for the test's thread, answering `said` and keeping each call; cleared at the end.
struct Seam(Calls);

impl Seam {
    fn set(said: Said) -> Self {
        let calls: Calls = Rc::default();
        let kept = Rc::clone(&calls);
        let seam = move |at: &Path, files: &[String], sha: &str| {
            kept.borrow_mut()
                .push((at.to_path_buf(), files.to_vec(), sha.to_owned()));
            said.clone()
        };
        SEAM.with(|s| *s.borrow_mut() = Some(Rc::new(seam)));
        Self(calls)
    }
}

impl Drop for Seam {
    fn drop(&mut self) {
        SEAM.with(|s| *s.borrow_mut() = None);
    }
}

// [`pool`]'s world whose feature 9001 holds T01 titled `title`, `staging` at the clone's HEAD and the tree handed out there.
fn world(tag: &str, title: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root, tree) = pool(tag);
    let tasks = format!("# Tasks\n\n- [ ] T01 {title}\n- [ ] T02 [blocking] another's\n");
    commit(
        &root,
        "the tasks",
        &[("specs/open/features/9001-x/tasks.md", &tasks)],
    );
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    (dir, root, tree)
}

#[test]
fn a_blocking_tooling_hand_in_lands_on_main_at_once_by_land_tooling_s_route() {
    let (_dir, root, tree) = world("direct-lands", "[blocking] the hang's fix");
    put(&tree, "tests/hooks/test-x.sh", "fixed\n");
    put(&tree, "scripts/x.sh", "fixed\n");
    let seam = Seam::set(Ok("land-tooling: landed on main".to_owned()));
    let said = handed(&tree, "staged", &clear);
    landed(&said);
    let sha = git(&root, &["rev-parse", DONE]);
    assert_eq!(git(&root, &["rev-parse", "refs/heads/staging"]), sha);
    let calls = seam.0.borrow().clone();
    let files = vec![
        "scripts/x.sh".to_owned(),
        "tests/hooks/test-x.sh".to_owned(),
    ];
    assert_eq!(calls.len(), 1);
    assert_eq!((&calls[0].1, &calls[0].2), (&files, &sha));
    assert_eq!(
        calls[0].0.canonicalize().unwrap(),
        root.canonicalize().unwrap()
    );
    has(
        &said.stdout,
        "hand-in: [blocking] and tooling only - landed on main at once by land-tooling's route (",
    );
    has(&said.stdout, "; land-tooling: landed on main)\n");
}

#[test]
fn a_route_that_refuses_leaves_the_hand_in_in_the_queue_and_says_why() {
    let (_dir, root, tree) = world("direct-refused", "[blocking] the hang's fix");
    put(&tree, "tests/hooks/test-x.sh", "fixed\n");
    let _seam = Seam::set(Err("the checks failed in the worktree".to_owned()));
    let said = handed(&tree, "staged", &clear);
    landed(&said);
    assert_eq!(
        git(&root, &["rev-parse", "refs/heads/staging"]),
        git(&root, &["rev-parse", DONE])
    );
    has(&said.stdout, "but land-tooling's route did not land it - it stays in the queue for the correctness tier. Why:\n    the checks failed in the worktree\n");
    has(&said.stdout, &format!("{COMMIT}="));
    has(&said.stdout, &format!(" {ROUTE} tests/hooks/test-x.sh\n"));
}

#[test]
fn a_hand_in_not_tagged_blocking_or_not_tooling_only_never_runs_the_route() {
    for (tag, title, file) in [
        ("direct-untagged", "[bugfix] a fix", "tests/hooks/test-x.sh"),
        ("direct-engine", "[blocking] a fix", "rust/x.rs"),
        (
            "direct-specs",
            "[blocking] a fix",
            "specs/open/features/9001-x/notes.md",
        ),
    ] {
        let (_dir, _root, tree) = world(tag, title);
        put(&tree, "scripts/x.sh", "fixed\n");
        put(&tree, file, "x\n");
        let seam = Seam::set(Ok(String::new()));
        let said = handed(&tree, "staged", &clear);
        landed(&said);
        assert!(seam.0.borrow().is_empty(), "{tag}");
        assert!(
            !said.stdout.contains("[blocking] and tooling only"),
            "{tag}"
        );
    }
    // ...nor where the hand-in moves no `staging` (the knob at clone)
    let (_dir, _root, tree) = world("direct-clone", "[blocking] a fix");
    put(&tree, "scripts/x.sh", "fixed\n");
    let seam = Seam::set(Ok(String::new()));
    landed(&handed(&tree, "clone", &clear));
    assert!(seam.0.borrow().is_empty());
}

// Code moved into `scripts/` is not tooling only: the hand-in takes the code away from where it stood.
#[test]
fn a_blocking_hand_in_that_moves_code_into_tooling_never_runs_the_route() {
    let (_dir, root, tree) = world("direct-moved", "[blocking] a fix");
    commit(&root, "the code", &[("rust/x.rs", "fn f() {}\n")]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    std::fs::remove_file(tree.join("rust/x.rs")).unwrap();
    put(&tree, "scripts/x.rs", "fn f() {}\n");
    let seam = Seam::set(Ok(String::new()));
    landed(&handed(&tree, "staged", &clear));
    assert!(seam.0.borrow().is_empty());
}

// The task's own file the tick moves to the archive is the tick's by both its paths, and the hand-in is still tooling only.
#[test]
fn a_file_the_tick_moved_keeps_a_blocking_tooling_hand_in_on_the_route() {
    let (_dir, root, tree) = world("direct-tick-moves", "[blocking] a fix");
    let own =
        "---\nid: F9001.T01\ntitle: a fix\ntype: Lane\nkind: local/tooling\nblocking: yes\n---\n";
    let index = "# Tasks\n\n- [ ] T02 [blocking] another's\n";
    let files = [
        ("specs/open/features/9001-x/tasks.md", index),
        ("specs/open/features/9001-x/tasks/F9001.T01.md", own),
    ];
    commit(&root, "the task in a file of its own", &files);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    handed_out(&root, &tree);
    put(&tree, "scripts/x.sh", "fixed\n");
    let seam = Seam::set(Ok(String::new()));
    landed(&handed(&tree, "staged", &clear));
    let gone = ["show", "--no-renames", "--format=", "--name-only", DONE];
    has(
        &git(&root, &gone),
        "specs/open/features/9001-x/tasks/F9001.T01.md",
    );
    assert_eq!(seam.0.borrow()[0].1, ["scripts/x.sh"]);
}

#[test]
fn the_production_route_runs_the_script_in_the_coordinator_s_tree_with_the_commit() {
    let dir = TempDir::new("direct-route");
    let script = |body: &str| {
        put(&dir, ROUTE, "");
        write_executable(&dir.join(ROUTE), &format!("#!/bin/bash\n{body}\n"));
    };
    script("echo \"in $(pwd) with $LAND_TOOLING_COMMIT: $*\"; echo; echo 'land-tooling: landed'");
    let files = ["scripts/x.sh".to_owned()];
    assert_eq!(
        route(&dir, &files, "abc"),
        Ok("land-tooling: landed".to_owned())
    );
    script("for i in 1 2 3 4 5 6 7; do echo line$i; done; exit 1");
    let refused = route(&dir, &files, "abc").unwrap_err();
    assert_eq!(
        refused,
        (2..=7)
            .map(|i| format!("line{i}"))
            .collect::<Vec<_>>()
            .join("\n    ")
    );
    script("echo \"$(pwd) $LAND_TOOLING_COMMIT $*\" >&2; exit 1");
    let said = route(&dir, &files, "abc").unwrap_err();
    assert_eq!(
        said,
        format!("{} abc scripts/x.sh", dir.canonicalize().unwrap().display())
    );
    let gone = dir.join("no-such-tree");
    has(
        &route(&gone, &files, "abc").unwrap_err(),
        &format!("{ROUTE} could not be started in "),
    );
}
