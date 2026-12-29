// The lane's tree: adopted under the reserved holder `lane`, which no handout takes and the pool's cap does not count, and brought
// to `origin/main` at a batch's start.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::run;
use crate::told::origin;

fn worktree(root: &Path, tree: &Path) {
    git(
        root,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            "HEAD",
        ],
    );
}

fn picking(tree: &Path) -> bool {
    crate::git(tree, &["rev-parse", "-q", "--verify", "CHERRY_PICK_HEAD"]).0 == Some(0)
}

fn registry(root: &Path) -> String {
    std::fs::read_to_string(common_of(root).join("builder-pool.json")).unwrap_or_default()
}

#[test]
fn the_lane_s_tree_is_adopted_under_a_holder_no_handout_takes_and_the_cap_does_not_count() {
    let (dir, root) = layout_world("pool-lane");
    let e = env(&dir);
    let land = dir.join("repo/.worktrees/land");
    let land_text = land.to_string_lossy().into_owned();
    worktree(&root, &land);
    let adopted = run(&words(&["adopt", &land_text]), &root, &e);
    assert_eq!(adopted.code, 0, "{}", adopted.stderr);
    assert_eq!(adopted.stdout, format!("builder-tree-adopt: {land_text} joins the pool as the lane's tree, held by lane: no handout takes it and the cap does not count it, its build cache as it is\n"));
    assert!(registry(&root).contains("\"lane\""));
    // the builders' reading of the registry leaves the lane out: the queue, the idle rule and the sampler count builders
    assert!(pool_of(&root).is_empty());
    assert!(run(&words(&["adopt", &land_text]), &root, &e)
        .stderr
        .contains("already in the pool"));
    // the cap of 2 is two builders' trees, the lane's beside them
    let b1 = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(
        b1.stdout,
        format!("{}\n", dir.join("repo/.worktrees/b1").display())
    );
    assert!(b1.stderr.contains("(1 of 2 now)"), "{}", b1.stderr);
    let b2 = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(
        b2.stdout,
        format!("{}\n", dir.join("repo/.worktrees/b2").display())
    );
    let full = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert!(
        full.code == 2 && full.stderr.contains("at its cap of 2"),
        "{}",
        full.stderr
    );
    assert!(!full.stderr.contains(".worktrees/land"), "{}", full.stderr);
    // the holder's word is reserved: no take, release or adoption names it
    for asked in [
        &["take", "lane", "9001"][..],
        &["release", "lane"],
        &["landed", "9001", "lane"],
        &[
            "adopt",
            &dir.join("repo/.worktrees/t1").to_string_lossy(),
            "T01,lane",
            "9001",
        ],
    ] {
        let said = run(&words(asked), &root, &e);
        assert!(
            said.stderr
                .contains("`lane`, `check` and `coordinator` are the landing lane's, the correctness tier's and the coordinator's reserved holders"),
            "{asked:?}: {}",
            said.stderr
        );
        assert_eq!(said.code, i32::from(asked[0] != "landed") * 2, "{asked:?}");
    }
    assert!(registry(&root).contains("\"lane\""));
    let listed = run(&words(&["list"]), &root, &e);
    assert!(
        listed
            .stdout
            .starts_with("builder-trees: 2 of 2 (the cap), and the lane's tree"),
        "{}",
        listed.stdout
    );
    assert!(
        listed
            .stdout
            .contains(".worktrees/land  lane  since 2026-11-26T12:00:00Z"),
        "{}",
        listed.stdout
    );
    // a freed builder's tree is the next handout, never the lane's
    assert_eq!(run(&words(&["release", "T01", "9001"]), &root, &e).code, 0);
    let next = run(&words(&["take", "T04", "9001"]), &root, &e);
    assert_eq!(next.stdout, b1.stdout);
    // the correctness tier's tree beside the lane's: the listing names both
    assert_eq!(run(&words(&["check"]), &root, &e).code, 0);
    let both = run(&words(&["list"]), &root, &e).stdout;
    let said = "(the cap), and the lane's and the correctness tier's trees, of ";
    assert!(both.contains(said), "{both}");
}

// The lane's tree gone from disk in the middle of a batch: `lane`, the runner's call at the start of a batch or of a resumed one,
// makes the worktree again at the registry's path, its build cache (kept beside, by the tree's name) untouched, and brings it to
// `origin/main` as usual. Where git cannot make it there, the refusal names what is in the way and never the drop, which is refused
// while the runner lives or the batch is open.
#[test]
fn a_lane_tree_gone_from_disk_is_made_again_at_its_path_and_its_cache_kept() {
    let (dir, root) = layout_world("pool-lane-gone");
    origin(&dir, &root);
    let e = env(&dir);
    let land = dir.join("repo/.worktrees/land");
    let land_text = land.to_string_lossy().into_owned();
    worktree(&root, &land);
    assert_eq!(run(&words(&["adopt", &land_text]), &root, &e).code, 0);
    std::fs::create_dir_all(e.cache.join("land/debug")).unwrap();
    // a batch open, and the tree removed by hand with git's own record of it left (no prune)
    lane_log(&root, &[r#"{"event":"batch","batch":"b1"}"#]);
    std::fs::remove_dir_all(&land).unwrap();
    let again = run(&words(&["lane"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(again.stdout, format!("{land_text}\n"));
    assert!(again.stderr.contains(&format!("builder-tree lane: the lane's tree {land_text} was gone from disk: made again there, its build cache kept")), "{}", again.stderr);
    assert!(again.stderr.contains("is at origin/main"));
    let main = git(&root, &["rev-parse", "origin/main"]);
    assert_eq!(git(&land, &["rev-parse", "HEAD"]), main);
    assert!(e.cache.join("land/debug").is_dir());
    assert!(registry(&root).contains("\"lane\""));
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log.lines().any(|l| l.contains("\"event\":\"remake\"")),
        "{log}"
    );
    // a file where the tree was: git cannot make it there, and the refusal says what is in the way
    std::fs::remove_dir_all(&land).unwrap();
    std::fs::write(&land, "in the way\n").unwrap();
    let blocked = run(&words(&["lane"]), &root, &e);
    assert_eq!(blocked.code, 2);
    assert!(blocked.stderr.contains(&format!("builder-tree lane: the lane's tree {land_text} is gone from disk and git worktree add could not make it there again")), "{}", blocked.stderr);
    assert!(!blocked.stderr.contains("builder-tree-drop"));
}

#[test]
fn a_batch_s_start_brings_the_lane_s_tree_to_origin_main_over_whatever_it_holds() {
    let (dir, root) = layout_world("pool-lane-main");
    origin(&dir, &root);
    let e = env(&dir);
    let land = dir.join("repo/.worktrees/land");
    // none adopted: the command to adopt it
    let none = run(&words(&["lane"]), &root, &e);
    assert_eq!(none.code, 2);
    assert!(
        none.stderr
            .contains(&format!("make builder-tree-adopt TREE={}", land.display())),
        "{}",
        none.stderr
    );
    worktree(&root, &land);
    assert_eq!(
        run(&words(&["adopt", &land.to_string_lossy()]), &root, &e).code,
        0
    );
    // origin/main moves past what the clone last fetched; the clone's HEAD moves past origin/main
    commit(&root, "scripts/a.py", "x = 2\n");
    git(&root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    let tip = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD~1"]);
    commit(&root, "scripts/b.py", "y = 1\n");
    // the lane's tree holds a commit of its own, a cherry-pick stopped on a conflict, an untracked file
    put(&land, "scripts/a.py", "x = 3\n");
    git(&land, &["add", "-A"]);
    git(&land, &["commit", "-qm", "the lane's own"]);
    assert_ne!(crate::git(&land, &["cherry-pick", &tip]).0, Some(0));
    assert!(picking(&land));
    put(&land, "scratch.txt", "left\n");
    let ready = run(&words(&["lane"]), &root, &e);
    assert_eq!(ready.code, 0, "{}", ready.stderr);
    assert_eq!(ready.stdout, format!("{}\n", land.display()));
    assert!(
        ready
            .stderr
            .contains(&format!("at origin/main ({})", &tip[..10])),
        "{}",
        ready.stderr
    );
    assert_eq!(git(&land, &["rev-parse", "HEAD"]).trim(), tip);
    assert_eq!(git(&land, &["status", "--porcelain"]), "");
    assert!(!picking(&land));
    assert!(!land.join("scripts/b.py").exists());
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log.lines().any(|l| l.contains("\"event\":\"lane\"")),
        "{log}"
    );
}

#[test]
fn the_knob_names_another_tree_and_the_pool_holds_one_lane() {
    let (dir, root) = layout_world("pool-lane-knob");
    origin(&dir, &root);
    let land = dir.join("repo/.worktrees/land");
    let other = dir.join("repo/.worktrees/lane-two");
    worktree(&root, &land);
    worktree(&root, &other);
    let e = super::Env {
        lane_tree: "lane-two".to_owned(),
        ..env(&dir)
    };
    // named by the knob, the landing's worktree is the tool's again
    assert!(run(&words(&["adopt", &land.to_string_lossy()]), &root, &e)
        .stderr
        .contains("is not a builder's worktree"));
    let with = run(
        &words(&["adopt", &other.to_string_lossy(), "T01", "9001"]),
        &root,
        &e,
    );
    assert!(
        with.code == 2
            && with
                .stderr
                .contains("held by lane alone: adopt it with no T="),
        "{}",
        with.stderr
    );
    assert_eq!(
        run(&words(&["adopt", &other.to_string_lossy()]), &root, &e).code,
        0
    );
    // a path the knob names, as well as a name
    let e = super::Env {
        lane_tree: land.to_string_lossy().into_owned(),
        ..e
    };
    let second = run(&words(&["adopt", &land.to_string_lossy()]), &root, &e);
    assert!(
        second.code == 2
            && second.stderr.contains(&format!(
                "the pool holds the lane's tree already ({})",
                other.display()
            )),
        "{}",
        second.stderr
    );
    // the fetch fails: nothing moved, said
    git(
        &root,
        &[
            "remote",
            "set-url",
            "origin",
            &dir.join("nowhere.git").to_string_lossy(),
        ],
    );
    let failed = run(&words(&["lane"]), &root, &e);
    assert!(
        failed.code == 2
            && failed
                .stderr
                .contains("could not be brought to origin/main"),
        "{}",
        failed.stderr
    );
}

fn lane_log(root: &Path, lines: &[&str]) {
    let dir = common_of(root).join("karo-lane");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lane.jsonl"), format!("{}\n", lines.join("\n"))).unwrap();
}

// The lane's tree at `<checkout>/.worktrees/land` adopted, its cache made: the tree and the environment of a drop that gives its reason.
fn adopted_to_drop(dir: &Path, root: &Path) -> (PathBuf, super::Env) {
    let mut e = env(dir);
    let land = dir.join("repo/.worktrees/land");
    worktree(root, &land);
    let adopted = run(&words(&["adopt", &land.to_string_lossy()]), root, &e);
    assert_eq!(adopted.code, 0, "{}", adopted.stderr);
    std::fs::create_dir_all(e.cache.join("land/debug")).unwrap();
    e.reason = "the lane retires".to_owned();
    (land, e)
}

// No release frees the lane's holder, so the drop takes the lane's tree itself: refused while the lane's runner holds
// `karo-lane/lane.lock` or its supervisor holds its own, each a real `flock` here.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn the_lane_s_tree_is_not_dropped_while_its_runner_or_its_supervisor_lives() {
    let (dir, root) = layout_world("pool-lane-lives");
    dir.real_locks();
    let (land, e) = adopted_to_drop(&dir, &root);
    let land_text = land.to_string_lossy().into_owned();
    let asked = |e: &super::Env| run(&words(&["drop", &land_text]), &root, e);
    // the runner lives: its lock held
    let lock = common_of(&root).join("karo-lane/lane.lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "4242\n").unwrap();
    let held = karo_os::tool::flock_within(&lock, 1.0).unwrap().unwrap();
    let live = asked(&e);
    assert!(
        live.code == 2
            && live.stderr.contains(&format!("builder-tree-drop: {land_text} is the lane's tree and the lane's runner lives - make lane-stop TIER=lane first"))
    );
    // a copy of the runner's descriptor outlives it, as one in a child another thread forked does until its `exec`
    let copy = held.try_clone().unwrap();
    // so the runner's end is the lock let go (`flock -u`, the lane's `runner::release`), never the close alone
    assert!(karo_os::tool::flock(&held, "-u"));
    std::mem::drop(held);
    // the runner's lock free but its supervisor's held: a restart within its grace, refused as a living runner is
    let sup = common_of(&root).join("karo-lane/supervise-lane.lock");
    let sup = karo_os::tool::flock_within(&sup, 1.0).unwrap().unwrap();
    let restarting = asked(&e);
    assert!(
        restarting.code == 2
            && restarting.stderr.contains(&format!("builder-tree-drop: {land_text} is the lane's tree and the lane's runner is restarting under its supervisor - wait for it, then make lane-stop TIER=lane first")),
        "{}",
        restarting.stderr
    );
    assert!(karo_os::tool::flock(&sup, "-u"));
    std::mem::drop(sup);
    assert!(registry(&root).contains("\"lane\"") && land.exists());
    drop(copy);
}

// The rest of the drop: refused with no reason or while a batch of `karo-lane/lane.jsonl` is open; otherwise the tree and its cache are
// removed, and it can be adopted again.
// Asserts BUILDER_TREES_FROM_POOL.removed_by_pool.
#[test]
fn the_lane_s_tree_goes_by_the_drop_once_no_runner_lives_and_no_batch_is_open() {
    let (dir, root) = layout_world("pool-lane-drop");
    let (land, e) = adopted_to_drop(&dir, &root);
    let land_text = land.to_string_lossy().into_owned();
    let asked = |e: &super::Env| run(&words(&["drop", &land_text]), &root, e);
    let unsaid = super::Env {
        reason: String::new(),
        ..env(&dir)
    };
    assert!(asked(&unsaid).stderr.contains("REASON needs two words"));
    // a batch open, the runner's own stop (no batch named) and a torn line closing nothing; another batch stopped
    lane_log(
        &root,
        &[
            r#"{"event":"batch","batch":"b1"}"#,
            r#"{"event":"batch","batch":"b2"}"#,
            r#"{"event":"stop","pid":4242,"why":"make lane-stop NOW=1"}"#,
            r#"{"event":"stop","batch":"b2"}"#,
            r#"{"event":"landed","bat"#,
        ],
    );
    let open = asked(&e);
    assert!(
        open.code == 2
            && open.stderr.contains(&format!("builder-tree-drop: {land_text} is the lane's tree and its batch b1 is open in karo-lane/lane.jsonl - make lane-start runs it to its landing or its stop first"))
    );
    assert!(registry(&root).contains("\"lane\"") && land.exists());
    // a snapshot hold's stop marked open (`karo_lane_facts::runner::OPEN_FIELD`) holds a change, not the batch, which runs on
    lane_log(
        &root,
        &[
            r#"{"event":"batch","batch":"b1"}"#,
            r#"{"event":"stop","batch":"b1","why":"arbiter","open":true}"#,
        ],
    );
    assert!(asked(&e)
        .stderr
        .contains("its batch b1 is open in karo-lane/lane.jsonl"));
    // a plain stop that a later line goes on from: the batch is open, as `karo_lane::lane_log::batches` reads it
    for on in [
        r#"{"event":"again","batch":"b1"}"#,
        r#"{"event":"taken","batch":"b1"}"#,
        r#"{"event":"revert","batch":"b1"}"#,
        r#"{"event":"flaky","batch":"b1","again":true}"#,
    ] {
        lane_log(
            &root,
            &[
                r#"{"event":"batch","batch":"b1"}"#,
                r#"{"event":"stop","batch":"b1","why":"arbiter"}"#,
                on,
            ],
        );
        let said = asked(&e).stderr;
        assert!(said.contains("its batch b1 is open"), "{on}: {said}");
    }
    // landed, then opened again by a run, then landed: no batch open, the lock file free
    lane_log(
        &root,
        &[
            r#"{"event":"batch","batch":"b1"}"#,
            r#"{"event":"landed","batch":"b1"}"#,
            r#"{"event":"run","batch":"b1","code":1}"#,
            r#"{"event":"landed","batch":"b1"}"#,
            r#"{"event":"owed","batch":"b9"}"#,
        ],
    );
    let done = asked(&e);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains("are removed (the lane retires)"));
    assert!(!land.exists() && !e.cache.join("land").exists());
    assert!(!registry(&root).contains("\"lane\""), "{}", registry(&root));
    // adopted again, and gone from disk: the drop takes it
    worktree(&root, &land);
    assert_eq!(run(&words(&["adopt", &land_text]), &root, &e).code, 0);
    git(&root, &["worktree", "remove", "--force", &land_text]);
    let late = asked(&e);
    assert!(late.code == 0 && !registry(&root).contains("\"lane\""));
}
