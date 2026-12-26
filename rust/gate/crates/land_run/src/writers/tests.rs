// Another writer in the clone, on the landing's scratch clone: a writer arriving during the gate is met before the push, and a
// builder's linked worktree bears on nothing. Each asserts the clone's end state - its status, its index, its files and its commits
// - not the landing's words alone.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::tests::{fx, has, tool, Fx, NOTE, TASKS};

// The landing of T1.
fn land(fx: &Fx) -> Result<i32, String> {
    fx.land.land(
        &fx.root.join("specs/open/features/449-x"),
        &["T1".to_owned()],
        NOTE,
    )
}

// The clone as the landing left it: `git status --porcelain` (trimmed), the staged names, tasks.md and the commits since origin/main.
fn left(fx: &Fx) -> (String, String, String, String) {
    (
        git(&fx.root, &["status", "--porcelain"]),
        git(&fx.root, &["diff", "--cached", "--name-only"]),
        std::fs::read_to_string(fx.root.join("specs/open/features/449-x/tasks.md")).unwrap(),
        fx.subjects(),
    )
}

// The gate's stamp check (pass 2, after the first pass) does `act`: a writer arriving there.
fn writer_during_the_gate(fx: &Fx, act: impl Fn() + 'static) {
    let line = format!("{} stamp --check origin/main", tool("gates/l7r-gate.sh"));
    fx.acts(&line, act);
}

#[test]
fn a_writer_arriving_during_the_gate_ticks_nothing() {
    // the clone clean at the first pass, another writer's file there by the push: the claims wait, which waits for a clean tree,
    // meets it first, and nothing is ticked or staged
    let fx = fx("writers-mid");
    let foreign = fx.root.join("foreign.rs");
    writer_during_the_gate(&fx, move || std::fs::write(&foreign, "x\n").unwrap());
    assert_eq!(land(&fx), Ok(2));
    has(
        &fx.said().1,
        "nothing landed: uncommitted changes: ?? foreign.rs",
    );
    let (status, staged, tasks, subjects) = left(&fx);
    assert_eq!(status, "?? foreign.rs");
    assert_eq!(staged, "");
    assert_eq!(tasks, TASKS);
    assert!(!subjects.contains("ticked"), "{subjects}");
    assert!(!fx.log().contains("sync-with-main.sh"));
}

#[test]
fn a_writer_arriving_after_the_claims_wait_is_refused_before_the_push() {
    // the push step itself, a writer's file there since the wait found the tree clean: refused before the push
    let fx = fx("writers-push-step");
    put(&fx.root, "foreign.rs", "x");
    let d = fx.root.join("specs/open/features/449-x");
    assert_eq!(
        fx.land
            .push(&[super::super::Group::one(&d, &["T1".to_owned()])]),
        Ok(2)
    );
    has(&fx.said().1, "land: refused before the push - nothing pushed: uncommitted changes in the clone, not this landing's: ?? foreign.rs");
    let (status, staged, tasks, subjects) = left(&fx);
    assert_eq!(status, "?? foreign.rs");
    assert_eq!(staged, "");
    assert_eq!(tasks, TASKS);
    assert!(!subjects.contains("ticked"), "{subjects}");
    assert!(!fx.log().contains("sync-with-main.sh"));
}

#[test]
fn the_first_pass_names_the_changes_and_an_open_handoff_naming_the_clone() {
    let fx = fx("writers-first");
    put(&fx.root, "a.rs", "x");
    let root = fx.root.display().to_string();
    let handoffs = fx.root.join(".git/l7r-handoffs");
    // T2 is open and its handoff names the clone: named
    put(
        &handoffs,
        "T2-a1.md",
        &format!("work in `{root}`, then stop\n"),
    );
    // ...but not one naming a worktree beside the clone, the landing's own task's, a task not open, or a file of no task
    put(&handoffs, "T2-a2.md", &format!("work in {root}-t2/x\n"));
    put(&handoffs, "T1-a3.md", &format!("work in {root}\n"));
    put(&handoffs, "T7-a4.md", &format!("work in {root}\n"));
    put(&handoffs, "notes.md", &format!("work in {root}\n"));
    put(&handoffs, "T2-a5.txt", &format!("work in {root}\n"));
    // ...nor a finished handoff under a name a brief gives: a build half's, a bundle's build half's, a done one's
    put(&handoffs, "T2-build.md", &format!("work in {root}\n"));
    put(&handoffs, "T2-T7-build.md", &format!("work in {root}\n"));
    put(
        &handoffs,
        "done-pending-T2.md",
        &format!("work in {root}\n"),
    );
    // a standalone task's, its own file open, is named too, and one whose file is gone is not
    put(
        &fx.root,
        "specs/open/standalone-tasks/S5.md",
        "---\nid: S5\ntitle: five\n---\n",
    );
    git(&fx.root, &["add", "specs/open"]);
    git(&fx.root, &["commit", "-qm", "S5 filed"]);
    put(&handoffs, "S5-a7.md", &format!("work in {root}\n"));
    put(&handoffs, "S6-a8.md", &format!("work in {root}\n"));
    // ...nor one two days old
    put(&handoffs, "T2-a6.md", &format!("work in {root}\n"));
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 3600);
    std::fs::File::options()
        .write(true)
        .open(handoffs.join("T2-a6.md"))
        .unwrap()
        .set_modified(old)
        .unwrap();
    for n in 0..7 {
        put(&fx.root, &format!("b{n}.rs"), "x");
    }
    assert_eq!(land(&fx), Ok(2));
    let err = fx.said().1;
    has(&err, "uncommitted changes in the clone, not this landing's: ?? a.rs; ?? b0.rs; ?? b1.rs; ?? b2.rs; ?? b3.rs; ?? b4.rs and 2 more; an open builder handoff names the clone: ");
    has(&err, "/S5-a7.md");
    has(
        &err,
        "/T2-a1.md - commit them (or let their writer finish), then land",
    );
    for not in [
        "S6-a8.md",
        "T2-a2.md",
        "T1-a3.md",
        "T7-a4.md",
        "notes.md",
        "T2-a5.txt",
        "T2-a6.md",
        "T2-build.md",
        "T2-T7-build.md",
        "done-pending-T2.md",
    ] {
        assert!(!err.contains(not), "{not} in:\n{err}");
    }
}

#[test]
fn a_builders_worktree_bears_on_nothing() {
    // a builder's linked worktree of the clone, its own work uncommitted, and its handoff naming the worktree
    let fx = fx("writers-worktree");
    let wt = fx.dir.join("repo-t2");
    git(
        &fx.root,
        &["worktree", "add", "-q", "--detach", &wt.to_string_lossy()],
    );
    put(
        &wt,
        "specs/open/features/449-x/tasks.md",
        "the builder's edit\n",
    );
    put(&wt, "new.rs", "x");
    put(
        &fx.root.join(".git/l7r-handoffs"),
        "T2-a1.md",
        &format!("work in {}\n", wt.display()),
    );
    assert_eq!(land(&fx), Ok(0));
    has(&fx.said().0, "land: T1 landed, nothing ticked");
    assert_eq!(left(&fx).0, "");
    assert_eq!(
        std::fs::read_to_string(wt.join("specs/open/features/449-x/tasks.md")).unwrap(),
        "the builder's edit\n"
    );
}

#[test]
fn the_helpers_read_paths_tasks_and_git_s_words() {
    use std::path::Path;
    assert!(super::names_path("in /c/x.", "/c/x"));
    assert!(super::names_path("/c/x", "/c/x"));
    assert!(super::names_path("at /c/x.\n", "/c/x"));
    assert!(!super::names_path("/c/x.md", "/c/x"));
    assert!(!super::names_path("/c/x_y /c/x-t2", "/c/x"));
    assert_eq!(
        super::handoff_task(Path::new("/h/T12a-x.md")),
        Some("T12a".to_owned())
    );
    for not in [
        "/h/T-x.md",
        "/h/Tx-x.md",
        "/h/T12.md",
        "/h/p3-x.md",
        "/h/T1-x",
        "/h/T12-build.md",
        "/h/T12-T13-build.md",
        "/h/done-pending-T12.md",
    ] {
        assert_eq!(super::handoff_task(Path::new(not)), None, "{not}");
    }
    assert_eq!(
        super::open_tasks("- [ ] T1 a\n  - [ ] T2 b\n- [x] T3 c\n- [ ] note\n"),
        ["T1", "T2"]
    );
}
