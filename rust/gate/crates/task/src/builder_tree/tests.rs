//! The builder pool on a real repository and its worktrees (feature 451 T285): a tree handed out warm, a landed tree's edits no
//! hold, a cold tree made only when none is free, the cap, the release that never fails a landing, the drop and the adoption.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_gate_core::write_executable;
use l7r_shared::builder_pool;

use super::{run, Env};
use crate::tests::{repo, root_of};

pub(crate) fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

pub(crate) fn env(dir: &Path) -> Env {
    Env {
        cache: dir.join("cache"),
        cap: 2,
        builders: 3,
        now: "2026-11-26T12:00:00Z".to_owned(),
        lock_tries: 1,
        discard: String::new(),
        reason: String::new(),
        guard_secs: "5".to_owned(),
        prewarm: true,
        // a release's pre-warm (468 T240) is its own tests', `prewarm_idle.rs`: the others count the handouts' pre-warms
        prewarm_idle: false,
        sampler: Vec::new(),
        lane_tree: String::new(),
        apply: Vec::new(),
        // phase 1's base: these worlds have no origin (461 T22's tests set it)
        origin: false,
        staged: false,
        develop: false,
        land: Vec::new(),
        knobs: String::new(),
        sched: String::new(),
        repair_hand: String::new(),
        lane_agent: false,
        tools: dir.join("tools"),
        cgroup: dir.join("cgroup"),
        proc: dir.join("proc"),
    }
}

/// The fixture's clone with a guard wrapper committed, which leaves `<tree>.guard-built` beside the tree it runs from.
pub(crate) fn world(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf) {
    let dir = repo(tag);
    let root = root_of(&dir);
    std::fs::create_dir_all(root.join("scripts/hooks")).unwrap();
    write_executable(
        &root.join("scripts/hooks/l7r-guard.sh"),
        "#!/bin/sh\n[ \"$L7R_GUARD_PRINT_FRESH\" = 1 ] && [ \"$L7R_GUARD_BUILD_SECS\" = 5 ] && touch \"$(cd \"$(dirname \"$0\")/../..\" && pwd).guard-built\"\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the guard wrapper"]);
    (dir, root)
}

pub(crate) fn pool_of(root: &Path) -> Vec<builder_pool::Tree> {
    builder_pool::read(&root.join(".git"))
}

#[test]
fn a_tree_is_made_cold_handed_out_again_warm_and_survives_its_landing() {
    let (dir, root) = world("pool-take");
    let e = env(&dir);
    // none in the pool: one made, held, said to be cold, its guard built
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    let b1 = dir.join("repo-b1");
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert_eq!(first.stdout, format!("{}\n", b1.display()));
    assert!(
        first.stderr.contains("is NEW and held by 9001 T01: COLD"),
        "{}",
        first.stderr
    );
    assert!(
        first.stderr.contains("its guard binary is built")
            && dir.join("repo-b1.guard-built").exists()
    );
    assert_eq!(pool_of(&root)[0].holder(), "9001 T01");
    assert!(!root.join(".git/builder-pool.lock").exists());
    // asked again by its task, from the tree itself: the same tree
    let again = run(&words(&["take", "T01", "9001"]), &b1, &e);
    assert_eq!(
        (again.code, again.stdout.as_str()),
        (0, first.stdout.as_str())
    );
    assert!(again.stderr.contains("9001 T01 already holds it"));
    // the builder's work, carried to the clone and landed there: the tree still holds the same edits, uncommitted
    put(&b1, "scripts/a.py", "x = 2\n");
    put(&b1, "scripts/new.py", "y = 1\n");
    put(&root, "scripts/a.py", "x = 2\n");
    put(&root, "scripts/new.py", "y = 1\n");
    commit(&root, "scripts/landed.py", "z = 1\n");
    std::fs::create_dir_all(e.cache.join("repo-b1/tool")).unwrap();
    let landed = run(&words(&["landed", "9001", "T01", "T02"]), &root, &e);
    assert_eq!(landed.code, 0);
    assert!(landed.stdout.contains("is free (9001 T01 released), the tree and its build cache left in place, at the clone's HEAD"), "{}", landed.stdout);
    assert!(b1.join("scripts/landed.py").exists() && e.cache.join("repo-b1/tool").is_dir());
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    // a task that holds none: quiet
    let none = run(&words(&["release", "T07"]), &root, &e);
    assert_eq!(
        (none.code, none.stdout.as_str()),
        (0, "builder-tree: T07 holds no pool tree\n")
    );
    // the next task gets the same tree, warm, at the clone's new HEAD
    commit(&root, "scripts/later.py", "w = 1\n");
    let next = run(&words(&["take", "T02,T03", "specs/9001-x/"]), &root, &e);
    assert_eq!(next.stdout, first.stdout);
    assert!(
        next.stderr
            .contains("held by 9001 T02,T03, at the clone's HEAD")
            && next.stderr.contains("warm"),
        "{}",
        next.stderr
    );
    assert!(b1.join("scripts/later.py").exists());
    assert_eq!(pool_of(&root).len(), 1);
    let listed = run(&words(&["list"]), &root, &e);
    assert!(
        listed
            .stdout
            .starts_with("builder-trees: 1 of 2 (the cap, L7R_BUILDER_POOL)"),
        "{}",
        listed.stdout
    );
    assert!(
        listed
            .stdout
            .contains("repo-b1  9001 T02,T03  since 2026-11-26T12:00:00Z  cache ")
            && !listed.stdout.contains("cache none")
    );
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert_eq!(log.lines().count(), 3, "{log}");
    // each line names the builder count the pool ran at (461 T189), so a later report reads it, not the knob then
    assert!(log.lines().all(|l| l.contains("\"builders\":3")), "{log}");
}

#[test]
fn a_discard_takes_a_free_tree_over_its_work_and_no_cold_one_is_made_past_it() {
    let (dir, root) = world("pool-held");
    let mut e = env(&dir);
    let b1 = dir.join("repo-b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    for n in 0..7 {
        put(&b1, &format!("scripts/w{n}.py"), "unlanded\n");
    }
    put(&b1, "scripts/a.py", "x = 3\n");
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    assert!(freed.stdout.contains("left as it is, holding uncommitted work that is not in the clone's HEAD (scripts/a.py, ") && freed.stdout.contains(" and 3 more)"), "{}", freed.stdout);
    // the discard needs its reason, then takes the tree over the work, pinning none of it (470 T28: without one it is pinned,
    // `tests/pin.rs`)
    e.discard = "no".to_owned();
    assert!(run(&words(&["take", "T02", "9001"]), &root, &e)
        .stderr
        .contains("DISCARD needs a reason"));
    e.discard = "the probe is done".to_owned();
    let taken = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    assert!(std::fs::read_to_string(root.join(".git/builder-pool.log"))
        .unwrap()
        .contains("\"event\":\"discard\""));
    assert_eq!(git(&root, &["for-each-ref", "refs/l7r/keep"]), "");
    assert!(!dir.join("repo-b2").exists());
    // a holder that died left the lock: the next command takes its turn
    put(&root, ".git/builder-pool.lock", "");
    e.discard.clear();
    // a second tree while the first is held, then the cap, naming who holds each
    let second = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(
        second.stdout,
        format!("{}\n", dir.join("repo-b2").display())
    );
    let full = run(&words(&["take", "T04", "9001"]), &root, &e);
    assert_eq!(full.code, 2);
    assert!(
        full.stderr.contains("at its cap of 2")
            && full.stderr.contains("repo-b1  held by 9001 T02 since")
            && full.stderr.contains("repo-b2  held by 9001 T03"),
        "{}",
        full.stderr
    );
    // a feature that is not the holder's releases nothing; a tree gone from disk is named, never handed out
    assert!(run(&words(&["release", "T03", "77"]), &root, &e)
        .stdout
        .contains("holds no pool tree"));
    run(&words(&["release", "T02 T03"]), &root, &e);
    std::fs::rename(dir.join("repo-b1"), dir.join("moved")).unwrap();
    let gone = run(&words(&["take", "T05", "9001"]), &root, &e);
    assert_eq!(gone.stdout, format!("{}\n", dir.join("repo-b2").display()));
    assert!(
        gone.stderr
            .contains("repo-b1 is in the pool and gone from disk - make builder-tree-drop"),
        "{}",
        gone.stderr
    );
    assert!(run(&words(&["list"]), &root, &e)
        .stdout
        .contains("cache none  GONE from disk"));
    run(&words(&["release", "T05"]), &root, &e);
    assert_eq!(pool_of(&root).iter().filter(|t| t.free()).count(), 2);
}

#[test]
fn a_tree_goes_only_by_the_drop_with_its_cache_and_its_reason() {
    let (dir, root) = world("pool-drop");
    let mut e = env(&dir);
    let b1 = dir.join("repo-b1");
    let b1_text = b1.to_string_lossy().into_owned();
    run(&words(&["take", "T01", "9001"]), &root, &e);
    std::fs::create_dir_all(e.cache.join("repo-b1/debug")).unwrap();
    assert!(run(&words(&["drop", &b1_text]), &root, &e)
        .stderr
        .contains("REASON needs two words"));
    e.reason = "the pool shrinks".to_owned();
    assert!(run(&words(&["drop", "/nowhere"]), &root, &e)
        .stderr
        .contains("is not a pool tree"));
    let held = run(&words(&["drop", &b1_text]), &root, &e);
    assert!(
        held.stderr
            .contains("is held by 9001 T01 - make builder-tree-release T=T01 first"),
        "{}",
        held.stderr
    );
    run(&words(&["release", "T01"]), &root, &e);
    put(&b1, "scripts/probe.py", "p\n");
    let done = run(&words(&["drop", &b1_text]), &root, &e);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains("are removed (the pool shrinks)")
            && done
                .stdout
                .contains("uncommitted work went with it: scripts/probe.py"),
        "{}",
        done.stdout
    );
    assert!(!b1.exists() && !e.cache.join("repo-b1").exists() && pool_of(&root).is_empty());
    // one already gone from disk drops too
    run(&words(&["take", "T02", "9001"]), &root, &e);
    run(&words(&["release", "T02"]), &root, &e);
    std::fs::remove_dir_all(&b1).unwrap();
    let late = run(&words(&["drop", &b1_text]), &root, &e);
    assert!(
        late.code == 0 && !late.stdout.contains("uncommitted work") && pool_of(&root).is_empty()
    );
}

#[test]
fn a_tree_made_before_the_pool_is_adopted_under_its_own_name() {
    let (dir, root) = world("pool-adopt");
    let e = env(&dir);
    let old = dir.join("repo-t269");
    let old_text = old.to_string_lossy().into_owned();
    for name in ["repo-t269", "repo-review", "repo-t270", "repo-t271"] {
        git(
            &root,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &dir.join(name).to_string_lossy(),
                "HEAD",
            ],
        );
    }
    for not in [
        root.to_string_lossy().into_owned(),
        dir.join("repo-review").to_string_lossy().into_owned(),
        "/nowhere".to_owned(),
    ] {
        let said = run(&words(&["adopt", &not]), &root, &e);
        assert!(
            said.code == 2 && said.stderr.contains("is not a builder's worktree"),
            "{}",
            said.stderr
        );
    }
    let held = run(&words(&["adopt", &old_text, "T285", "451"]), &root, &e);
    assert_eq!(held.stdout, format!("builder-tree-adopt: {old_text} joins the pool under its own name (451 T285), its build cache as it is\n"));
    assert!(run(&words(&["adopt", &old_text]), &root, &e)
        .stderr
        .contains("already in the pool"));
    let free = run(
        &words(&["adopt", &dir.join("repo-t270").to_string_lossy()]),
        &root,
        &e,
    );
    assert!(free.stdout.contains("(free)"), "{}", free.stdout);
    assert!(run(
        &words(&["adopt", &dir.join("repo-t271").to_string_lossy()]),
        &root,
        &e
    )
    .stderr
    .contains("at its cap of 2"));
    // the adopted free tree is the one handed out
    assert_eq!(
        run(&words(&["take", "T09", "9001"]), &root, &e).stdout,
        format!("{}\n", dir.join("repo-t270").display())
    );
}

#[test]
fn what_cannot_be_done_says_so_and_a_landing_s_release_never_fails() {
    let (dir, root) = world("pool-fail");
    let e = env(&dir);
    let outside = dir.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    // `GIT_CEILING_DIRECTORIES` is not needed: the fixture's scratch is under no repository
    let lost = run(&words(&["take", "T01", "9001"]), &outside, &e);
    assert_eq!(
        (lost.code, lost.stderr.as_str()),
        (2, "builder-tree: not in a git repository\n")
    );
    let landing = run(&words(&["landed", "9001", "T01"]), &outside, &e);
    assert_eq!(landing.code, 0);
    assert!(landing
        .stderr
        .starts_with("builder-tree: the release failed - the landing stands:"));
    for bad in [
        &["take"][..],
        &["release"],
        &["landed", "9001"],
        &["drop"],
        &["adopt"],
        &["nonsense"],
        &[],
    ] {
        let said = run(&words(bad), &root, &e).stderr;
        assert!(said.starts_with("usage: l7r-gate builder-tree"), "{bad:?}");
    }
    assert!(super::cli(&[], &root).stderr.starts_with("usage:"));
    // a hold names its feature, so every hold is one the handout's freeing step reads
    let old = dir.join("repo-old").to_string_lossy().into_owned();
    for unnamed in [&["take", "T01"][..], &["adopt", &old, "T01"]] {
        let no = run(&words(unnamed), &root, &e);
        assert_eq!((no.code, no.stderr.as_str()), (2, super::NO_FEATURE));
    }
    assert!(pool_of(&root).is_empty());
    assert_eq!(super::size_word(""), "?");
    assert_eq!(super::size_word("8.1G\t/x\n"), "8.1G");
    // a guard that does not build is said, the tree still handed out, with what builds it next: the disk floor's bounded build
    // (451 T286), not the hook wrapper's 45 s limit (451 T448)
    git(&root, &["rm", "-q", "scripts/hooks/l7r-guard.sh"]);
    git(&root, &["commit", "-qm", "no wrapper"]);
    let made = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert!(
        made.code == 0 && made.stderr.contains("its guard binary did NOT build"),
        "{}",
        made.stderr
    );
    assert!(made.stderr.contains("the disk floor of its first `make closing-checks`, `make done` or `make land` builds it, waiting up to L7R_GUARD_COLD_SECS (600 s) for another call's build"), "{}", made.stderr);
    assert!(!made.stderr.contains("45 s limit"), "{}", made.stderr);
    // the registry unwritable: a release says so and fails, a landing's says so and does not
    let registry = root.join(".git/builder-pool.json");
    let kept = std::fs::read_to_string(&registry).unwrap();
    let block = |on: bool| {
        let tmp = root.join(".git/builder-pool.json.tmp");
        if on {
            std::fs::create_dir_all(tmp.join("x")).unwrap();
        } else {
            std::fs::remove_dir_all(tmp).unwrap();
        }
    };
    block(true);
    let failed = run(&words(&["release", "T01"]), &root, &e);
    assert!(
        failed.code == 1 && failed.stderr.contains("builder-pool.json"),
        "{}",
        failed.stderr
    );
    let stands = run(&words(&["landed", "9001", "T01"]), &root, &e);
    assert_eq!(stands.code, 0);
    assert!(
        stands
            .stderr
            .starts_with("builder-tree: the release failed - the landing stands: builder-tree: "),
        "{}",
        stands.stderr
    );
    block(false);
    std::fs::write(&registry, kept).unwrap();
    // git cannot make the next tree where its place is taken by a registered path's twin: the clones directory read-only
    let lock_dir =
        |mode: u32| std::fs::set_permissions(&*dir, std::fs::Permissions::from_mode(mode)).unwrap();
    lock_dir(0o555);
    let refused = run(&words(&["take", "T02", "9001"]), &root, &e);
    lock_dir(0o755);
    assert!(
        refused.code == 2 && refused.stderr.contains("git worktree add could not make"),
        "{}",
        refused.stderr
    );
}

#[test]
fn a_tree_whose_tasks_are_ticked_under_it_stays_held_across_a_handout() {
    // RED FIRST (468 T172, tier review f237): a ticked task's tree was freed at the next handout, so a repair or ALREADY_BUILT
    // builder still working on it - its task ticked by the lane, by hand or by a moot tick - was refused its hand-in ("holds no
    // pool tree"), as b2 and b3 were on 2026-12-05. A held tree is freed only by its builder's make builder-done or by make
    // builder-tree-release; the handout names it with that release and leaves it held.
    let (dir, root) = world("pool-landed");
    let e = env(&dir);
    // T09 is ticked in the fixture's tasks.md, as a land-batch, a hand tick or a moot tick leaves it while its builder works
    let first = run(&words(&["take", "T09", "9001"]), &root, &e);
    put(&root, "specs/9001-x/tasks-done.md", "- [X] T08 archived\n");
    // 451 T537: the archive split into parts, T08 is read there
    l7r_shared::speckit::archive::fold(&root.join("specs/9001-x"), true).unwrap();
    assert!(!root.join("specs/9001-x/tasks-done.md").exists());
    // (461 T151) the round arbiter's fix its builder's hand-in kept pending stays while the tree is held
    let pending = root.join(".git/arbiter-fix-landing.json");
    let entry = serde_json::json!([{"trigger": "ask:f", "feature": "9001-x", "task": "T09", "tree": first.stdout.trim()}]);
    std::fs::write(&pending, entry.to_string()).unwrap();
    let again = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(again.stdout, format!("{}\n", dir.join("repo-b2").display()));
    assert!(again.stderr.contains(&format!("builder-tree: {} is held by 9001 T09, whose tasks are all ticked: left held - its builder's make builder-done frees it, or make builder-tree-release T=T09 F=9001 once that builder has ended\n", first.stdout.trim())), "{}", again.stderr);
    assert!(pending.exists());
    assert_eq!(pool_of(&root)[0].holder(), "9001 T09");
    // the release the line names frees it, and drops the fix its hand-in never carried
    let freed = run(&words(&["release", "T09", "9001"]), &root, &e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(
        freed
            .stdout
            .contains("arbiter-fix: ask:f is no longer pending on 9001-x T09"),
        "{}",
        freed.stdout
    );
    assert!(!pending.exists());
    // an archived task's tree is named and held alike, and the freed tree is the next handout's
    let other = run(&words(&["release", "T02", "9001"]), &root, &e);
    assert_eq!(other.code, 0, "{}", other.stderr);
    let b2 = run(&words(&["take", "T08", "9001"]), &root, &e);
    assert_eq!(b2.stdout, first.stdout);
    let next = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(next.stdout, format!("{}\n", dir.join("repo-b2").display()));
    assert!(
        next.stderr
            .contains("is held by 9001 T08, whose tasks are all ticked: left held"),
        "{}",
        next.stderr
    );
    // a held tree gone from disk is released as gone, never called at the clone's HEAD
    std::fs::remove_dir_all(dir.join("repo-b2")).unwrap();
    let gone = run(&words(&["release", "T03", "9001"]), &root, &e);
    assert_eq!(gone.code, 0, "{}", gone.stderr);
    assert!(gone.stdout.contains("GONE from disk"), "{}", gone.stdout);
    assert!(pool_of(&root)[1].free());
}

/// The fixture's clone with a gate wrapper too, which notes its words in `<tree>.prewarm` beside the tree it runs from.
pub(super) fn warm_world(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf) {
    let (dir, root) = world(tag);
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    write_executable(
        &root.join("scripts/gates/l7r-gate.sh"),
        "#!/bin/sh\necho \"$@ in $(pwd)\" >> \"$(cd \"$(dirname \"$0\")/../..\" && pwd).prewarm\"\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the gate wrapper"]);
    (dir, root)
}

/// The pre-warms the pool's log says were started.
fn prewarms(root: &Path) -> usize {
    std::fs::read_to_string(root.join(".git/builder-pool.log"))
        .unwrap()
        .lines()
        .filter(|l| l.contains("\"event\":\"prewarm\""))
        .count()
}

#[test]
fn a_warm_handout_starts_the_pre_warm_of_what_moved_since_the_tree_s_last_handout() {
    let (dir, root) = warm_world("pool-prewarm");
    let mut e = env(&dir);
    let b1 = dir.join("repo-b1");
    // a cold tree: nothing to warm it for, and its handout is what the next is measured from
    let cold = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert!(!cold.stderr.contains("pre-warm"), "{}", cold.stderr);
    let first = git(&root, &["rev-parse", "HEAD"]);
    // others land a crate's edit; the release brings the tree to it, so the tree's HEAD at the next handout says nothing moved
    commit(&root, "rust/a/src/lib.rs", "//! x\n");
    run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_eq!(
        git(&b1, &["rev-parse", "HEAD"]),
        git(&root, &["rev-parse", "HEAD"])
    );
    let warm = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(
        (warm.code, warm.stdout.as_str()),
        (0, format!("{}\n", b1.display()).as_str())
    );
    let log = root.join(".git/worktrees/repo-b1/prewarm.log");
    assert!(warm.stderr.contains(&format!("builder-tree: pre-warming it in the background - the test builds of the crates moved since its cache was last warm ({}); log {} (L7R_PREWARM=0 for none)", &first[..10], log.display())), "{}", warm.stderr);
    assert_eq!(prewarms(&root), 1);
    // the tree's own gate was started in the tree, told the commit, and was not waited for
    let marker = dir.join("repo-b1.prewarm");
    let began = std::time::Instant::now();
    // a wait that sleeps before each read, so every line runs whether the marker is written yet or not (lane-23's cover red)
    let mut said = String::new();
    while said.is_empty() && began.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        said = std::fs::read_to_string(&marker).unwrap_or_default();
    }
    assert_eq!(
        said,
        format!("rust prewarm --since {first} in {}\n", b1.display())
    );
    assert!(log.is_file());
    // the stand-in pre-warm says it built everything, as a real one that ended green does (470 T08)
    std::fs::write(
        root.join(".git/worktrees/repo-b1/prewarm-built"),
        format!("{}\n", git(&b1, &["rev-parse", "HEAD"])),
    )
    .unwrap();
    // a handout after commits that moved no crate's build starts none
    commit(&root, "docs/a.md", "words\n");
    run(&words(&["release", "T02", "9001"]), &root, &e);
    let same = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert!(same.stderr.contains("builder-tree: nothing to pre-warm - no crate's build moved since the tree's cache was last warm ("), "{}", same.stderr);
    assert_eq!(prewarms(&root), 1);
    // off at the knob: none, whatever moved
    commit(&root, "rust/a/src/lib.rs", "//! y\n");
    run(&words(&["release", "T03", "9001"]), &root, &e);
    e.prewarm = false;
    let off = run(&words(&["take", "T04", "9001"]), &root, &e);
    assert!(
        off.code == 0
            && off
                .stderr
                .contains("builder-tree: no pre-warm (L7R_PREWARM=0)"),
        "{}",
        off.stderr
    );
    assert_eq!(prewarms(&root), 1);
    e.prewarm = true;
    // a tree with no handout on record is measured from where it stood: brought on by its release, nothing
    commit(&root, "rust/a/src/lib.rs", "//! z\n");
    run(&words(&["release", "T04", "9001"]), &root, &e);
    std::fs::remove_file(root.join(".git/worktrees/repo-b1/prewarm-base")).unwrap();
    std::fs::remove_file(root.join(".git/worktrees/repo-b1/prewarm-built")).unwrap();
    let unknown = run(&words(&["take", "T05", "9001"]), &root, &e);
    assert!(
        unknown.stderr.contains("nothing to pre-warm"),
        "{}",
        unknown.stderr
    );
    // a pre-warm that cannot start - the tree has no gate wrapper - fails no handout
    std::fs::remove_file(root.join("scripts/gates/l7r-gate.sh")).unwrap();
    git(&root, &["add", "-A"]);
    commit(&root, "rust/a/src/lib.rs", "//! w\n");
    run(&words(&["release", "T05", "9001"]), &root, &e);
    let broken = run(&words(&["take", "T06", "9001"]), &root, &e);
    assert_eq!(
        (broken.code, broken.stdout.as_str()),
        (0, format!("{}\n", b1.display()).as_str())
    );
    assert!(
        broken
            .stderr
            .contains("builder-tree: its pre-warm did not start (")
            && broken.stderr.contains("the handout stands"),
        "{}",
        broken.stderr
    );
    assert_eq!(prewarms(&root), 1);
}

#[test]
fn a_handout_asks_for_the_clone_s_sampler_and_never_fails_on_it() {
    let (dir, root) = world("pool-sampler");
    let mut e = env(&dir);
    // the gate's `measure sampler start`, stood in for: it says where it ran, on standard error, and fails
    let stub = dir.join("sampler-start");
    write_executable(
        &stub,
        "#!/bin/sh\necho \"sampler: asked with $* in $(pwd)\" >&2\nexit 1\n",
    );
    e.sampler = words(&[&stub.to_string_lossy(), "measure", "sampler", "start"]);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    let said = format!(
        "sampler: asked with measure sampler start in {}\n",
        root.display()
    );
    assert_eq!(first.code, 0);
    assert!(first.stderr.ends_with(&said), "{}", first.stderr);
    // a handout that is refused asks for none
    let none = run(&words(&["take", "T02", ""]), &root, &e);
    assert_eq!((none.code, none.stderr.contains("sampler:")), (2, false));
    // a program that is not there: said, and the handout stands
    e.sampler = words(&["/no/such/gate"]);
    let again = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(again.code, 0);
    let not_asked = "the memory sampler was not asked for (/no/such/gate: ";
    assert!(again.stderr.contains(not_asked));
    // the words: the gate binary's own `measure sampler start`; none at the knob's 0 or with no binary known
    let gate = || Some(std::path::PathBuf::from("/x/l7r-gate"));
    let asked = super::sampler_words(gate(), "");
    assert_eq!(
        asked,
        words(&["/x/l7r-gate", "measure", "sampler", "start"])
    );
    assert_eq!(super::sampler_words(gate(), "1"), asked);
    assert!(super::sampler_words(gate(), "0").is_empty());
    assert!(super::sampler_words(None, "").is_empty());
    // the apply's words (461 T09): the gate binary's no-commit carry, T05's door; none with no binary known
    assert_eq!(
        super::apply_words(gate()),
        words(&["/x/l7r-gate", "land", "--carry", "--no-commit"])
    );
    assert!(super::apply_words(None).is_empty());
    // the land doors' words (461 T134)
    assert_eq!(super::land_words(gate()), words(&["/x/l7r-gate", "land"]));
    assert!(super::land_words(None).is_empty());
}

#[test]
fn a_warm_handout_empties_the_tree_s_store_of_rendered_messages() {
    // 451 T486: a pool tree's `<git dir>/hooks-test/messages` outlived its handout, so `make guard-messages` there named wordings its
    // new HEAD does not render (T485's two keys, a pre-T282 wording; t269's nine of T483's uncarried edit)
    let (dir, root) = world("pool-messages");
    let e = env(&dir);
    let b1 = dir.join("repo-b1");
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    let store = super::tree_git_dir(&b1)
        .unwrap()
        .join("hooks-test/messages");
    put(
        &store,
        "escalation-hooks.sh.jsonl",
        "{\"key\": \"a01405381091d548\"}\n",
    );
    assert_eq!(run(&words(&["release", "T01", "9001"]), &root, &e).code, 0);
    assert_eq!(run(&words(&["take", "T02", "9001-x"]), &root, &e).code, 0);
    assert!(!store.join("escalation-hooks.sh.jsonl").exists());
}

#[test]
fn from_phase_two_s_base_a_handout_waits_until_the_clone_s_own_commits_are_pushed() {
    // 461 T22, plan D13: the hand-in applies onto origin/main, so a tree handed out over the clone's unpushed commits would build on
    // work its hand-in's base lacks
    let (dir, root) = world("pool-unpushed");
    let mut e = env(&dir);
    e.origin = true;
    // the world's guard-wrapper commit is the clone's own: origin/main lacks it
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    let push = format!(
        "push them first: {}/scripts/sync-with-main.sh done, then make builder-tree again\n",
        root.display()
    );
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) origin/main lacks")
            && said.stderr.ends_with(&push)
    );
    assert!(pool_of(&root).is_empty());
    // phase 1's base hands it out as before
    e.origin = false;
    let clone_base = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(clone_base.code, 0);
    // pushed, the handout goes ahead at phase 2's base
    git(&root, &["push", "-q", "origin", "main"]);
    e.origin = true;
    assert_eq!(run(&words(&["take", "T01", "9001"]), &root, &e).code, 0);
    // an origin/main the clone cannot read refuses too, naming the fetch
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let unread = run(&words(&["take", "T03", "9001"]), &root, &e);
    assert_eq!(unread.code, 2);
    assert!(
        unread.stderr.contains("origin/main cannot be read in")
            && unread
                .stderr
                .contains(&format!("git -C {} fetch origin", root.display()))
    );
}

/// 461 T130, plan D19 and D17's table: the handout reads the CLONE'S switch record - D13 on at every hand-in base but `clone`
/// (so at `staged`), a start base of `develop` read (built by T134), the old variable refused naming `make tiers`.
#[test]
fn the_handout_reads_the_clone_s_knobs_and_refuses_the_old_variable() {
    let (dir, root) = world("pool-knobs");
    let common = root.join(".git").to_string_lossy().into_owned();
    let record = |body: &str| {
        std::fs::create_dir_all(root.join("dev")).unwrap();
        std::fs::write(root.join("dev/switches.json"), body).unwrap();
    };
    // no record, and outside a repository: today's - D13 on, a tree handed out
    assert_eq!(super::knobs(&common, ""), (true, false, String::new()));
    assert_eq!(super::knobs("", ""), (true, false, String::new()));
    for (base, origin) in [
        ("clone", false),
        ("origin", true),
        ("staged", true),
        ("soon", true),
    ] {
        record(&format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}"));
        assert_eq!(super::knobs(&common, ""), (origin, false, String::new()));
        // 464 T61: only `staged` files onto staging
        assert_eq!(super::env::staged(&common), base == "staged");
    }
    assert!(!super::env::staged(""));
    let given = super::knobs(&common, "clone").2;
    assert!(
        given.starts_with("HAND_IN_BASE=clone is no longer read from the environment (461 T130)")
    );
    record("{\"start-base\": {\"state\": \"develop\"}}");
    assert_eq!(super::knobs(&common, ""), (true, true, String::new()));
    record("{\"start-base\": {\"state\": \"staging\"}}");
    assert!(super::knobs(&common, "")
        .2
        .starts_with("start-base takes origin, develop, not \"staging\""));
    // the handout says it and hands nothing out; with the knob back, it hands a tree out
    let mut e = env(&dir);
    e.knobs = given.clone();
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    assert_eq!(
        said.stderr,
        format!("builder-tree: refused - no tree handed out: {given}\n")
    );
    assert!(pool_of(&root).is_empty());
    e.knobs = String::new();
    assert_eq!(run(&words(&["take", "T01", "9001"]), &root, &e).code, 0);
    // the process's own reading: this test's working directory is a tree of some clone or none, and either way it reads
    let live = Env::live();
    assert!(live.knobs.is_empty() || live.knobs.contains("make tiers SET="));
}

mod check;
mod count;
mod credentials;
mod develop;
mod filed;
mod gone;
mod grow;
mod lane;
mod layout;
mod memuse;
mod park;
mod pause;
mod pids;
mod pin;
mod prewarm_built;
mod prewarm_cover;
mod prewarm_idle;
mod repair;
mod staging_start;
mod unstarted;

/// 461 T155: a batch's fix-up is handed out AT the batch's ref (`take ... at=<ref>`) - a cold tree and a warm one alike - and
/// builds on no done commit: the batch's tasks' done refs wait on the lane, and applied over the batch they would stand twice. A
/// ref naming no commit hands nothing out.
#[test]
fn a_fix_up_s_tree_is_handed_out_at_the_batch_s_ref_and_builds_on_no_done_commit() {
    let (dir, root) = world("at-batch");
    let mut e = env(&dir);
    // an apply program that never ends verified: any handout that builds on a done commit is refused
    e.apply = vec!["false".to_owned()];
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let made = |m: &str| git(&root, &["commit-tree", &tree_of, "-p", "HEAD", "-m", m]);
    let done = made("9001 T01: its change");
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &done]);
    let batch = made("the batch as carried");
    let at = "refs/l7r/batch/9001-1";
    git(&root, &["update-ref", at, &batch]);
    let take = |last: &str| run(&words(&["take", "T01", "9001", last]), &root, &e);
    // no such ref: refused, nothing held
    let none = take("at=refs/l7r/batch/9001-9");
    assert_eq!(none.code, 2);
    assert!(none
        .stderr
        .contains("refs/l7r/batch/9001-9 names no commit in"));
    assert!(pool_of(&root).is_empty());
    // cold, at the ref: the new tree stands at the batch's commit
    let cold = take("at=refs/l7r/batch/9001-1");
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    let tree = PathBuf::from(cold.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), batch);
    let stands = format!(
        "builder-tree: it stands at {at}, the batch as the lane carried it ({})\n",
        &batch[..10]
    );
    assert!(cold.stderr.contains(&stands), "{}", cold.stderr);
    // warm, at the ref: brought there from the clone's HEAD its release left it at
    run(&words(&["release", "T01", "9001"]), &root, &e);
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), batch);
    // the same take at the clone's HEAD builds on T01's done commit, and is refused where that apply fails
    let plain = take("");
    assert_eq!(plain.code, 2, "{}", plain.stderr);
    assert!(plain.stderr.contains("could not build on"));
    let warm = take("at=refs/l7r/batch/9001-1");
    assert_eq!(warm.code, 0, "{}", warm.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), batch);
    let held = format!(
        "is held by 9001 T01, at {at}, the batch as the lane carried it ({}), its build cache kept: warm",
        &batch[..10]
    );
    assert!(warm.stderr.contains(&held), "{}", warm.stderr);
    assert!(!warm.stderr.contains("builds on"), "{}", warm.stderr);
}

#[test]
fn a_handout_leaves_the_clone_and_every_pool_tree_with_git_s_large_tree_settings() {
    // RED FIRST (462 T594): none was set at any handout. Cold, the clone's config gets each and the new tree reads it; warm, a
    // setting taken off the clone is put back, and the one still held is not written twice
    let (dir, root) = world("pool-large");
    let e = env(&dir);
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    let b1 = dir.join("repo-b1");
    for (key, value) in super::large::SETTINGS {
        assert_eq!(git(&root, &["config", "--local", "--get", key]), value);
        assert_eq!(git(&b1, &["config", "--get", key]), value);
    }
    // no watcher: this container's git has none to run
    let fsmonitor = l7r_gate_core::spawn::output(std::process::Command::new("git").args([
        "-C",
        &b1.to_string_lossy(),
        "config",
        "--get",
        "core.fsmonitor",
    ]))
    .unwrap();
    assert_eq!(fsmonitor.status.code(), Some(1));
    let released = run(&words(&["release", "T01"]), &root, &e);
    assert_eq!(released.code, 0, "{}", released.stdout);
    git(
        &root,
        &["config", "--local", "--unset", "core.untrackedCache"],
    );
    let warm = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(warm.stdout, first.stdout, "{}", warm.stderr);
    assert_eq!(
        git(&b1, &["config", "--get", "core.untrackedCache"]),
        "true"
    );
    assert_eq!(
        git(
            &root,
            &["config", "--local", "--get-all", "feature.manyFiles"]
        ),
        "true"
    );
}

/// The stand-in for the gate binary's `land --keep` door (464 T03): its words written to `keep-args` beside the tree's clone, the
/// path `rust/lib.rs` on stdout and `code` its exit.
fn keep_door(dir: &Path, code: i32) -> Vec<String> {
    let script = dir.join(format!("keep-door-{code}"));
    let args = dir.join("keep-args");
    write_executable(
        &script,
        &format!(
            "#!/bin/sh\necho \"$@\" > {}\necho rust/lib.rs\necho \"keep: said\" >&2\nexit {code}\n",
            args.display()
        ),
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

/// 464 T03: a staged integrate repair's handout stands AT `staging` (`at=refs/heads/staging`), builds on no done commit - a
/// revert's failing change's would be applied - and runs the land crate's `--keep` door in the tree, its conflict left and said;
/// a door that refuses, or a keep of no form, hands nothing out and holds nothing, cold or warm.
#[test]
fn a_staged_repair_s_tree_stands_at_staging_and_keeps_its_merge_or_revert_in_conflict() {
    let (dir, root) = world("keep-staged");
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let made = |m: &str| git(&root, &["commit-tree", &tree_of, "-p", "HEAD", "-m", m]);
    let done = made("9001 T01: the failing change");
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &done]);
    let staging = made("staging's tip");
    git(&root, &["update-ref", "refs/heads/staging", &staging]);
    let main = "a".repeat(40);
    let e = |code: i32| Env {
        // an apply that never ends verified: a handout that built on T01's done commit would be refused
        apply: vec!["false".to_owned()],
        land: keep_door(&dir, code),
        ..env(&dir)
    };
    let take = |t: &str, f: &str, keep: &str, e: &Env| {
        run(
            &words(&["take", t, f, "at=refs/heads/staging", keep]),
            &root,
            e,
        )
    };
    let args = || std::fs::read_to_string(dir.join("keep-args")).unwrap_or_default();
    // a refusing door, cold: nothing handed out, nothing held
    let no = take("r1", "main", &format!("keep=merge:{main}"), &e(2));
    assert_eq!(no.code, 2, "{}", no.stderr);
    assert!(
        no.stderr
            .contains("the repair's merge of aaaaaaaaaa could not be applied in"),
        "{}",
        no.stderr
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a main conflict, warm: at staging, the door asked to merge main, its paths said
    let r = take("r1", "main", &format!("keep=merge:{main}"), &e(3));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = PathBuf::from(r.stdout.trim());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
    assert_eq!(args(), format!("land --keep merge {main}\n"));
    assert!(
        r.stderr
            .contains(&format!("at refs/heads/staging's tip ({})", &staging[..10])),
        "{}",
        r.stderr
    );
    assert!(r.stderr.contains("builder-tree: keep: said\nbuilder-tree: left unmerged for the builder: rust/lib.rs (resolve each"), "{}", r.stderr);
    assert_eq!(pool_of(&root)[0].holder(), "main r1");
    run(&words(&["release", "r1", "main"]), &root, &e(0));
    // a revert, the failing change's own task: no build on its done commit, the door asked to revert it
    let r = take("T01", "9001", &format!("keep=revert:{done}"), &e(0));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(args(), format!("land --keep revert {done}\n"));
    assert!(!r.stderr.contains("builds on"), "{}", r.stderr);
    assert!(
        r.stderr.contains("builder-tree: keep: said\n"),
        "{}",
        r.stderr
    );
    run(&words(&["release", "T01", "9001"]), &root, &e(0));
    // a keep of no form: refused, the hold released
    let odd = take("T01", "9001", "keep=revert", &e(0));
    assert_eq!(odd.code, 2);
    assert!(
        odd.stderr.contains("keep=revert is no form"),
        "{}",
        odd.stderr
    );
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a red merge's: at staging, nothing kept, nothing built on
    let red = run(
        &words(&["take", "r2", "main", "at=refs/heads/staging"]),
        &root,
        &e(2),
    );
    assert_eq!(red.code, 0, "{}", red.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging);
}

/// 462 T640: a git that did not start is said as that, and refused; no repository is said as that, and only the caller refuses it.
#[test]
fn a_git_that_did_not_start_is_never_read_as_no_repository() {
    let gone = super::NoPool::NoStart("Bad address (os error 14) (started 3 times)".to_owned());
    let said = gone.refusal("task-add").unwrap();
    assert_eq!(
        said.stderr,
        "task-add: git did not start (Bad address (os error 14) (started 3 times)) - run it again\n"
    );
    assert_eq!(said.code, 2);
    assert!(super::NoPool::NotARepo.refusal("task-add").is_none());
    let dir = l7r_shared::tempdir::TempDir::new("builder-tree-no-repo");
    let none = super::pool(dir.path()).err().unwrap();
    assert_eq!(none.to_string(), "not in a git repository");
    // a start's own error reads as one that did not start
    let start = super::NoPool::from(std::io::Error::other("Bad address"));
    assert_eq!(
        start.to_string(),
        "git did not start (Bad address) - run it again"
    );
}

#[test]
fn a_git_that_cannot_name_the_tree_s_git_dir_is_an_error_never_a_relative_path() {
    // 463 T95: a failed `git rev-parse --absolute-git-dir` was read as the empty path, so the handout's `prewarm-base`, its
    // `prewarm.log` and its message-store wipe acted relative to the process's working directory
    let dir = l7r_gate_core::ci::fixtures::scratch("pool-git-dir-fails");
    for tree in [dir.path().to_path_buf(), dir.path().join("gone")] {
        let said = super::tree_git_dir(&tree).unwrap_err();
        let want = format!(
            "git could not name {}'s git directory (exit status: 128): fatal: ",
            tree.display()
        );
        assert_eq!(said.get(..want.len()), Some(want.as_str()));
    }
    // a real tree's is its own, absolute
    let (_world, root) = world("pool-git-dir-names");
    let named = super::tree_git_dir(&root).unwrap();
    assert_eq!(named, root.canonicalize().unwrap().join(".git"));
    // and the handout's readers say the failure instead of acting on a relative path: the base kept is HEAD's before the handout
    assert_eq!(
        super::last_handout(&dir.path().join("gone"), "was", "head"),
        "was"
    );
    assert!(!Path::new(super::BASE).exists());
}
