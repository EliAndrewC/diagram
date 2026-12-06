//! The audit on a fixture: every place a temp directory of its own, the disk's size set, and a build cache past its budget.

use std::path::Path;
use std::time::SystemTime;

use super::audit;
use crate::guards::scratch_sweep_hooks::Config;
use crate::shared::tempdir::TempDir;

fn put(path: &Path, size: usize) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, vec![b'x'; size]).unwrap();
}

#[test]
fn the_audit_names_every_place_its_size_owner_age_and_budget_and_the_disk_s_total() {
    crate::shared::log::quiet();
    let base = TempDir::new("guard-disk-audit");
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo = base.join("home/.cache/l7r-cargo-target");
    c.cache_home = base.join("home/.cache");
    c.clones = base.join("diagram/.clones");
    c.mirror = base.join("diagram");
    c.root = base.join("tmp/claude-4242");
    c.tmp = base.join("tmp");
    c.projects = base.join("home/.claude/projects");
    c.guard_log = base.join("home/.claude/guard-log");
    c.state = base.join("state");
    c.proc = base.join("proc");
    std::fs::create_dir_all(c.proc.join("1")).unwrap();
    c.uid = {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(&*base).unwrap().uid()
    };
    c.budget = 10_000;
    c.space = Some((10_000_000_000, 1_000_000_000));
    for (p, n) in [
        ("home/.cache/l7r-cargo-target/work/debug/x", 40_000),
        ("home/.cache/l7r-cargo-target/diagram/debug/x", 8_000),
        ("home/.cache/l7r-cargo-target/clone/debug/x", 8_000),
        ("home/.cache/l7r-cargo-target/gone/debug/x", 8_000),
        ("home/.cache/pip/x", 8_000),
        ("diagram/.clones/work/f", 8_000),
        ("diagram/.git/x", 8_000),
        ("tmp/claude-4242/-diagram/sess-1/x", 8_000),
        ("tmp/claude-4242/loose.txt", 100),
        ("tmp/l7r-check/x", 8_000),
        ("tmp/t245/x", 8_000),
        ("home/.claude/projects/-diagram/s.jsonl", 8_000),
        ("home/.claude/guard-log/a.json", 100),
    ] {
        put(&base.join(p), n);
    }
    // a registered worktree of the clone outside the clones directory, building into its basename
    let wt = base.join("tmp/t9/wt");
    std::fs::create_dir_all(&wt).unwrap();
    put(
        &base.join("diagram/.clones/work/.git/worktrees/wt/gitdir"),
        0,
    );
    std::fs::write(
        base.join("diagram/.clones/work/.git/worktrees/wt/gitdir"),
        format!("{}/.git\n", wt.display()),
    )
    .unwrap();
    // the smallest of the cache's five, so the four the audit names (`LARGEST`) are the four this test asks for by size, never by the
    // directory's order: on a tmpfs (462 T565) the five tied at 8,000 and the worktree's came before the mirror's
    put(&c.cargo.join("wt/debug/x"), 1_000);
    let out = audit(&c, SystemTime::now()).stdout;
    for want in [
        "OVER by ",
        "the build cache ",
        "/work  (the tree ",
        "/diagram  (the mirror's: the guard's kept binary",
        "/clone  (the hooks suites' fixture clones",
        "/gone  (no tree of that name on disk",
        "Claude Code's scratch ",
        "(session sess-1;",
        "(loose;",
        "this project's session transcripts ",
        "the guard log ",
        "/l7r-*",
        "l7r-check  (a suite or a tool",
        "t245  (a builder's scratch",
        "the session clones ",
        "outside the clones",
        "/.git  (the mirror",
        "the rest of ",
        "pip  (cache pip",
        "last written 0.0 h ago",
        "disk: 9.0 GB used of 10.0 GB, 1.0 GB free (10%; the eviction starts below 20%",
        "unaccounted ",
        "now: disk under 20% free (L7R_DISK_FREE_PCT): the eviction ",
    ] {
        assert!(out.contains(want), "{want:?} in\n{out}");
    }
    // the clones are not counted twice, nor the cache, nor the scratch root in the rest of /tmp
    assert!(!out.contains("/.clones  (the mirror"), "{out}");
    assert!(!out.contains("l7r-cargo-target  (cache"), "{out}");
    assert!(!out.contains("claude-4242  (a builder's"), "{out}");
    // the dry run removed nothing
    assert!(c.cargo.join("work/debug").exists());
    c.space = None;
    // the worktree's build directory, alone in the cache, named by its tree
    for t in ["work", "diagram", "clone", "gone"] {
        std::fs::remove_dir_all(c.cargo.join(t)).unwrap();
    }
    let alone = audit(&c, SystemTime::now()).stdout;
    assert!(alone.contains("/wt  (the worktree "), "{alone}");
    c.cargo = base.join("none");
    assert!(audit(&c, SystemTime::now())
        .stdout
        .contains("disk: df could not read"));
}

#[test]
fn the_audit_sizes_the_clones_leftovers_within_them_and_counts_only_this_project_s_transcripts() {
    crate::shared::log::quiet();
    let base = TempDir::new("guard-disk-audit-leftovers");
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo = base.join("home/.cache/l7r-cargo-target");
    c.cache_home = base.join("home/.cache");
    c.mirror = base.join("diagram");
    c.clones = base.join("diagram/.clones");
    c.root = base.join("tmp/claude-4242");
    c.tmp = base.join("tmp");
    c.projects = base.join("home/.claude/projects");
    c.guard_log = base.join("home/.claude/guard-log");
    c.state = base.join("state");
    c.proc = base.join("proc");
    std::fs::create_dir_all(c.proc.join("1")).unwrap();
    c.space = Some((10_000_000_000, 9_000_000_000));
    let slug = super::slug_of(&c.mirror);
    for (p, n) in [
        ("diagram/.clones/work/.git/t204/a", 8_000),
        (
            "diagram/.clones/work/.git/l7r-handoffs/T432-scratch/x",
            8_000,
        ),
        ("diagram/.clones/work/.git/l7r-handoffs/T432-a1.md", 100),
        (
            "diagram/.clones/work/.git/review-snapshot/glyph-check--a/tree.json",
            100,
        ),
        (
            "diagram/.clones/work/.git/review-snapshot/building-review--b/dispatch.md",
            100,
        ),
        ("diagram/.clones/work/.gencache/rust/reads.tsv", 100),
        ("diagram/.clones/work/.gencache/rolls/x", 8_000),
        ("home/.claude/projects/-other-project/s.jsonl", 8_000),
    ] {
        put(&base.join(p), n);
    }
    put(&c.projects.join(&slug).join("s.jsonl"), 8_000);
    put(
        &c.projects
            .join(format!("{slug}--clones-work"))
            .join("s.jsonl"),
        8_000,
    );
    // a name that only begins like the mirror's slug is another project's
    put(&c.projects.join(format!("{slug}x")).join("s.jsonl"), 8_000);
    // the review tree's snapshot of sheet `s` (no copy, so its key is the empty sheet's), its verdict carried by it (473 T09)
    let work = base.join("diagram/.clones/work/.git");
    std::fs::write(
        work.join("review-snapshot/glyph-check--a/tree.json"),
        r#"{"on": "s"}"#,
    )
    .unwrap();
    std::fs::create_dir_all(work.join("review-verdicts")).unwrap();
    let key = crate::shared::sha256::sheet_key("s", b"", b"");
    std::fs::write(
        work.join("review-verdicts/glyph-check--a.json"),
        format!(r#"{{"verdict": "PASS", "content_key": "{key}"}}"#),
    )
    .unwrap();
    let out = audit(&c, SystemTime::now()).stdout;
    for want in [
        "the tasks' scratch in the git directories <tree>/.git/t<N>* (1 entries; within the clones and the mirror above, not added again)",
        "/t204  (a task's scratch: make land takes its directory",
        "/T432-scratch  (a handoff's scratch: make land takes a folder",
        "/T432-a1.md  (a builder's handoff note",
        "/glyph-check--a  (the review tree's, carrying its verdict: kept while a tree owes its unit",
        "/building-review--b  (the sweep takes it idle 7 days",
        "/rust  (the live cache",
        "/rolls  (a dead store: the sweep takes it idle",
        "this project's session transcripts ",
        "(2 entries)",
        "host-side, not counted: podman's image storage",
        "now: disk at or above 20% free (L7R_DISK_FREE_PCT): the eviction found nothing",
    ] {
        assert!(out.contains(want), "{want:?} in\n{out}");
    }
    let other = out.contains("-other-project") || out.contains(&format!("{slug}x  ("));
    assert!(!other, "{out}");
    let clone_slug = super::slug_of(std::path::Path::new("/diagram/.clones/x"));
    assert_eq!(clone_slug, "-diagram--clones-x");
    let tasks = [
        super::task("t122-land.log", 't'),
        super::task("tmp.x", 't'),
        super::task("t", 't'),
    ];
    assert_eq!(tasks, [true, false, false]);
}

/// 463 T024 (FR-008): in the develop branch layout - the mirror's registry naming the coordinator's tree - the main checkout's own trees
/// under `.worktrees/` are a place of their own, not "the mirror", and a build directory named for one is that tree's; in today's
/// shape (no coordinator's entry) `.worktrees/` is the mirror's like any other directory, as before.
#[test]
fn in_the_develop_branch_layout_the_audit_sizes_the_main_checkout_s_own_trees_apart_from_the_mirror(
) {
    crate::shared::log::quiet();
    let base = TempDir::new("guard-disk-audit-layout");
    let mut c = Config::from_env(&|_| None, 4242);
    c.cargo = base.join("home/.cache/l7r-cargo-target");
    c.cache_home = base.join("home/.cache");
    c.mirror = base.join("diagram");
    c.clones = base.join("diagram/.clones");
    c.root = base.join("tmp/claude-4242");
    c.tmp = base.join("tmp");
    c.projects = base.join("home/.claude/projects");
    c.guard_log = base.join("home/.claude/guard-log");
    c.state = base.join("state");
    c.proc = base.join("proc");
    std::fs::create_dir_all(c.proc.join("1")).unwrap();
    c.space = Some((10_000_000_000, 9_000_000_000));
    let own = c.mirror.join(".worktrees");
    for (p, n) in [
        ("diagram/.worktrees/b1/f", 8_000),
        ("diagram/.worktrees/coordinator/f", 8_000),
        ("diagram/.git/x", 8_000),
        ("home/.cache/l7r-cargo-target/b1/debug/x", 8_000),
    ] {
        put(&base.join(p), n);
    }
    crate::shared::builder_pool::write(
        &c.mirror.join(".git"),
        &[crate::shared::builder_pool::Tree {
            tree: own.join("coordinator"),
            feature: String::new(),
            tasks: vec![crate::shared::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        }],
    )
    .unwrap();
    let out = audit(&c, SystemTime::now()).stdout;
    for want in [
        format!(
            "the develop branch layout's trees {} (2 entries)",
            own.display()
        ),
        "/coordinator  (worktree coordinator".to_owned(),
        format!("/b1  (the tree {}", own.join("b1").display()),
        "/.git  (the mirror".to_owned(),
    ] {
        assert!(out.contains(&want), "{want:?} in\n{out}");
    }
    assert!(!out.contains("/.worktrees  (the mirror"), "{out}");
    // today's shape: no place of its own, `.worktrees/` the mirror's
    std::fs::remove_file(c.mirror.join(".git/builder-pool.json")).unwrap();
    let today = audit(&c, SystemTime::now()).stdout;
    assert!(today.contains("/.worktrees  (the mirror"), "{today}");
    let own_place = today.contains("the develop branch layout's trees");
    assert!(!own_place, "{today}");
}

/// 468 T243: the lane's head start's build directory, kept between head starts, is named for what builds into it.
#[test]
fn the_lane_head_start_s_build_directory_is_named_its_own() {
    let base = TempDir::new("guard-disk-audit-land-head");
    let mut c = Config::from_env(&|_| None, 4242);
    c.clones = base.join("diagram/.clones");
    c.mirror = base.join("diagram");
    assert_eq!(
        super::owner(&c, "land-head"),
        "the lane's head start beside a review (468 T243)"
    );
}
