// The builders' queue: the overlap by path prefix and crate, the settled count and the idle rule. The idle rule read from a clone's tasks
// is in `tests/reads.rs`; its ranking kept between askings, in `tests/kept.rs`.

use std::path::{Path, PathBuf};

use super::*;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool::Tree;

fn tree(path: &str, feature: &str, tasks: &[&str]) -> Tree {
    Tree {
        tree: PathBuf::from(path),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    }
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

use crate::testkit::{git, OPEN_SPEC};

// The open box most cases need.
const OPEN: &str = "- [ ] T3 open\n";

// A checkout whose feature 451 is open and holds the boxes `open`, with a pool of two trees under its `.worktrees/`.
fn world(tag: &str, open: &str, pool: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("builder-queue-{tag}"));
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/451-x"),
        &format!("- [x] T1 landed\n  - [X] T2 landed, indented\n{open}T4 no box\n- [x]\n"),
    );
    put(&clone.join("specs/open/features/451-x/spec.md"), OPEN_SPEC);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/9-none"),
        "- [ ] T1 its feature has no spec\n",
    );
    let done = clone.join("specs/open/features/451-x/tasks-done.md");
    put(&done, "- [x] T9 archived by its tick\n");
    std::fs::create_dir_all(clone.join(".worktrees/b1")).unwrap();
    let pool = pool.replace("<C>", &clone.to_string_lossy());
    put(&clone.join(".git/builder-pool.json"), &pool);
    (dir, clone)
}

// The pick an idle verdict names: a repair, or the first of its tasks.
fn picked(i: &Idle) -> String {
    let task = i.unlisted.first().map(|u| u.tasks.clone());
    task.unwrap_or_else(|| i.tasks.clone())
}

const POOL: &str = r#"{"trees": [{"tree": "<C>/.worktrees/b0", "feature": "451", "tasks": ["T5"], "since": ""}, {"tree": "<C>/.worktrees/b1", "feature": "", "tasks": [], "since": ""}]}"#;

// The count recorded in the clone (`make builders-set`) is read by the queue's count and the pool's cap alike, from any
// tree of the clone, and no environment variable is over it (511 T23: 15 builders ran past a recorded 6 on one shell's export).
// Asserts MEASURED_MAX_BUILDERS.count_recorded.
// Asserts MEASURED_MAX_BUILDERS.filled_to_count.
// Asserts MEASURED_MAX_BUILDERS.cap_follows_count.
#[test]
fn the_counts_are_the_record_s_whatever_the_environment_says() {
    for name in ["L7R_BUILDERS", "L7R_BUILDER_POOL", "L7R_BUILDERS_LIGHT"] {
        l7r_text::env::set(name, "15");
    }
    assert_eq!(builders(None), BUILDERS);
    let t = TempDir::new("queue-builders-recorded");
    std::fs::create_dir_all(t.path().join(".git")).unwrap();
    std::fs::create_dir_all(t.path().join("docs/settings")).unwrap();
    std::fs::write(
        t.path().join(l7r_lane_facts::switches::FILE),
        r#"{"builders": {"state": "6"}}"#,
    )
    .unwrap();
    assert_eq!(builders(Some(t.path())), 6);
    assert_eq!(
        l7r_text::builder_pool::cap(l7r_lane::tiers::builders_at(t.path()), None),
        6 + l7r_text::builder_pool::SPARE
    );
    assert_eq!(
        l7r_text::builder_pool::cap(None, None),
        l7r_text::builder_pool::CAP + l7r_text::builder_pool::SPARE
    );
    assert_eq!(recorded(None, 9), 9);
    // a count the clone's living sampler stepped to lowers the queue's count, never the pool's cap, and never raises it
    let common = t.path().join(".git");
    let pid = std::process::id();
    let start = l7r_lane::builder_auto::began(std::path::Path::new("/proc"), pid).unwrap();
    std::fs::write(
        common.join(l7r_lane::builder_auto::SAMPLER_PID),
        format!("{pid} {start}"),
    )
    .unwrap();
    std::fs::write(common.join(l7r_lane::builder_auto::FILE), r#"{"count": 3}"#).unwrap();
    assert_eq!(builders(Some(t.path())), 3);
    assert_eq!(
        l7r_text::builder_pool::cap(l7r_lane::tiers::builders_at(t.path()), None),
        6 + l7r_text::builder_pool::SPARE
    );
    std::fs::write(common.join(l7r_lane::builder_auto::FILE), r#"{"count": 9}"#).unwrap();
    assert_eq!(builders(Some(t.path())), 6);
    for name in ["L7R_BUILDERS", "L7R_BUILDER_POOL", "L7R_BUILDERS_LIGHT"] {
        l7r_text::env::unset(name);
    }
}

// Two pieces of work share a path where one lies under the other by whole components, and share nothing where the names only begin alike.
// Would catch: two builders given one crate at once, or one held back by a crate whose name only begins as another's does.
// Asserts POOL_TREES_KEPT_BUSY.ready_entry.
#[test]
fn an_overlap_is_a_path_under_another_by_whole_components() {
    let on = |paths: &[&str]| Entry {
        paths: paths.iter().map(|p| (*p).to_owned()).collect(),
        ..Entry::default()
    };
    let guard = on(&["rust/guard", "docs/a.md"]);
    let shared = |b: &Entry| (overlap(&guard, b), overlap(b, &guard));
    let both = |p: &str| (Some(p.to_owned()), Some(p.to_owned()));
    assert_eq!(shared(&on(&["rust/guard/src/lib.rs"])), both("rust/guard"));
    assert_eq!(shared(&on(&["docs/a.md"])), both("docs/a.md"));
    assert_eq!(
        shared(&on(&["rust/guardian", "docs/a.md.bak"])),
        (None, None)
    );
}

// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn a_free_tree_with_an_open_task_under_the_count_is_idle() {
    let (_dir, clone) = world("idle", OPEN, POOL);
    let idles = Idle {
        tree: clone.join(".worktrees/b1"),
        tasks: String::new(),
        command: String::new(),
        why: "share".to_owned(),
        unlisted: vec![Unlisted {
            tasks: "451 T3".to_owned(),
            kind: "fix".to_owned(),
            command: "make builder-brief T=T3 F=451 KIND=fix".to_owned(),
        }],
        next: Vec::new(),
        passed: Vec::new(),
        owed: Vec::new(),
        pick: crate::handout::Pick {
            key: "451".to_owned(),
            tasks: vec!["T3".to_owned()],
            ..Default::default()
        },
    };
    assert_eq!(idle(&clone, 3), Verdict::Idle(idles));
    // the count reached: one tree is held
    assert_eq!(idle(&clone, 1), Verdict::Quiet);
    // the free tree gone from disk: a new one while the trees named are fewer than the count, none at it
    std::fs::remove_dir(clone.join(".worktrees/b1")).unwrap();
    let Verdict::Idle(made) = idle(&clone, 3) else {
        panic!("{:?}", idle(&clone, 3))
    };
    assert_eq!(made.tree, std::path::PathBuf::new());
    assert_eq!(idle(&clone, 2), Verdict::Quiet);
}

// Asserts POOL_TREES_KEPT_BUSY.idle_pick.
#[test]
fn no_pool_no_free_tree_and_no_task_to_offer_are_not_idle() {
    // no pool: not this feature's coordinator
    let (_d, clone) = world("idle-none", OPEN, "{}");
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // every tree held, as many as the count
    let full = POOL.replace("\"tasks\": []", "\"tasks\": [\"T9\"]");
    let (_d, clone) = world("idle-full", OPEN, &full);
    assert_eq!(idle(&clone, 2), Verdict::Quiet);
    // every builder's tree held and a tools' role tree free on disk: no tree is free, since a role tree is no builder's though the registry
    // names it free
    let roles = full.replace(
        "]}",
        r#", {"tree": "<C>/.worktrees/review", "feature": "", "tasks": [], "since": ""}]}"#,
    );
    let (_d, clone) = world("idle-role", OPEN, &roles);
    std::fs::create_dir_all(clone.join(".worktrees/review")).unwrap();
    assert_eq!(idle(&clone, 2), Verdict::Quiet);
    // the one open task is held
    let (_d, clone) = world("idle-held", OPEN, POOL);
    let held = ["451 T3".to_owned()];
    l7r_lane::pool_hold::set(&clone.join(".git"), &held, "the GM's go", "t").unwrap();
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // no box is open
    let (_d, clone) = world("idle-ticked", "- [x] T3 landed\n", POOL);
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
}

mod kept;
mod lapse;
mod reads;
