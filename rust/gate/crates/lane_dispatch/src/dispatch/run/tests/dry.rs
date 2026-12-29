// A run list with fewer tasks to start than trees free under the count is said once, waking the session, with the tasks that only
// the GM's hold keeps back; otherwise free trees stand empty with nothing said.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_base::testkit::OPEN_SPEC;
use karo_lane::lane_wake::take_unread;
use karo_lane::pool_hold;
use karo_lane::tiers::{set, RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};
use serde_json::Value;

use super::super::dry::{said, DRY};
use super::super::{handouts, LANDED};
use super::{git, moves_named, repo, run_list, Stand, BY};
use crate::{log, moves};

const NOW: &str = "2026-12-18T05:00:00Z";

// A clone whose feature 451 holds T1 to T6 open, T6 a light task, each on a file of its own; its pool
// the trees b1 to b3, the first `held` of them at T51, T52, ... (no box, so no pick).
fn world(tag: &str, held: usize) -> (Stand, PathBuf) {
    let (t, common) = repo(tag);
    let tasks = [
        "T1 docs/f1.md",
        "T2 docs/f2.md",
        "T3 docs/f3.md",
        "T4 docs/f4.md",
        "T5 docs/f5.md",
        "T6 [kind: docs/tooling] docs/f6.md",
    ];
    karo_gate_core::ci::fixtures::tasks(t.path(), "specs/open/features/451-x", &tasks);
    put(t.path(), "specs/open/features/451-x/spec.md", OPEN_SPEC);
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "tasks"]);
    git(t.path(), &["branch", "-f", "staging"]);
    pool(t.path(), &common, held);
    (t, common)
}

fn pool(dir: &Path, common: &Path, held: usize) {
    let trees: Vec<Tree> = (1..=3)
        .map(|n| {
            let tree = dir.join(format!("b{n}"));
            std::fs::create_dir_all(&tree).unwrap();
            let busy = n <= held;
            let word = |w: &str| if busy { w.to_owned() } else { String::new() };
            Tree {
                tree,
                feature: word("451-x"),
                tasks: if busy { vec![format!("T5{n}")] } else { vec![] },
                since: word("2026-12-18T04:00:00Z"),
            }
        })
        .collect();
    builder_pool::write(common, &trees).unwrap();
}

fn line_of(made: &[Value]) -> String {
    made[0]["line"].as_str().unwrap_or_default().to_owned()
}

// Asserts POOL_TREES_KEPT_BUSY.dry_list_said.
#[test]
fn a_list_with_fewer_tasks_to_start_than_free_trees_is_said_once_and_wakes() {
    let (_t, common) = world("t73-dry", 0);
    // no run list: nothing to run dry
    assert!(said(&common, NOW, 0, false).is_empty());
    // as many tasks as free trees: each tree has its next
    run_list(&common, &["451 T1", "451 T2", "451 T3"], "u1");
    assert!(said(&common, NOW, 0, false).is_empty());
    // one of them held for the GM, and one off the list: two to start for three trees, two held
    let hold = ["451 T3".to_owned(), "451 T4".to_owned()];
    pool_hold::set(&common, &hold, "the GM's talk", NOW).unwrap();
    let made = said(&common, NOW, 0, false);
    assert_eq!(made.len(), 2);
    let line = line_of(&made);
    assert!(
        line.contains("set u1 is running dry - 2 task(s) it can start for 3 free tree(s)"),
        "{line}"
    );
    assert!(line.contains("3 of its 3 not done; 2 more task(s) could start but for the GM's hold"));
    assert!(take_unread(&common)
        .iter()
        .any(|l| l.contains("running dry")));
    assert!(said(&common, NOW, 0, false).is_empty());
    // a list set since is its own to say
    run_list(&common, &["451 T1"], "u2");
    assert!(line_of(&said(&common, NOW, 0, false)).contains("set u2"));
    assert_eq!(moves_named(&common, DRY).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.dry_list_said.
#[test]
fn trees_past_the_count_no_tree_free_a_pause_or_a_landed_list_say_nothing() {
    let (t, common) = world("t73-quiet", 3);
    run_list(&common, &["451 T1"], "u");
    assert!(said(&common, NOW, 0, false).is_empty());
    // one tree held, two free; a count of 2 leaves one to fill, which T1 does
    pool(t.path(), &common, 1);
    let count = |n: &str| set(t.path(), "builders", n, BY).unwrap();
    count("2");
    assert!(said(&common, NOW, 0, false).is_empty());
    count("3");
    pool_hold::pause(&common, "the GM's pause", NOW).unwrap();
    assert!(said(&common, NOW, 0, false).is_empty());
    pool_hold::resume(&common).unwrap();
    // a soft cap's pause quiets it, but not where the runner's builders run on an API key with budget left
    let soft = pool_hold::Pause {
        reason: "the weekly soft cap (100%) is reached".to_owned(),
        utc: NOW.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "499-t40-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
    };
    pool_hold::pause_as(&common, &soft).unwrap();
    assert!(said(&common, NOW, 0, false).is_empty());
    assert!(
        line_of(&said(&common, NOW, 0, true)).contains("1 task(s) it can start for 2 free tree(s)")
    );
    pool_hold::resume(&common).unwrap();
    run_list(&common, &["451 T1"], "landed");
    let mv = serde_json::json!({"move": LANDED, "run": "landed", "on": "develop", "tasks": 1});
    log::append(&common, NOW, moves::MOVE, &mv).unwrap();
    assert!(said(&common, NOW, 0, false).is_empty());
    run_list(&common, &["451 T1"], "u3");
    assert!(line_of(&said(&common, NOW, 0, false))
        .contains("1 task(s) it can start for 2 free tree(s)"));
}

// A light task fills no Rust tree where light builders stand.
// Asserts POOL_TREES_KEPT_BUSY.dry_list_said.
#[test]
fn a_light_task_is_no_rust_tree_s_next() {
    let (_t, common) = world("t73-light", 0);
    run_list(&common, &["451 T1", "451 T2", "451 T6"], "u");
    assert!(said(&common, NOW, 0, false).is_empty());
    assert!(line_of(&said(&common, NOW, 2, false)).contains("2 task(s) it can start for 3 free"));
}

// The runner's sweep says it, at the knob, after its briefs.
// Asserts POOL_TREES_KEPT_BUSY.dry_list_said.
#[test]
fn the_sweep_says_a_list_running_dry() {
    let (t, common) = world("t73-sweep", 0);
    run_list(&common, &["451 T1"], "u");
    let env = |_: &str| None;
    assert!(handouts(&common, &env, NOW).is_empty());
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    // its two lines, and the empty places' own (`run/empty.rs`)
    assert_eq!(handouts(&common, &env, NOW).len(), 3);
    assert_eq!(moves_named(&common, DRY).len(), 1);
}

// SC-003. Would catch: the session woken because the designated work leaves trees empty.
// Asserts POOL_TREES_KEPT_BUSY.dry_list_said.
#[test]
fn designated_work_that_leaves_trees_empty_is_not_said_to_run_dry() {
    use pool_hold::designated::{change, Designated};
    let (_t, common) = world("t73-designated", 0);
    run_list(&common, &["451 T1"], "u");
    let d = Designated {
        names: vec!["451 T1".to_owned()],
        utc: NOW.to_owned(),
        ..Designated::default()
    };
    change(&common, |was| *was = Some(d)).unwrap();
    assert!(said(&common, NOW, 0, false).is_empty());
    // once it has ended, the list says so as before
    change(&common, |was| *was = None).unwrap();
    assert!(line_of(&said(&common, NOW, 0, false)).contains("set u is running dry"));
}

// Would catch: a pass whose notices each rank every open task again, holding the next pass back; a landing or a research start asked
// ahead of the picks once more; and a place left empty for an overlap whose task and path the log does not name.
// Asserts POOL_TREES_KEPT_BUSY.empty_place_logged.
#[test]
fn a_pass_ranks_once_and_names_the_tasks_an_overlap_holds_back() {
    use super::super::{handouts_until, tells, LISTED};
    let (t, common) = world("s2641-pass", 0);
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    set(t.path(), karo_lane::tiers::BUILDER_COUNT, "3", BY).unwrap();
    // b1 is at T1, whose file T2 to T5 touch too
    let all = ["T1", "T2", "T3", "T4", "T5"];
    let all = all.map(|n| format!("- [ ] {n} [touches: docs/f1.md] one\n"));
    let home = t.path().join("specs/open/features/451-x");
    std::fs::remove_dir_all(home.join("tasks")).unwrap();
    karo_os::testkit::tasks::put(&home, &all.concat());
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "one file"]);
    git(t.path(), &["branch", "-f", "staging"]);
    let mut trees = builder_pool::read(&common);
    trees[0].feature = "451".to_owned();
    trees[0].tasks = vec!["T1".to_owned()];
    builder_pool::write(&common, &trees).unwrap();
    run_list(&common, &["451 T1", "451 T2", "451 T3"], "u1");
    let ranked = karo_queue::builder_queue::policy::kept::made;
    let before = ranked();
    let pass = || handouts_until(&common, &|_| None, NOW, &|| false);
    let _ = pass();
    assert_eq!(ranked() - before, 1);
    assert!(moves_named(&common, LISTED).is_empty());
    let places = || moves_named(&common, super::super::empty::PLACES);
    let held = places()[0]["held"].clone();
    let first = "451 T2 overlaps 451 T1's held tree at docs/f1.md";
    assert_eq!(
        (held[0].as_str(), held.as_array().unwrap().len()),
        (Some(first), 4)
    );
    // the same again is not said twice; under a designation its own tasks alone are named
    let _ = pass();
    assert_eq!(places().len(), 1);
    pool_hold::run::clear(&common).unwrap();
    karo_lane::pool_hold::designated::change(&common, |d| {
        *d = Some(karo_lane::pool_hold::designated::Designated {
            names: vec!["451 T1".to_owned(), "451 T3".to_owned()],
            ..Default::default()
        });
    })
    .unwrap();
    let _ = pass();
    let last = places().pop().unwrap()["held"].clone();
    let only = "451 T3 overlaps 451 T1's held tree at docs/f1.md";
    assert_eq!(last, serde_json::json!([only]));
    // the tells say the lists, where the runner starts the builders
    karo_lane::pool_hold::designated::change(&common, |d| *d = None).unwrap();
    run_list(&common, &["451 T2"], "u2");
    let _ = tells(&common, &|_| None, NOW, &|| false);
    assert_eq!(moves_named(&common, LISTED).len(), 1);
    set(t.path(), RUN_DISPATCH, "session", BY).unwrap();
    assert!(tells(&common, &|_| None, NOW, &|| false).is_empty());
}
