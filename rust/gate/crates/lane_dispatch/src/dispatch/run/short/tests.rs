// Would catch designated work that leaves places empty with nobody told, the same set said at each sweep, and a later task that serves the
// goal named never, or twice.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::put;
use karo_gate_task_base::testkit::OPEN_SPEC;
use karo_lane::lane_wake::take_unread_split;
use karo_lane::pool_hold::{self, designated::change, designated::Goal};
use karo_lane::tiers::{set, BUILDER_COUNT, RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};

use super::super::handouts;
use super::super::tests::{designate, moves_named, BY};
use super::{said, SERVES, SHORT};
use crate::dispatch::stand::{git, repo, Stand};

const NOW: &str = "2026-12-28T17:49:01Z";

fn tasks(t: &Stand, lines: &[&str]) {
    let dir = "specs/open/features/451-x";
    karo_gate_core::ci::fixtures::tasks(t.path(), dir, lines);
    put(t.path(), &format!("{dir}/spec.md"), OPEN_SPEC);
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "tasks"]);
    git(t.path(), &["branch", "-f", "staging"]);
}

const LINES: [&str; 4] = [
    "T1 docs/f1.md",
    "T2 docs/f2.md",
    "T3 docs/f3.md fewer tokens",
    "T4 [waits-on: F451.T1] docs/f4.md tokens too",
];

// A clone of two builders whose feature 451 holds `LINES`, its one tree free.
fn world(tag: &str) -> (Stand, PathBuf) {
    let (t, common) = repo(tag);
    tasks(&t, &LINES);
    set(t.path(), BUILDER_COUNT, "2", BY).unwrap();
    let tree = t.path().join("b1");
    std::fs::create_dir_all(&tree).unwrap();
    let b1 = Tree {
        tree,
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    builder_pool::write(&common, &[b1]).unwrap();
    (t, common)
}

fn goal(common: &Path, turn: impl FnOnce(&mut Goal)) {
    change(common, |d| {
        let g = d.as_mut().unwrap().goal.get_or_insert_with(|| Goal {
            words: "token savings".to_owned(),
            ..Goal::default()
        });
        turn(g);
    })
    .unwrap();
}

// The lines that wake, said since the last ask.
fn woke(common: &Path) -> Vec<String> {
    let all = take_unread_split(common).into_iter();
    all.filter(|(_, info)| !info).map(|(l, _)| l).collect()
}

// Asserts POOL_TREES_KEPT_BUSY.designated_short_said.
#[test]
fn work_that_runs_short_is_said_once_a_set_with_what_could_be_taken() {
    let (_t, common) = world("s2605-short");
    let ask = || said(&common, NOW, (0, false), true).len();
    // nothing designated, then as many to start as builders
    assert_eq!(ask(), 0);
    designate(&common, &["451 T1", "451 T2"], "d1");
    assert_eq!(ask(), 0);
    designate(&common, &["451 T1"], "d2");
    pool_hold::pause(&common, "the GM", NOW).unwrap();
    assert_eq!(ask(), 0);
    pool_hold::resume(&common).unwrap();
    assert_eq!(ask(), 2);
    assert_eq!(ask(), 0);
    let first = woke(&common);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first[0].contains("1 task(s) of it can start for 2 builders"));
    assert!(first[0].contains("no goal is named"), "{first:?}");
    // another set is said again, with what serves the goal and is not taken; what is named there is named no second time
    designate(&common, &["451 T2"], "d2");
    goal(&common, |_| ());
    assert_eq!(ask(), 2);
    let next = woke(&common);
    assert!(next[0].contains("and not taken: 451 T3 can start; 451 T4 cannot yet"));
    assert_eq!(ask(), 0);
    // all of them left out
    designate(&common, &["451 T1"], "d3");
    goal(&common, |g| {
        for n in ["451 T3", "451 T4"] {
            g.left.insert(n.to_owned(), "small".to_owned());
        }
    });
    assert_eq!(ask(), 2);
    assert!(woke(&common)[0].contains("is taken or left out"));
    // one left alone, the other waiting: none can start
    designate(&common, &["451 T1"], "d4");
    goal(&common, |g| {
        g.left.insert("451 T3".to_owned(), "small".to_owned());
    });
    assert_eq!(ask(), 2);
    assert!(woke(&common)[0].contains("not taken: none can start; 451 T4 cannot"));
    assert_eq!(moves_named(&common, SHORT).len(), 4);
}

// Asserts POOL_TREES_KEPT_BUSY.designated_for_a_goal.
#[test]
fn a_task_filed_later_that_serves_the_goal_is_named_once() {
    let (t, common) = world("s2605-later");
    set(t.path(), BUILDER_COUNT, "1", BY).unwrap();
    designate(&common, &["451 T1", "451 T2"], "d1");
    goal(&common, |g| {
        g.said.extend(["451 T3", "451 T4"].map(str::to_owned));
    });
    assert!(said(&common, NOW, (0, false), true).is_empty());
    tasks(
        &t,
        &["T5 docs/f5.md a token less", "T6 docs/f6.md nothing of it"],
    );
    assert_eq!(said(&common, NOW, (0, false), true).len(), 2);
    let told = woke(&common);
    assert!(told[0].contains("\"token savings\", was listed serve it: 451 T5 (can start) - "));
    assert!(!told[0].contains("451 T6") && !told[0].contains("451 T3"));
    assert!(said(&common, NOW, (0, false), true).is_empty());
    assert_eq!(moves_named(&common, SERVES).len(), 1);
}

// The runner's own sweep says it.
// Asserts POOL_TREES_KEPT_BUSY.designated_short_said.
#[test]
fn the_sweep_says_it() {
    let (t, common) = world("s2605-sweep");
    set(t.path(), RUN_DISPATCH, "runner", BY).unwrap();
    designate(&common, &["451 T1"], "d1");
    for _ in 0..2 {
        let _ = handouts(&common, &|_| None, NOW);
        assert_eq!(moves_named(&common, SHORT).len(), 1);
    }
}
