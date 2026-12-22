// The budget's eviction on a fixture in the develop branch layout (463 T013; step 11's world, 476 T13): a cargo root whose build
// directories are the main checkout's (`diagram`, its `.git` the one registry, naming the coordinator's tree), its registered
// worktrees' under `.worktrees/` - one whose HEAD moved an hour ago (active), two idle two days - a landing tree's with no tree on
// disk, and one a live process holds - every profile aged by hand. The checkout's `.clones/` holds only the old shape's leftovers
// with a live reader (`.tools/`, `.session-clones/`), no clone.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::choose;
use crate::guards::scratch_sweep_hooks::Config;
use l7r_base::builder_pool::{read_all, write, Tree, COORDINATOR};
use l7r_base::tempdir::TempDir;

const HOUR: u64 = 3600;

// Write `size` bytes at `path`, it and its parents up to `top` set `h` hours ago.
fn put(top: &Path, path: &Path, size: usize, h: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, vec![b'x'; size]).unwrap();
    let when = SystemTime::now() - Duration::from_secs(h * HOUR);
    let mut at = Some(path);
    while let Some(p) = at {
        File::open(p).unwrap().set_modified(when).unwrap();
        if p == top {
            break;
        }
        at = p.parent();
    }
}

// A worktree `<mirror>/.worktrees/<name>` registered in the main checkout (its administrative directory
// `<mirror>/.git/worktrees/<name>`, which its `.git` file names) whose HEAD log moved `h` hours ago.
fn tree(c: &Config, name: &str, h: u64) {
    let admin = c.mirror.join(".git/worktrees").join(name);
    put(&c.mirror, &admin.join("logs/HEAD"), 10, h);
    let at = c.mirror.join(".worktrees").join(name);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join(".git"), format!("gitdir: {}\n", admin.display())).unwrap();
    std::fs::write(admin.join("gitdir"), format!("{}/.git\n", at.display())).unwrap();
}

// A registry entry for `<mirror>/.worktrees/<name>`, held by `feature` and `tasks` (none: free).
fn entry(c: &Config, name: &str, feature: &str, tasks: &[&str]) -> Tree {
    Tree {
        tree: c.mirror.join(".worktrees").join(name),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

// `trees` written to the main checkout's registry after the coordinator's entry, the layout's switch.
fn register(c: &Config, trees: &[Tree]) {
    let mut all = vec![entry(c, "coordinator", "", &[COORDINATOR])];
    all.extend_from_slice(trees);
    write(&c.mirror.join(".git"), &all).unwrap();
}

// The coordinator's tree's switch record, where the clone's knobs are read (463 T003).
fn record(c: &Config, text: &str) {
    let at = c
        .mirror
        .join(".worktrees/coordinator")
        .join(l7r_lane::switches::FILE);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn world() -> (TempDir, Config) {
    let base = TempDir::new("guard-sweep-evict");
    let mut c = Config::from_env(&|_| None, 4242);
    // the count these cases are written for, whatever the default (an interim 4 since 2026-11-28)
    c.builders = Some(3);
    c.cargo = base.join("cargo");
    c.mirror = base.join("diagram");
    c.clones = c.mirror.join(".clones");
    c.proc = base.join("proc");
    std::fs::create_dir_all(c.proc.join("1")).unwrap();
    for leftover in [".tools", ".session-clones"] {
        std::fs::create_dir_all(c.clones.join(leftover)).unwrap();
    }
    std::fs::create_dir_all(c.mirror.join(".git")).unwrap();
    std::fs::create_dir_all(c.mirror.join(".worktrees/coordinator")).unwrap();
    register(&c, &[]);
    // the pool's spare trees (499 T96) none, so the line stands at the builder count; the default is its own case's
    record(&c, r#"{"tree-spare": {"state": "0"}}"#);
    let k = c.cargo.clone();
    tree(&c, "busy", 1);
    tree(&c, "idle", 48);
    tree(&c, "wt", 48);
    for (path, size, h) in [
        ("busy/cover-gate/x", 40_000, 30),
        ("busy/debug/x", 40_000, 1),
        ("idle/cover-gate/x", 40_000, 20),
        ("idle/debug/x", 40_000, 40),
        ("idle/l7r-guard.good", 40_000, 90),
        ("diagram/debug/x", 40_000, 90),
        ("land/debug/x", 40_000, 30),
        ("wt/debug/x", 40_000, 25),
        ("held/debug/x", 40_000, 90),
    ] {
        put(&k, &k.join(path), size, h);
    }
    (base, c)
}

fn names(found: &[(PathBuf, &str)], c: &Config) -> Vec<String> {
    found
        .iter()
        .map(|(p, _)| p.strip_prefix(&c.cargo).unwrap().display().to_string())
        .collect()
}

fn cutoff() -> SystemTime {
    SystemTime::now() - Duration::from_secs(12 * HOUR)
}

// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn past_the_budget_idle_trees_profiles_go_least_recently_built_first_then_an_active_tree_s() {
    let (_base, c) = world();
    let held = vec![c.cargo.join("held/debug/x")];
    // everything it may take: idle trees' profiles oldest first (the lane's `land`, no tree on disk and in no registry, among them),
    // then the active tree's idle one; never the mirror's, a held one, a profile built within the knob, or a build directory's own file
    let all = choose(&c, u64::MAX, cutoff(), &held);
    assert_eq!(
        names(&all, &c),
        [
            "idle/debug",
            "land/debug",
            "wt/debug",
            "idle/cover-gate",
            "busy/cover-gate",
        ]
    );
    assert!(all[0].1.contains("an idle tree's profile"));
    assert!(all[4].1.contains("an active tree's profile"));
    // it stops once the need is met: one profile of 40 kB frees 40 kB
    assert_eq!(names(&choose(&c, 1, cutoff(), &held), &c), ["idle/debug"]);
    assert_eq!(
        names(&choose(&c, 50_000, cutoff(), &held), &c),
        ["idle/debug", "land/debug"]
    );
    // within the budget, nothing
    assert!(choose(&c, 0, cutoff(), &held).is_empty());
}

// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn a_tree_a_live_process_works_in_is_active_however_old_its_head() {
    let (_base, c) = world();
    let held = vec![
        c.mirror.join(".worktrees/idle/src"),
        c.cargo.join("held/debug/x"),
    ];
    let all = names(&choose(&c, u64::MAX, cutoff(), &held), &c);
    // the idle tree, its cwd held, ranks after the trees no one is in
    assert_eq!(all.last().map(String::as_str), Some("idle/cover-gate"));
    assert_eq!(all[0], "land/debug");
}

// A builder pool tree's build directory is never the budget's (451 T285): free, it is idle, and its cache is what the pool keeps.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn a_pool_tree_s_profiles_are_never_taken() {
    let (_base, c) = world();
    let before = names(&choose(&c, u64::MAX, cutoff(), &[]), &c);
    assert!(before.iter().any(|n| n.starts_with("idle/")), "{before:?}");
    register(&c, &[entry(&c, "idle", "", &[])]);
    let after = names(&choose(&c, u64::MAX, cutoff(), &[]), &c);
    let idle = after.iter().filter(|n| n.starts_with("idle/")).count();
    assert!(idle == 0 && !after.is_empty(), "{after:?}");
}

// A pool of `trees` written in the main checkout's registry, each `(name, held)` a tree on disk under `.worktrees/` with a debug
// and a coverage profile built 30 hours ago; the free ones have no tasks.
fn pool(c: &Config, trees: &[(&str, bool)]) {
    let k = &c.cargo;
    let list: Vec<_> = trees
        .iter()
        .map(|&(name, held)| {
            std::fs::create_dir_all(c.mirror.join(".worktrees").join(name)).unwrap();
            for p in ["debug/x", "cover-gate/x"] {
                put(k, &k.join(name).join(p), 40_000, 30);
            }
            if held {
                entry(c, name, "451", &["T1"])
            } else {
                entry(c, name, "", &[])
            }
        })
        .collect();
    register(c, &list);
}

// The pool trees whose profiles the budget takes, by tree.
fn taken(c: &Config, held: &[PathBuf], of: &[&str]) -> Vec<String> {
    let all = names(&choose(c, u64::MAX, cutoff(), held), c);
    of.iter()
        .filter(|t| all.iter().any(|n| n.starts_with(&format!("{t}/"))))
        .map(|t| (*t).to_owned())
        .collect()
}

// 451 T526: a free pool tree past the trees `L7R_BUILDERS` (3) can hand out - a handout takes the first free tree in the registry's
// order - has its profiles taken, coverage and all; the first three are kept warm, the coordinator's tree (a reserved holder's,
// 463 T013) uncounted, and an entry with no tree's name passed over and counted for nothing.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn a_free_pool_tree_past_the_builder_count_has_its_profiles_taken() {
    let (_base, c) = world();
    pool(
        &c,
        &[("p1", false), ("p2", true), ("p3", false), ("p4", false)],
    );
    let common = c.mirror.join(".git");
    let mut trees = read_all(&common);
    trees.insert(
        1,
        Tree {
            tree: PathBuf::new(),
            ..trees[1].clone()
        },
    );
    write(&common, &trees).unwrap();
    assert_eq!(taken(&c, &[], &["p1", "p2", "p3", "p4"]), ["p4"]);
    let all = names(&choose(&c, u64::MAX, cutoff(), &[]), &c);
    assert!(all.contains(&"p4/debug".to_owned()) && all.contains(&"p4/cover-gate".to_owned()));
}

// Past the count, a held tree and a tree a live process works in are still never taken; at a count of four, the fourth is kept.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn past_the_count_a_held_or_busy_tree_is_kept_and_the_knob_moves_the_line() {
    let (_base, mut c) = world();
    pool(
        &c,
        &[
            ("p1", false),
            ("p2", false),
            ("p3", false),
            ("p4", true),
            ("p5", false),
        ],
    );
    let of = ["p1", "p2", "p3", "p4", "p5"];
    assert_eq!(taken(&c, &[], &of), ["p5"]);
    assert!(taken(&c, &[c.cargo.join("p5/debug/x")], &of).is_empty());
    c.builders = Some(2);
    assert_eq!(taken(&c, &[], &of), ["p3", "p5"]);
}

// 461 T161: where the environment names no count, the recorded count (`make builders-set`, in the coordinator's tree's switch
// record, 463 T003) moves the line: at a recorded two, the third tree is taken; with none recorded, the settled count keeps the
// first four.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn with_no_count_in_the_environment_the_recorded_count_moves_the_line() {
    let (_base, mut c) = world();
    c.builders = None;
    pool(
        &c,
        &[
            ("p1", false),
            ("p2", false),
            ("p3", false),
            ("p4", false),
            ("p5", false),
        ],
    );
    let of = ["p1", "p2", "p3", "p4", "p5"];
    assert_eq!(taken(&c, &[], &of), ["p5"]);
    record(
        &c,
        r#"{"builders": {"state": "2"}, "tree-spare": {"state": "0"}}"#,
    );
    assert_eq!(taken(&c, &[], &of), ["p3", "p4", "p5"]);
}

// 499 T96: the spare trees the pool holds past the builder count, for repairs and fix-ups, keep their profiles past the budget as the
// builders' own do - three by default, as many as the clone records, and three where its record does not read; the tree past them all
// is the budget's.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn the_pool_s_spare_trees_are_kept_warm_past_the_builder_count() {
    let (_base, mut c) = world();
    let of = ["b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8"];
    pool(&c, &of.map(|t| (t, false)));
    c.builders = Some(4);
    record(&c, "{}");
    assert_eq!(taken(&c, &[], &of), ["b8"]);
    record(&c, r#"{"tree-spare": {"state": "x"}}"#);
    assert_eq!(taken(&c, &[], &of), ["b8"]);
    record(&c, r#"{"tree-spare": {"state": "1"}}"#);
    assert_eq!(taken(&c, &[], &of), ["b6", "b7", "b8"]);
    c.builders = None;
    record(&c, r#"{"builders": {"state": "5"}}"#);
    assert!(taken(&c, &[], &of).is_empty());
}

// The landing lane's tree (feature 461 D1) is kept wherever it stands and is not counted, whether its role's place
// (`.worktrees/land`) or its holder marks it; a tree gone from disk is not counted either, since a handout skips it.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn the_lane_s_tree_is_kept_uncounted_and_a_gone_tree_is_not_counted() {
    let (_base, c) = world();
    pool(
        &c,
        &[
            ("land", false),
            ("p1", false),
            ("p2", false),
            ("p3", false),
            ("p4", false),
        ],
    );
    let of = ["land", "p1", "p2", "p3", "p4"];
    assert_eq!(taken(&c, &[], &of), ["p4"]);
    let common = c.mirror.join(".git");
    // the registry's order: the coordinator's, land, p1, p2, p3, p4
    let lane = entry(&c, "p1", "lane", &[]);
    let mut trees = read_all(&common);
    trees[2] = lane.clone();
    write(&common, &trees).unwrap();
    assert!(taken(&c, &[], &of).is_empty());
    trees[2] = Tree {
        feature: "461".to_owned(),
        tasks: vec!["lane".to_owned()],
        ..lane
    };
    trees[3].tree = c.mirror.join(".worktrees/gone");
    write(&common, &trees).unwrap();
    // p2 is now `gone`, off disk: p3 and p4 take the two places it and p1 left, and p2's own cache is no pool tree's
    assert_eq!(taken(&c, &[], &of), ["p2"]);
}

// A worktree's `.git` file may name its administrative directory relative to itself (`worktree.useRelativePaths`): its HEAD log is
// read there, so a tree whose HEAD moved within the knob is active.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn a_relative_gitdir_s_head_log_is_read() {
    let (_base, c) = world();
    let tree = c.mirror.join(".worktrees/rel");
    std::fs::create_dir_all(&tree).unwrap();
    put(
        &c.mirror,
        &c.mirror.join(".git/worktrees/rel/logs/HEAD"),
        10,
        1,
    );
    std::fs::write(tree.join(".git"), "gitdir: ../../.git/worktrees/rel\n").unwrap();
    assert!(super::head_moved(&tree).is_some_and(|t| t >= cutoff()));
}

// GUARD_EDIT_OK: feature 497 T07 - the light builders' trees outside the sweep's count: their own test
// 497 T07: a light builder's tree takes no warm tree's place in the count: the three Rust trees after it are all kept.
// Asserts DISK_SWEPT_BY_AGE.idle_profiles.
#[test]
fn a_light_tree_takes_no_warm_tree_s_place() {
    let (_base, c) = world();
    pool(
        &c,
        &[
            ("light1", false),
            ("p1", false),
            ("p2", false),
            ("p3", false),
        ],
    );
    assert!(taken(&c, &[], &["p1", "p2", "p3"]).is_empty());
}
