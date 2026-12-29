// A PRIORITIZED TASK'S BUILD GOES FIRST (`slot/first.rs`): its long build takes the next token before another long one that has waited
// longer, still gives way to a critical build and a short one, and stands behind an older one of its own kind.

use std::path::Path;

use karo_os::tempdir::TempDir;
use karo_text::env::Rooted;
use serde_json::json;

use super::borrow::none;
use super::slot::quiet;
use crate::checks::scratch;
use crate::rustc::slot::pool::{Pool, Wait};
use crate::rustc::slot::ticket::Ticket;
use crate::rustc::slot::{critical, first};

fn wide(dir: &Path) -> Pool {
    Pool::of(&none, dir, false).unwrap()
}

fn prioritized(dir: &Path) -> Pool {
    Pool {
        first: true,
        ..wide(dir)
    }
}

// Whether `p` takes a first token. It waits up to 10 s, ended by the take: a mark just let go can stand on in the copy another test's
// child has until its exec, past 50 ms on a busy host (check-3815).
fn starts(p: &Pool) -> bool {
    within(p, 10_000)
}

// Whether `p` is kept waiting: no first token within a moment.
fn kept_waiting(p: &Pool) -> bool {
    !within(p, 50)
}

fn within(p: &Pool, ms: u64) -> bool {
    let wait = Wait {
        ceiling: std::time::Duration::from_millis(ms),
        notice: std::time::Duration::from_secs(60),
        poll: std::time::Duration::from_millis(5),
        say: &quiet,
    };
    p.take_first(Some(&wait)).0.is_some()
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn a_prioritized_tree_s_build_takes_the_next_token_before_another_long_one() {
    let dir = scratch("first-next");
    let (p, other) = (prioritized(&dir), wide(&dir));
    let waits = p.want();
    assert!(kept_waiting(&other), "it overtook the prioritized build");
    assert!(starts(&p));
    drop(waits);
    assert!(starts(&other));
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn it_stands_behind_no_longer_waiter_off_the_list() {
    let dir = scratch("first-ticket");
    let (p, other) = (prioritized(&dir), wide(&dir));
    let _longer = Ticket::new(&dir, &other.kind()).unwrap();
    assert!(kept_waiting(&other));
    assert!(starts(&p));
    // but behind an older one that goes first too
    let _older = Ticket::new(&dir, &p.kind()).unwrap();
    assert!(kept_waiting(&p));
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn it_still_gives_way_to_a_critical_build() {
    let dir = scratch("first-critical");
    let critical = Pool::of(&none, &dir, true).unwrap();
    let p = prioritized(&dir);
    let waits = critical.want();
    assert!(kept_waiting(&p) && starts(&critical));
    drop(waits);
    assert!(starts(&p));
    // a critical or a short build in the tree is as it was, and so is every build at `places`
    for as_was in [
        critical,
        wide(&dir).lane(),
        Pool {
            lent: None,
            ..wide(&dir)
        },
    ] {
        let marked = Pool {
            first: true,
            ..as_was.clone()
        };
        assert_eq!(marked.kind(), as_was.kind());
        assert_eq!(marked.want().len(), as_was.want().len());
    }
}

// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn a_run_goes_first_where_the_priority_s_first_hold_its_tree() {
    let held = TempDir::new("first-tree");
    let (tree, common) = (held.path(), held.path().join(".git"));
    std::fs::create_dir_all(common.join("home")).unwrap();
    let home = common.join("home");
    let hold = json!({"trees": [{"tree": tree, "feature": "511", "tasks": ["T22"], "since": "u"}]});
    std::fs::write(common.join("builder-pool.json"), hold.to_string()).unwrap();
    let goes = |env: &[(&str, &str)]| {
        let root = Rooted::with(tree, env);
        critical::sets(&root, &home)[0].pool.as_ref().unwrap().first
    };
    assert!(!goes(&[]));
    assert_eq!(first::answer(tree).code, 1);
    karo_lane::pool_hold::run::write_priority(&common, &["511 T22".to_owned()], "u").unwrap();
    assert!(goes(&[]));
    assert_eq!(first::answer(tree).code, 0);
    // backed out for one run, and for all
    assert!(!goes(&[(first::KNOB, "off")]));
    let slots = home.join(".cache/karo-build-slots");
    std::fs::create_dir_all(&slots).unwrap();
    std::fs::write(slots.join(first::FILE), "off\n").unwrap();
    assert!(!goes(&[]) && goes(&[(first::KNOB, "on")]));
    // a tree in no repository is held by nobody
    assert_eq!(first::answer(Path::new("/proc")).code, 1);
}

// The verb asks it of the tree the run stands in, with no lock and nothing said.
// Asserts BUILDER_SCHEDULING_POLICY.first_at_every_wait.
#[test]
fn the_verb_answers_for_the_tree_it_runs_in() {
    let tree = std::env::var_os("KARO_GATE_TREE").map_or_else(crate::top, Into::into);
    let said = crate::rustc::cli(&[first::STEP.to_owned()]);
    assert_eq!(said.code, first::answer(&tree).code);
    assert!(said.stdout.is_empty() && said.stderr.is_empty());
}
