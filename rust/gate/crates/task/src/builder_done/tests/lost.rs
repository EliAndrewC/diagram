// 494 T81: a build half's commit no ref keeps is kept again at its tasks' next handout, which builds on it (494 T49, 2026-12-19: the
// handout made the branch anew at its base and the work was redone).

use super::*;

const ONE: &str = "refs/heads/task/9001-T01";

// A world whose 9001 T01 handed in as `kind` from a tree now free, its commit on its task branch, and that commit.
fn handed(tag: &str, kind: &str) -> (l7r_base::tempdir::TempDir, PathBuf, Env, String) {
    let (dir, root) = layout_world(tag);
    super::branch::hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    let p = builder_tree::pool(&root).unwrap();
    let brief =
        json!({"utc": e.now, "event": "brief", "tree": tree, "detail": "9001 T01", "kind": kind});
    builder_tree::log_line(&p, &brief);
    put(&tree, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    // the hand-in's done line says so (`make builder-done` writes it with the base; `run` is the older door)
    relog(
        &root,
        "\"event\":\"done\"",
        "\"handed_in\":true,\"event\":\"done\"",
    );
    let sha = git(&root, &["rev-parse", ONE]);
    (dir, root, e, sha)
}

// The pool's log with each `from` in it read as `to`.
fn relog(root: &Path, from: &str, to: &str) {
    let log = common_of(root).join("builder-pool.log");
    let was = std::fs::read_to_string(&log).unwrap();
    assert!(was.contains(from), "{was}");
    std::fs::write(&log, was.replace(from, to)).unwrap();
}

fn take(root: &Path, e: &Env) -> Reply {
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), root, e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    took
}

#[test]
fn a_build_half_on_no_ref_is_kept_again_and_built_on_at_the_next_handout() {
    let (_dir, root, e, sha) = handed("lost-half", "build-half");
    git(&root, &["update-ref", "-d", ONE]);
    let took = take(&root, &e);
    let short = &sha[..10];
    let again = format!(
        "builder-tree: the build half's {short} was on no ref: kept again at {ONE} (494 T81)\n"
    );
    assert!(took.stderr.contains(&again), "{}", took.stderr);
    let built = format!("it builds on {ONE} ({short}, ");
    assert!(took.stderr.contains(&built), "{}", took.stderr);
    assert_eq!(git(&root, &["rev-parse", ONE]), sha);
    assert!(Path::new(took.stdout.trim()).join("scripts/n.py").exists());
}

#[test]
fn a_build_half_still_kept_or_held_by_head_or_followed_by_its_closing_half_is_left_as_it_is() {
    // on its branch: built on, nothing said of a loss
    let (_dir, root, e, sha) = handed("half-kept", "build-half");
    let took = take(&root, &e);
    assert!(!took.stderr.contains("494 T81"), "{}", took.stderr);
    assert_eq!(git(&root, &["rev-parse", ONE]), sha);
    // carried: the clone's HEAD holds it, and its ref is spent
    let (_dir, root, e, sha) = handed("half-carried", "build-half");
    git(&root, &["cherry-pick", &sha]);
    git(&root, &["update-ref", "-d", ONE]);
    assert!(!take(&root, &e).stderr.contains("494 T81"));
    // the last hand-in no build half's: landed elsewhere, not lost
    let (_dir, root, e, sha) = handed("half-closed", "closing-half");
    git(&root, &["update-ref", "-d", ONE]);
    assert!(!take(&root, &e).stderr.contains("494 T81"));
    assert_ne!(git(&root, &["rev-parse", ONE]), sha);
}

#[test]
fn a_build_half_whose_commit_is_gone_is_said() {
    let (_dir, root, e, sha) = handed("half-gone", "build-half");
    git(&root, &["update-ref", "-d", ONE]);
    relog(&root, &sha, &"d".repeat(40));
    let took = take(&root, &e);
    let want = format!("is on no ref and could NOT be put back at {ONE}: this handout starts without its work (494 T81)\n");
    assert!(took.stderr.contains(&want), "{}", took.stderr);
}
