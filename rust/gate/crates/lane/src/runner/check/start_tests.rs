//! THE CORRECTNESS TIER'S START UNDER THE LANE'S TREE'S LOCK (461 T192, the lane's start's rule, 461 T115): the tier's spawn goes
//! through the lane's tree's launcher, which builds a stale `l7r-gate` before it `exec`s - so its start builds that tool under the
//! tree's lock where it is free, and where another holds the tree (a hand landing) spawns the launcher told to build nothing.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git};

use std::cell::Cell;

use super::{holder, stand, start, stop, verified};

const WAIT_S: f64 = 3.0;

/// A clone with `staging`, `develop` and `origin/main` at its one commit; its git common directory.
fn world(dir: &Path) -> PathBuf {
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(&root, "a.txt", "a\n");
    for r in [
        "refs/heads/staging",
        "refs/heads/develop",
        "refs/remotes/origin/main",
    ] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    root.join(".git")
}

/// A stand-in for `scripts/gates/l7r-gate.sh` (its name, so the start's build runs it): with `L7R_GATE_PRINT_FRESH` it "builds"
/// where `<it>.stale` exists - a `prebuilt` line in `<it>.builds`, `locked` where the lane's tree's lock is held as it builds - and
/// prints its path, or fails as cargo does where `<it>.fail` exists; without it, it runs as the tier's runner: the same build where
/// still stale (a `run-built` line), but none under `L7R_GATE_STALE_OK`; with `L7R_GATE_NO_BUILD` where `<it>.missing` exists it
/// exits 1 unbuilt, as the real launcher does with no binary; else it takes the tier's lock and holds it.
fn fake_launcher(dir: &Path, common: &Path) -> PathBuf {
    let gates = dir.join("gates");
    std::fs::create_dir_all(&gates).unwrap();
    let exe = gates.join(crate::runner::LAUNCHER);
    let tree = crate::tree_lock::path(common);
    l7r_gate_core::write_executable(
        &exe,
        &format!(
            "#!/bin/sh\n\
             if [ -n \"$L7R_GATE_PRINT_FRESH\" ]; then\n\
               [ -e \"$0.fail\" ] && {{ echo 'error[E0425]: cannot find value' >&2; exit 101; }}\n\
               if [ -e \"$0.stale\" ]; then\n\
                 rm -f \"$0.stale\"\n\
                 if flock -n '{}' true; then echo 'prebuilt free' >> \"$0.builds\"; else echo 'prebuilt locked' >> \"$0.builds\"; fi\n\
               fi\n\
               echo \"$0\"; exit 0\n\
             fi\n\
             [ -n \"$L7R_GATE_NO_BUILD\" ] && [ -e \"$0.missing\" ] && {{ echo 'l7r-gate: not built' >&2; exit 1; }}\n\
             [ -z \"$L7R_GATE_STALE_OK\" ] && [ -e \"$0.stale\" ] && {{ rm -f \"$0.stale\"; echo run-built >> \"$0.builds\"; }}\n\
             exec 9<>\"$5/l7r-lane/check.lock\"\nflock -w 1 9 || exit 0\necho $$ > \"$5/l7r-lane/check.lock\"\nexec sleep 30\n",
            tree.display()
        ),
    );
    exe
}

fn side(exe: &Path, suffix: &str) -> PathBuf {
    exe.with_extension(format!("sh.{suffix}"))
}

/// With the lane's tree free the start builds the stale tool itself, under the tree's lock, and the spawned launcher finds it
/// fresh: no build runs outside the lock.
#[test]
fn a_start_with_the_lane_s_tree_free_builds_a_stale_tool_under_its_lock() {
    let dir = l7r_shared::tempdir::TempDir::new("check-start-built");
    let common = world(&dir);
    let exe = fake_launcher(&dir, &common);
    std::fs::write(side(&exe, "stale"), "").unwrap();
    let started = start(&common, &exe, "setsid", WAIT_S);
    let pid = holder(&common);
    let _ = stop(&common, true, 5.0);
    assert_eq!(started.code, 0, "{}", started.stderr);
    assert_eq!(
        started.stdout,
        format!(
            "lane: the correctness tier's runner started (pid {})\n",
            pid.unwrap()
        )
    );
    assert_eq!(
        std::fs::read_to_string(side(&exe, "builds")).unwrap(),
        "prebuilt locked\n"
    );
    // the tree's lock let go after the build
    assert!(crate::tree_lock::take(&common, "t").unwrap().is_some());
    // a build that fails starts nothing, its words kept
    std::fs::write(side(&exe, "fail"), "").unwrap();
    let failed = start(&common, &exe, "setsid", WAIT_S);
    assert_eq!(failed.code, 1);
    assert!(holder(&common).is_none());
    assert!(
        failed.stderr.contains("could not be built (exit 101)")
            && failed.stderr.contains("error[E0425]")
            && failed.stderr.ends_with(&format!(
                "lane: the build's words are kept in {}\n",
                common
                    .join("l7r-lane")
                    .join(crate::runner::BUILD_LOG)
                    .display()
            )),
        "{}",
        failed.stderr
    );
}

/// Under a hand landing's hold of the lane's tree the start builds nothing and spawns the launcher told to build nothing either:
/// the stale tool runs, and the runner's compare rebuilds it once it holds the lock (461 T184). A tree with no tool built starts no
/// runner, and the refusal says why.
#[test]
fn a_start_under_a_held_lane_tree_spawns_the_launcher_unbuilt() {
    let dir = l7r_shared::tempdir::TempDir::new("check-start-held");
    let common = world(&dir);
    let exe = fake_launcher(&dir, &common);
    std::fs::write(side(&exe, "stale"), "").unwrap();
    let held = crate::tree_lock::take(&common, "a hand landing of 461 T192 (pid 1)")
        .unwrap()
        .unwrap();
    let started = start(&common, &exe, "setsid", WAIT_S);
    let pid = holder(&common);
    let _ = stop(&common, true, 5.0);
    assert_eq!(started.code, 0, "{}", started.stderr);
    assert_eq!(
        started.stdout,
        format!(
            "lane: the correctness tier's runner started (pid {})\n",
            pid.unwrap()
        )
    );
    assert!(!side(&exe, "builds").exists());
    assert!(side(&exe, "stale").exists());
    std::fs::write(side(&exe, "missing"), "").unwrap();
    let failed = start(&common, &exe, "setsid", WAIT_S);
    drop(held);
    assert_eq!(failed.code, 1);
    assert!(failed.stderr.ends_with("lane: the lane's tree was held by a hand landing of 461 T192 (pid 1), so its tool was not built before the spawn (461 T115): a tree with no tool built starts no runner - run make lane-start again once its holder lets it go\n"), "{}", failed.stderr);
}

/// A tree lock that cannot be opened starts nothing and names it.
#[test]
fn a_tree_lock_that_cannot_be_opened_starts_no_tier_runner() {
    let dir = l7r_shared::tempdir::TempDir::new("check-start-tree-lock-error");
    let common = world(&dir);
    let exe = fake_launcher(&dir, &common);
    std::fs::create_dir_all(crate::tree_lock::path(&common)).unwrap();
    let said = start(&common, &exe, "setsid", WAIT_S);
    let _ = stop(&common, true, 5.0);
    assert_eq!(said.code, 1);
    assert!(holder(&common).is_none());
    assert!(said.stderr.contains("land-alone.lock"), "{}", said.stderr);
}

/// A git that could not answer is asked again until it does (462 T635): the branches standing once it answers are read as standing,
/// a `not a commit` (exit 1) as missing, and one that never answers within the wait is said, never read as a branch missing.
#[test]
fn a_git_that_cannot_answer_is_asked_again_never_read_as_a_branch_missing() {
    let common = Path::new("/nowhere");
    let asked = Cell::new(0);
    let flaky = |_: &str| {
        asked.set(asked.get() + 1);
        if asked.get() < 3 {
            Err("Bad address (os error 14)".to_owned())
        } else {
            Ok(true)
        }
    };
    assert_eq!(stand(common, WAIT_S, &flaky), Ok(true));
    assert_eq!(asked.get(), 4);
    let develop_missing = |r: &str| Ok(r.contains("staging"));
    assert_eq!(stand(common, WAIT_S, &develop_missing), Ok(false));
    let never = |_: &str| Err("exit status: 128 fatal: x".to_owned());
    assert_eq!(
        stand(common, 0.05, &never),
        Err("git -C /nowhere could not say whether refs/heads/staging^{commit} stands: exit status: 128 fatal: x".to_owned())
    );
    let run = |code: i32| {
        verified(
            std::process::Command::new("sh")
                .args(["-c", &format!("echo said >&2; exit {code}")])
                .output(),
        )
    };
    assert_eq!(run(0), Ok(true));
    assert_eq!(run(1), Ok(false));
    assert_eq!(run(128), Err("exit status: 128 said".to_owned()));
    assert_eq!(
        verified(Err(std::io::Error::other("no git"))),
        Err("no git".to_owned())
    );
}

/// A start where git cannot say whether the branches stand starts nothing and says so, exit 1 - not "no branches", exit 0.
#[test]
fn a_start_git_cannot_answer_for_starts_nothing_and_says_why() {
    let dir = l7r_shared::tempdir::TempDir::new("check-start-unanswered");
    let common = dir.join("no-clone");
    let exe = fake_launcher(&dir, &common);
    let said = start(&common, &exe, "setsid", 0.05);
    assert_eq!(said.code, 1);
    assert_eq!(said.stdout, "");
    assert!(
        said.stderr.starts_with(&format!("lane: git -C {} could not say whether refs/heads/staging^{{commit}} stands: exit status: 128", common.display()))
            && said.stderr.ends_with(" - the correctness tier's runner is not started; run make lane-start again\n"),
        "{}",
        said.stderr
    );
    assert!(holder(&common).is_none());
}
