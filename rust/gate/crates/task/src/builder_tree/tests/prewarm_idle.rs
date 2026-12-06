//! A POOL TREE IS PRE-WARMED AT ITS RELEASE, WHILE IT IS IDLE (468 T240): a handout's pre-warm ends at the builder's first run, and
//! on 2026-12-05 each of b1, b2, b4, b5 and b6's last handout pre-warms built 0 to 1 of the 34 or 35 crates it was asked before a
//! run of the checks took the build (their `prewarm.log`), so the release starts one too - from the commit the tree's cache was
//! last warm for, at the commit it was parked at - while no builder holds it. It keeps a compile's room under the memory line,
//! takes a build slot only while two are free (the pre-warm's own rule), and yields to the next builder (`rustc/prewarm.rs`).

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git};

use super::{common_of, env, warm_world, words};
use crate::builder_tree::run;

const GIB: u64 = 1 << 30;

/// The fixture's gate wrapper's lines for `tree`, waited for until there are `n` (it runs detached).
fn noted(tree: &Path, n: usize) -> Vec<String> {
    let marker = tree.with_extension("prewarm");
    let began = std::time::Instant::now();
    let mut said = String::new();
    while said.lines().count() < n && began.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        said = std::fs::read_to_string(&marker).unwrap_or_default();
    }
    said.lines().map(str::to_owned).collect()
}

/// Every pre-warm the pool log says was started, each one's wrapper line waited for (468 T246): a count of the lines alone raced the
/// wrappers still to write theirs, and one still writing as the test ended left its directory behind. How many there were.
fn settled(root: &Path, tree: &Path) -> usize {
    let started = events(root, "prewarm") + events(root, "prewarm-idle");
    assert_eq!(noted(tree, started).len(), started);
    started
}

/// The pool log's lines of `event`.
fn events(root: &Path, event: &str) -> usize {
    let quoted = format!("\"event\":\"{event}\"");
    std::fs::read_to_string(common_of(&root).join("builder-pool.log"))
        .unwrap()
        .lines()
        .filter(|l| l.contains(&quoted))
        .count()
}

#[test]
fn a_released_tree_is_pre_warmed_while_it_is_idle_under_the_memory_line() {
    let (dir, root) = warm_world("pool-prewarm-idle");
    let mut e = env(&dir);
    e.prewarm_idle = true;
    let b1 = dir.join("repo/.worktrees/b1");
    let own = common_of(&root).join("worktrees/b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    let first = git(&b1, &["rev-parse", "HEAD"]);
    // others land a crate's edit while T01 works: its release brings the tree to it and pre-warms what moved since its cache was warm
    commit(&root, "rust/a/src/lib.rs", "//! x\n");
    let freed = run(&words(&["release", "T01", "9001"]), &root, &e);
    let log = own.join("prewarm-idle.log");
    assert!(freed.stdout.contains(&format!("builder-tree: pre-warming it while it is idle - the test builds of the crates moved since its cache was last warm ({}); log {}; the next builder's handout or run ends it once its build in flight is done (L7R_PREWARM_IDLE=0 for none)\n", &first[..10], log.display())), "{}", freed.stdout);
    assert_eq!(
        noted(&b1, 1),
        [format!("rust prewarm --since {first} in {}", b1.display())]
    );
    assert!(log.is_file());
    assert_eq!(
        (events(&root, "prewarm-idle"), events(&root, "prewarm")),
        (1, 0)
    );
    // the start of the tree's own work is the handout's alone (`pushed` reads it)
    assert_eq!(
        std::fs::read_to_string(own.join("prewarm-base")).unwrap(),
        format!("{first}\n")
    );
    // commits that moved no crate's build: nothing to warm, and the cache warm for the last commit is warm for this one
    let parked = git(&b1, &["rev-parse", "HEAD"]);
    std::fs::write(own.join("prewarm-built"), format!("{parked}\n")).unwrap();
    run(&words(&["take", "T02", "9001"]), &root, &e);
    commit(&root, "docs/a.md", "words\n");
    let same = run(&words(&["release", "T02", "9001"]), &root, &e);
    assert!(same.stdout.contains("builder-tree: nothing to pre-warm - no crate's build moved since the tree's cache was last warm ("), "{}", same.stdout);
    let now = git(&b1, &["rev-parse", "HEAD"]);
    assert_eq!(
        std::fs::read_to_string(own.join("prewarm-built")).unwrap(),
        format!("{now}\n")
    );
    // memory in use under the line but within a compile's room of it: none, the room left to a builder's handout (no runner of
    // the clone found, so both runners' peaks are reserved: the line is 0.7 of the cap less 1.81 GiB, 5.19 GiB)
    run(&words(&["take", "T03", "9001"]), &root, &e);
    commit(&root, "rust/a/src/lib.rs", "//! y\n");
    std::fs::create_dir_all(&e.cgroup).unwrap();
    std::fs::write(
        e.cgroup.join("memory.stat"),
        format!("anon {}\nkernel 0\n", 4 * GIB),
    )
    .unwrap();
    std::fs::write(e.cgroup.join("memory.max"), format!("{}\n", 10 * GIB)).unwrap();
    let full = run(&words(&["release", "T03", "9001"]), &root, &e);
    assert!(full.stdout.contains("builder-tree: no pre-warm while it is idle - memory in use is 4.00 of 10.00 GiB, within a compile's 2.54 GiB of the line of 5.19 GiB ("), "{}", full.stdout);
    assert_eq!(events(&root, "prewarm-idle"), 1);
    std::fs::remove_file(e.cgroup.join("memory.stat")).unwrap();
    // a tree left holding work that is not in the clone's HEAD is not built under it
    run(&words(&["take", "T04", "9001"]), &root, &e);
    std::fs::write(b1.join("rust/a/src/lib.rs"), "//! a builder's edit\n").unwrap();
    commit(&root, "rust/a/src/lib.rs", "//! z\n");
    let held = run(&words(&["release", "T04", "9001"]), &root, &e);
    assert!(held.stdout.contains("left as it is"), "{}", held.stdout);
    assert!(!held.stdout.contains("pre-warm"), "{}", held.stdout);
    assert_eq!(events(&root, "prewarm-idle"), 1);
    // off at either knob: none, and nothing said
    std::fs::write(b1.join("rust/a/src/lib.rs"), "//! z\n").unwrap();
    for off in [(false, true), (true, false)] {
        (e.prewarm, e.prewarm_idle) = off;
        run(&words(&["take", "T05", "9001"]), &root, &e);
        commit(&root, "rust/a/src/lib.rs", &format!("//! {off:?}\n"));
        let quiet = run(&words(&["release", "T05", "9001"]), &root, &e);
        assert!(!quiet.stdout.contains("pre-warm"), "{}", quiet.stdout);
    }
    assert_eq!(events(&root, "prewarm-idle"), 1);
    // no commit kept that its cache was warm for, nor a last handout's: nothing to count from, none started
    (e.prewarm, e.prewarm_idle) = (true, true);
    run(&words(&["take", "T06", "9001"]), &root, &e);
    commit(&root, "rust/a/src/lib.rs", "//! unknown\n");
    std::fs::remove_file(own.join("prewarm-built")).unwrap();
    std::fs::remove_file(own.join("prewarm-base")).unwrap();
    let unknown = run(&words(&["release", "T06", "9001"]), &root, &e);
    assert!(!unknown.stdout.contains("pre-warm"), "{}", unknown.stdout);
    assert_eq!(events(&root, "prewarm-idle"), 1);
    settled(&root, &b1);
}

/// A PRE-WARM'S LOG IS SET ASIDE, NEVER CUT (468 T241): a handout's `File::create` of `prewarm.log` truncated it while an earlier
/// pre-warm of the tree still held it open and wrote at its old offset, so the log lost that run's lines and gained a hole of NULs
/// (b3 2026-12-05 18:37: T237's handout's log 68 bytes, the 18:34 pre-warm's header gone). A release's `prewarm-idle.log` alike.
#[test]
fn a_pre_warm_s_log_still_written_by_an_earlier_run_is_set_aside_whole() {
    use std::io::Write as _;
    let (dir, root) = warm_world("pool-prewarm-log");
    let mut e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    let own = common_of(&root).join("worktrees/b1");
    run(&words(&["take", "T01", "9001"]), &root, &e);
    commit(&root, "rust/a/src/lib.rs", "//! x\n");
    run(&words(&["release", "T01", "9001"]), &root, &e);
    for (n, (log, last)) in [("prewarm.log", "take"), ("prewarm-idle.log", "release")]
        .into_iter()
        .enumerate()
    {
        // an earlier pre-warm still at work, its log open and written at its own offset
        let mut held = std::fs::File::create(own.join(log)).unwrap();
        held.write_all(b"an earlier run's first line\n").unwrap();
        if last == "release" {
            e.prewarm_idle = true;
            run(&words(&["take", "T03", "9001"]), &root, &e);
            commit(&root, "rust/a/src/lib.rs", "//! y\n");
        }
        let task = if last == "take" { "T02" } else { "T03" };
        let said = run(&words(&[last, task, "9001"]), &root, &e);
        // the pre-warms started so far: T02's handout, then T03's handout (the fixture's wrapper never moves `prewarm-built` on, so
        // the cache is known warm for T01's commit alone, before the crate's edit) and T03's release
        let started = (events(&root, "prewarm"), events(&root, "prewarm-idle"));
        assert_eq!(
            (started, settled(&root, &b1)),
            [((1, 0), 1), ((2, 1), 3)][n],
            "{said:?}"
        );
        held.write_all(b"its last line\n").unwrap();
        assert_eq!(
            std::fs::read_to_string(own.join(format!("{log}.1"))).unwrap_or_default(),
            "an earlier run's first line\nits last line\n"
        );
        assert!(!std::fs::read(own.join(log)).unwrap().contains(&0));
        if last == "take" {
            run(&words(&["release", "T02", "9001"]), &root, &e);
        }
    }
}
